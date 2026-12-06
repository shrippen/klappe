use std::collections::{BTreeMap, BTreeSet};

use unicode_normalization::UnicodeNormalization;

use crate::name::is_conflict_copy;
use crate::state::{norm_ziel, Seen, State};

/// Folders never synced, at any depth: Git's and the project folder's short-lived one.
/// Fewer deletes than this never trip the "most gone" guard.
const MASS_DELETE_MIN: usize = 2;

const FIXED_SKIP: [&str; 2] = [".git", ".abgleich"];

/// A file on this machine; `hash` is whatever the caller computes, only compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    pub path: String,
    pub size: u64,
    pub hash: String,
}

/// A file as the server lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub path: String,
    pub size: u64,
    pub etag: String,
    pub modified: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictKind {
    /// Changed on both sides since the last sync.
    BothChanged,
    /// Changed here, deleted there.
    ChangedHereDeletedThere,
    /// Deleted here, changed there.
    DeletedHereChangedThere,
    /// Not in the last sync, now on both sides.
    BothAdded,
    /// Paths that differ only in case (or the spelling of an accent) and could overwrite each
    /// other on a case-insensitive file system: all of them clash, none is touched.
    CaseClash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Upload,
    Download,
    DeleteLocal,
    DeleteRemote,
    Conflict(ConflictKind),
    Same,
    /// Gone on both sides: only the recorded state is left to drop.
    Forget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Local,
    Remote,
}

/// Why `plan` held back its deletes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// This side holds none of the remembered files (an empty folder, a wrong mount, a server
    /// that lost its data): deleting every file on the other side is not done.
    SideEmpty(Side),
    /// More than half of the remembered files (at least two) are gone on this side.
    MostGone(Side),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub steps: Vec<Step>,
    /// Set when the delete guard tripped: `steps` is then empty and `held` has the whole plan.
    /// The caller shows it; only a user's confirmation executes `held`. Unconfirmed, nothing
    /// happens, the state stays and the next run trips again.
    pub refused: Option<Refusal>,
    pub held: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// NFC; the key in `State` and in `Outcome` lists.
    pub path: String,
    /// The path as this machine spells it, if the file is here.
    pub here: Option<String>,
    /// The path as the server spells it, if the file is there.
    pub there: Option<String>,
    pub action: Action,
}

impl Step {
    /// The spelling for a local action: the local one, else the server's (a download).
    pub fn local_path(&self) -> &str {
        self.here
            .as_deref()
            .or(self.there.as_deref())
            .unwrap_or(&self.path)
    }

    /// The spelling for a server action: the server's, else the local one (an upload).
    pub fn remote_path(&self) -> &str {
        self.there
            .as_deref()
            .or(self.here.as_deref())
            .unwrap_or(&self.path)
    }
}

/// What the paths of one NFC key are on each side.
#[derive(Default)]
struct Found<'a> {
    here: Vec<&'a Local>,
    there: Vec<&'a Remote>,
}

/// The plan, sorted by NFC path. `ziel` is the server folder; a `state` made for another one
/// counts as none. `skip` lists folders or files (`.sicherung/`) never synced, on top of
/// `.git`, `.abgleich` and conflict copies.
///
/// - Paths are matched in NFC; a `Step` keeps each side's own spelling.
/// - Keys that differ only in case clash (`CaseClash`), as do two spellings of one key on a side.
/// - `ziel` is compared in the form of `State::new`.
/// - Mass-delete guard: if a side holds none of the remembered files, or more than half of
///   them (at least two) would be deleted on the other side, `steps` is empty, `held` is the
///   whole plan and `refused` says why. Executing `held` is the user's confirmed choice.
pub fn plan(local: &[Local], remote: &[Remote], state: &State, ziel: &str, skip: &[&str]) -> Plan {
    let known = if state.ziel() == norm_ziel(ziel) {
        state.clone()
    } else {
        State::new(ziel)
    };
    let skip: Vec<String> = skip
        .iter()
        .map(|s| nfc(s.trim_start_matches('/')))
        .collect();

    let mut found: BTreeMap<String, Found> = BTreeMap::new();
    for f in local {
        found.entry(nfc(&f.path)).or_default().here.push(f);
    }
    for f in remote {
        found.entry(nfc(&f.path)).or_default().there.push(f);
    }
    for path in known.paths() {
        found.entry(path.to_string()).or_default();
    }
    found.retain(|path, _| !excluded(path, &skip));

    let clashing = clashing_keys(&found);
    let mut steps = Vec::new();
    for (path, f) in &found {
        let here = f.here.first().copied();
        let there = f.there.first().copied();
        let clash = clashing.contains(path.as_str()) || f.here.len() > 1 || f.there.len() > 1;
        if clash && (here.is_some() || there.is_some()) {
            steps.push(step(
                path,
                here,
                there,
                Action::Conflict(ConflictKind::CaseClash),
            ));
            continue;
        }
        let action = decide(here, there, known.get(path));
        steps.push(step(path, here, there, action));
    }

    guard(steps, &found, &known)
}

