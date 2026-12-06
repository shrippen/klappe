use std::collections::{BTreeSet, HashMap};

use crate::name::CONFLICT_MARK;
use crate::state::{Seen, State};

const GIT_DIR: &str = ".git";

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub path: String,
    pub action: Action,
}

/// The plan, sorted by path. `skip` lists folders or files (`.sicherung/`) never synced, on
/// top of `.git` and conflict copies.
pub fn plan(local: &[Local], remote: &[Remote], state: &State, skip: &[&str]) -> Vec<Step> {
    let mut paths: BTreeSet<&str> = BTreeSet::new();
    paths.extend(local.iter().map(|f| f.path.as_str()));
    paths.extend(remote.iter().map(|f| f.path.as_str()));
    paths.extend(state.paths());

    let local: HashMap<&str, &Local> = local.iter().map(|f| (f.path.as_str(), f)).collect();
    let remote: HashMap<&str, &Remote> = remote.iter().map(|f| (f.path.as_str(), f)).collect();

    let mut steps = Vec::new();
    for path in paths {
        if excluded(path, skip) {
            continue;
        }
        let action = decide(
            local.get(path).copied(),
            remote.get(path).copied(),
            state.get(path),
        );
        steps.push(Step {
            path: path.to_string(),
            action,
        });
    }
    steps
}

/// `.git` anywhere in the path, a conflict copy, or under a caller's entry.
fn excluded(path: &str, skip: &[&str]) -> bool {
    let mut parts = path.split('/');
    let name = parts.next_back().unwrap_or(path);
    if name.contains(CONFLICT_MARK) || parts.any(|p| p == GIT_DIR) || name == GIT_DIR {
        return true;
    }
    skip.iter().any(|entry| {
        let entry = entry.trim_end_matches('/');
        path == entry || path.strip_prefix(entry).is_some_and(|r| r.starts_with('/'))
    })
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
        (Some(l), Some(r)) => match (l.hash != seen.hash, r.etag != seen.etag) {
            (false, false) => Action::Same,
            (true, false) => Action::Upload,
            (false, true) => Action::Download,
            (true, true) => Action::Conflict(ConflictKind::BothChanged),
        },
        (Some(l), None) if l.hash != seen.hash => {
            Action::Conflict(ConflictKind::ChangedHereDeletedThere)
        }
        (Some(_), None) => Action::DeleteLocal,
        (None, Some(r)) if r.etag != seen.etag => {
            Action::Conflict(ConflictKind::DeletedHereChangedThere)
        }
        (None, Some(_)) => Action::DeleteRemote,
        (None, None) => Action::Forget,
    }
}
