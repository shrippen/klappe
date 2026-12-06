//! What a sync run reports, in types of this crate (the window sees none of `abgleich/`).

use std::collections::BTreeMap;

use klappe_abgleich::{Action, ConflictKind as Kind, Local, Refusal, Remote, Side, Step};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncSide {
    Here,
    There,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictKind {
    BothChanged,
    ChangedHereDeletedThere,
    DeletedHereChangedThere,
    BothAdded,
    /// Paths that differ only in case: not resolvable here.
    CaseClash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldReason {
    /// This side holds none of the remembered files.
    SideEmpty(SyncSide),
    /// More than half of the remembered files are gone on this side.
    MostGone(SyncSide),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncAction {
    Upload,
    Download,
    DeleteHere,
    DeleteThere,
    Conflict(ConflictKind),
    Same,
    Forget,
}

/// A file with unresolved differences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Konflikt {
    pub path: String,
    pub kind: ConflictKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldStep {
    pub path: String,
    pub action: SyncAction,
}

/// The plan a run did not carry out because it would delete too much. Nothing was changed;
/// `Abgleich::confirm` carries it out.
#[derive(Debug, Clone)]
pub struct Held {
    pub reason: HeldReason,
    pub steps: Vec<HeldStep>,
    plan: Vec<Step>,
    bases: Bases,
}

/// What each step was planned on: the local hash and the server's ETag of its path.
type Bases = BTreeMap<String, (Option<String>, Option<String>)>;

/// The result of one run.
#[derive(Debug, Clone, Default)]
pub struct Lauf {
    pub up: usize,
    pub down: usize,
    pub deleted: usize,
    pub conflicts: Vec<Konflikt>,
    pub held: Option<Held>,
    /// Files left for the next run: changed during the run, or a step failed.
    pub skipped: Vec<String>,
    /// Names on the server this run left out (one Windows reserves, `a: b.txt`), below the
    /// linked folder; while there are any, nothing is deleted here.
    pub left_out: Vec<String>,
}

/// A step carried out, for the numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Moved {
    Up,
    Down,
    Deleted,
    Nothing,
}

impl Lauf {
    pub(super) fn count(&mut self, moved: Moved) {
        match moved {
            Moved::Up => self.up += 1,
            Moved::Down => self.down += 1,
            Moved::Deleted => self.deleted += 1,
            Moved::Nothing => {}
        }
    }

    pub(super) fn held(
        refusal: Refusal,
        plan: Vec<Step>,
        local: &[Local],
        remote: &[Remote],
    ) -> Self {
        let reason = match refusal {
            Refusal::SideEmpty(side) => HeldReason::SideEmpty(side_of(side)),
            Refusal::MostGone(side) => HeldReason::MostGone(side_of(side)),
        };
        let steps = plan
            .iter()
            .map(|s| HeldStep {
                path: s.path.clone(),
                action: action_of(s.action),
            })
            .collect();
        let bases = bases_of(&plan, local, remote);

        Lauf {
            held: Some(Held {
                reason,
                steps,
                plan,
                bases,
            }),
            ..Lauf::default()
        }
    }
}

impl Held {
    /// Splits the steps of this plan by `now`, the plan made again: those that are still the
    /// same step on the same files, and the paths of the rest.
    pub(super) fn still_valid(
        &self,
        now: &[Step],
        local: &[Local],
        remote: &[Remote],
    ) -> (Vec<Step>, Vec<String>) {
        let current = bases_of(now, local, remote);
        let mut valid = Vec::new();
        let mut left = Vec::new();
        for step in &self.plan {
            let same = now.contains(step) && current.get(&step.path) == self.bases.get(&step.path);
            match same {
                true => valid.push(step.clone()),
                false => left.push(step.path.clone()),
            }
        }

        (valid, left)
    }
}

fn bases_of(steps: &[Step], local: &[Local], remote: &[Remote]) -> Bases {
    let hashes: BTreeMap<&str, &str> = local
        .iter()
        .map(|f| (f.path.as_str(), f.hash.as_str()))
        .collect();
    let etags: BTreeMap<&str, &str> = remote
        .iter()
        .map(|f| (f.path.as_str(), f.etag.as_str()))
        .collect();
    let own = |map: &BTreeMap<&str, &str>, path: &Option<String>| {
        path.as_deref()
            .and_then(|p| map.get(p))
            .map(|v| v.to_string())
    };

    steps
        .iter()
        .map(|s| {
            let base = (own(&hashes, &s.here), own(&etags, &s.there));
            (s.path.clone(), base)
        })
        .collect()
}

fn side_of(side: Side) -> SyncSide {
    match side {
        Side::Local => SyncSide::Here,
        Side::Remote => SyncSide::There,
    }
}

pub(super) fn kind_of(kind: Kind) -> ConflictKind {
    match kind {
        Kind::BothChanged => ConflictKind::BothChanged,
        Kind::ChangedHereDeletedThere => ConflictKind::ChangedHereDeletedThere,
        Kind::DeletedHereChangedThere => ConflictKind::DeletedHereChangedThere,
        Kind::BothAdded => ConflictKind::BothAdded,
        Kind::CaseClash => ConflictKind::CaseClash,
    }
}

fn action_of(action: Action) -> SyncAction {
    match action {
        Action::Upload => SyncAction::Upload,
        Action::Download => SyncAction::Download,
        Action::DeleteLocal => SyncAction::DeleteHere,
        Action::DeleteRemote => SyncAction::DeleteThere,
        Action::Conflict(kind) => SyncAction::Conflict(kind_of(kind)),
        Action::Same => SyncAction::Same,
        Action::Forget => SyncAction::Forget,
    }
}