fn step(path: &str, here: Option<&Local>, there: Option<&Remote>, action: Action) -> Step {
    Step {
        path: path.to_string(),
        here: here.map(|f| f.path.clone()),
        there: there.map(|f| f.path.clone()),
        action,
    }
}

fn nfc(path: &str) -> String {
    path.nfc().collect()
}

/// Keys that share a lower-case form with another key.
fn clashing_keys<'a>(found: &'a BTreeMap<String, Found>) -> BTreeSet<&'a str> {
    let mut folded: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for key in found.keys() {
        folded.entry(key.to_lowercase()).or_default().push(key);
    }

    folded
        .into_values()
        .filter(|keys| keys.len() > 1)
        .flatten()
        .collect()
}

/// Trips on a mass delete: a side that holds none of the remembered files, or more than half
/// of them (at least two) would be deleted on the other side. That looks like a lost folder,
/// not like the user's work. Then nothing is executed: `held` keeps the whole plan.
fn guard(steps: Vec<Step>, found: &BTreeMap<String, Found>, known: &State) -> Plan {
    let remembered: Vec<&Found> = known.paths().filter_map(|p| found.get(p)).collect();
    let total = remembered.len();
    let count = |action| steps.iter().filter(|s| s.action == action).count();

    let remote_gone = trip(
        count(Action::DeleteLocal),
        !remembered.iter().any(|f| !f.there.is_empty()),
        total,
    );
    let local_gone = trip(
        count(Action::DeleteRemote),
        !remembered.iter().any(|f| !f.here.is_empty()),
        total,
    );
    let refused = remote_gone
        .map(|t| t.with(Side::Remote))
        .or_else(|| local_gone.map(|t| t.with(Side::Local)));
    let Some(refused) = refused else {
        return Plan {
            steps,
            refused: None,
            held: Vec::new(),
        };
    };

    Plan {
        steps: Vec::new(),
        refused: Some(refused),
        held: steps,
    }
}

/// The guard's verdict for one side before it is told which side.
#[derive(Clone, Copy)]
enum Trip {
    Empty,
    Most,
}

impl Trip {
    fn with(self, side: Side) -> Refusal {
        match self {
            Trip::Empty => Refusal::SideEmpty(side),
            Trip::Most => Refusal::MostGone(side),
        }
    }
}

/// `deletes` of `total` remembered files, `empty` when the side holds none of them.
fn trip(deletes: usize, empty: bool, total: usize) -> Option<Trip> {
    if deletes == 0 {
        return None;
    }
    if empty {
        return Some(Trip::Empty);
    }
    if deletes >= MASS_DELETE_MIN && deletes * 2 > total {
        return Some(Trip::Most);
    }

    None
}

/// `.git` or `.abgleich` anywhere in the path, a conflict copy, or under a caller's entry.
fn excluded(path: &str, skip: &[String]) -> bool {
    let mut parts = path.split('/');
    let name = parts.next_back().unwrap_or(path);
    if is_conflict_copy(name)
        || FIXED_SKIP.contains(&name)
        || parts.any(|p| FIXED_SKIP.contains(&p))
    {
        return true;
    }
    skip.iter().any(|entry| {
        let entry = entry.trim_end_matches('/');
        path == entry || path.strip_prefix(entry).is_some_and(|r| r.starts_with('/'))
    })
}

/// Has the server's file changed since `seen`? ETags decide when both sides have one;
/// otherwise size and date; with no ETag and no date there is nothing to compare, so yes
/// (a conflict at worst, never an overwrite).
fn server_changed(r: &Remote, seen: &Seen) -> bool {
    if !r.etag.is_empty() && !seen.etag.is_empty() {
        return r.etag != seen.etag;
    }
    if r.modified.is_empty() || seen.modified.is_empty() {
        return true;
    }

    r.size != seen.size || r.modified != seen.modified
}

fn decide(here: Option<&Local>, there: Option<&Remote>, seen: Option<&Seen>) -> Action {
    let Some(seen) = seen else {
        return match (here, there) {
            (Some(_), Some(_)) => Action::Conflict(ConflictKind::BothAdded),
            (Some(_), None) => Action::Upload,
            (None, Some(_)) => Action::Download,
            (None, None) => Action::Same,
        };
    };

    match (here, there) {
        (Some(l), Some(r)) => match (l.hash != seen.hash, server_changed(r, seen)) {
            (false, false) => Action::Same,
            (true, false) => Action::Upload,
            (false, true) => Action::Download,
            (true, true) => Action::Conflict(ConflictKind::BothChanged),
        },
        (Some(l), None) if l.hash != seen.hash => {
            Action::Conflict(ConflictKind::ChangedHereDeletedThere)
        }
        (Some(_), None) => Action::DeleteLocal,
        (None, Some(r)) if server_changed(r, seen) => {
            Action::Conflict(ConflictKind::DeletedHereChangedThere)
        }
        (None, Some(_)) => Action::DeleteRemote,
        (None, None) => Action::Forget,
    }
}
