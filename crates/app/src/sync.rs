//! What the window knows of the WebDAV sync (D-73) apart from Qt: whether a run may start,
//! how a run's result becomes the button's state, and the data the dialogs read as JSON.

use klappe_services::{
    error_text, ConflictKind, Held, HeldReason, Keep, Konflikt, Language, Lauf, ServiceError,
    SyncAction, SyncSide,
};
use serde::Serialize;

/// The values of `syncState`; empty when the project is not linked.
pub const STATE_OK: &str = "ok";
pub const STATE_BUSY: &str = "busy";
pub const STATE_CONFLICTS: &str = "conflicts";
pub const STATE_HELD: &str = "held";
/// The plan a run kept back was dropped ("do nothing"); the next run keeps it back again.
pub const STATE_HELD_SKIPPED: &str = "heldSkipped";
pub const STATE_OFFLINE: &str = "offline";
pub const STATE_ERROR: &str = "error";

/// What a request to start a run meets.
#[derive(Debug, PartialEq, Eq)]
pub enum Begin {
    /// No run is going: start it.
    Go,
    /// A run is going; one more follows it.
    Queued,
}

/// Never two runs at once; a request during a run waits for the end and runs once.
#[derive(Debug, Default)]
pub struct Gate {
    running: bool,
    again: bool,
}

impl Gate {
    pub fn begin(&mut self) -> Begin {
        if self.running {
            self.again = true;
            return Begin::Queued;
        }

        self.running = true;
        Begin::Go
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// The run ended; `true` if one was asked for meanwhile.
    pub fn finish(&mut self) -> bool {
        self.running = false;

        std::mem::take(&mut self.again)
    }
}

/// What the window may do with the runs and the plan one of them kept back: a change of what
/// a run works on (the folder, the account, the kept plan, a choice) waits until none goes,
/// or the run would write its state over the change.
#[derive(Debug, Default)]
pub struct Runs {
    gate: Gate,
    kept: Option<Lauf>,
}

/// What asking for the kept plan found.
#[derive(Debug)]
pub enum Taken {
    /// A run goes: the plan stays.
    Busy,
    /// There is no plan.
    Nothing,
    Plan(Lauf),
}

impl Runs {
    pub fn begin(&mut self) -> Begin {
        self.gate.begin()
    }

    /// The run ended; `true` if one was asked for meanwhile.
    pub fn finish(&mut self) -> bool {
        self.gate.finish()
    }

    /// Holds the runs off while the folder changes; `false` while one goes. A run asked for
    /// meanwhile waits, then reads the new folder.
    pub fn claim(&mut self) -> bool {
        if !self.may_change() {
            return false;
        }

        self.gate.begin() == Begin::Go
    }

    /// May the folder, the account or a choice change now?
    pub fn may_change(&self) -> bool {
        !self.gate.is_running()
    }

    /// Keeps the run that held its plan back; `None` forgets the old one.
    pub fn keep(&mut self, held: Option<Lauf>) {
        self.kept = held;
    }

    /// Hands out the kept plan to carry out.
    pub fn take_kept(&mut self) -> Taken {
        if !self.may_change() {
            return Taken::Busy;
        }

        match self.kept.take() {
            Some(lauf) => Taken::Plan(lauf),
            None => Taken::Nothing,
        }
    }

    /// Drops the kept plan; `false` while a run goes.
    pub fn drop_kept(&mut self) -> bool {
        if !self.may_change() {
            return false;
        }
        self.kept = None;

        true
    }

    #[cfg(test)]
    pub fn has_kept(&self) -> bool {
        self.kept.is_some()
    }
}

/// Does the open project have to look at its folder? A run that downloaded or deleted files
/// here changed it, and so did a choice for the server's version.
pub fn needs_outside_check(lauf: &Lauf, choices: &[(String, Keep)]) -> bool {
    lauf.down > 0 || lauf.deleted > 0 || choices.iter().any(|(_, keep)| *keep == Keep::Theirs)
}

/// How a run ended, made on the thread of the run: the error type stays there.
pub enum RunResult {
    Done(Lauf),
    /// The keystore holds no password for the account.
    NoPassword,
    Failed {
        offline: bool,
        text: String,
    },
}

pub fn run_result(language: Language, result: Result<Lauf, ServiceError>) -> RunResult {
    match result {
        Ok(lauf) => RunResult::Done(lauf),
        Err(e) => RunResult::Failed {
            offline: e.is_offline(),
            text: error_text(language, &e),
        },
    }
}

/// The state the button shows after a run: held plans first, then conflicts.
pub fn state_of(lauf: &Lauf) -> &'static str {
    if lauf.held.is_some() {
        return STATE_HELD;
    }
    if !lauf.conflicts.is_empty() {
        return STATE_CONFLICTS;
    }

    STATE_OK
}

/// `anna@cloud.example` for the account at `https://cloud.example/remote.php/dav/files/anna/`.
pub fn account_text(url: &str, user: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split('/').next().unwrap_or(rest);

    format!("{user}@{host}")
}

#[derive(Serialize)]
struct ConflictRow<'a> {
    path: &'a str,
    kind: &'static str,
    /// Paths that differ only in case have no choice.
    choose: bool,
}

/// The conflicts as `[{ path, kind, choose }]`.
pub fn conflicts_json(conflicts: &[Konflikt]) -> String {
    let rows: Vec<ConflictRow> = conflicts
        .iter()
        .map(|c| ConflictRow {
            path: &c.path,
            kind: kind_name(c.kind),
            choose: c.kind != ConflictKind::CaseClash,
        })
        .collect();

    serde_json::to_string(&rows).unwrap_or_default()
}

#[derive(Serialize)]
struct StepRow<'a> {
    path: &'a str,
    action: &'static str,
}

#[derive(Serialize)]
struct HeldView<'a> {
    reason: &'static str,
    side: &'static str,
    steps: Vec<StepRow<'a>>,
}

/// The kept plan as `{ reason, side, steps: [{ path, action }] }`.
pub fn held_json(held: &Held) -> String {
    let (reason, side) = match held.reason {
        HeldReason::SideEmpty(side) => ("sideEmpty", side_name(side)),
        HeldReason::MostGone(side) => ("mostGone", side_name(side)),
    };
    let steps = held
        .steps
        .iter()
        .map(|s| StepRow {
            path: &s.path,
            action: action_name(s.action),
        })
        .collect();

    serde_json::to_string(&HeldView {
        reason,
        side,
        steps,
    })
    .unwrap_or_default()
}

fn side_name(side: SyncSide) -> &'static str {
    match side {
        SyncSide::Here => "here",
        SyncSide::There => "there",
    }
}

fn kind_name(kind: ConflictKind) -> &'static str {
    match kind {
        ConflictKind::BothChanged => "bothChanged",
        ConflictKind::ChangedHereDeletedThere => "changedHereDeletedThere",
        ConflictKind::DeletedHereChangedThere => "deletedHereChangedThere",
        ConflictKind::BothAdded => "bothAdded",
        ConflictKind::CaseClash => "caseClash",
    }
}

fn action_name(action: SyncAction) -> &'static str {
    match action {
        SyncAction::Upload => "upload",
        SyncAction::Download => "download",
        SyncAction::DeleteHere => "deleteHere",
        SyncAction::DeleteThere => "deleteThere",
        SyncAction::Conflict(_) => "conflict",
        SyncAction::Same => "same",
        SyncAction::Forget => "forget",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_run_waits_and_runs_once() {
        let mut gate = Gate::default();

        assert_eq!(gate.begin(), Begin::Go);
        assert_eq!(gate.begin(), Begin::Queued);
        assert_eq!(gate.begin(), Begin::Queued);

        assert!(gate.finish());
        assert_eq!(gate.begin(), Begin::Go);
        assert!(!gate.finish());
    }

    #[test]
    fn a_change_during_a_run_is_refused_and_the_plan_stays() {
        let mut runs = Runs::default();
        runs.keep(Some(Lauf::default()));
        runs.begin();

        assert!(!runs.may_change());
        assert!(matches!(runs.take_kept(), Taken::Busy));
        assert!(!runs.drop_kept());
        assert!(runs.has_kept());

        runs.finish();
        assert!(runs.may_change());
        assert!(matches!(runs.take_kept(), Taken::Plan(_)));
        assert!(!runs.has_kept());
    }

    #[test]
    fn a_run_asked_for_while_the_folder_changes_waits_for_it() {
        let mut runs = Runs::default();
        assert!(runs.claim());

        assert!(!runs.may_change());
        assert_eq!(runs.begin(), Begin::Queued);
        assert!(!runs.claim());

        assert!(runs.finish());
        assert_eq!(runs.begin(), Begin::Go);
    }

    #[test]
    fn without_a_run_the_plan_is_dropped_or_there_is_none() {
        let mut runs = Runs::default();
        assert!(matches!(runs.take_kept(), Taken::Nothing));

        runs.keep(Some(Lauf::default()));
        assert!(runs.drop_kept());
        assert!(!runs.has_kept());
    }

    #[test]
    fn a_run_that_changed_the_folder_needs_a_look() {
        let mut lauf = Lauf::default();
        assert!(!needs_outside_check(&lauf, &[]));

        lauf.down = 1;
        assert!(needs_outside_check(&lauf, &[]));
        lauf.down = 0;
        lauf.deleted = 1;
        assert!(needs_outside_check(&lauf, &[]));
    }

    #[test]
    fn a_choice_for_the_server_needs_a_look() {
        let lauf = Lauf::default();
        let mine = [("a".to_string(), Keep::Mine)];
        let theirs = [
            ("a".to_string(), Keep::Mine),
            ("b".to_string(), Keep::Theirs),
        ];

        assert!(!needs_outside_check(&lauf, &mine));
        assert!(needs_outside_check(&lauf, &theirs));
    }

    #[test]
    fn the_account_names_user_and_host() {
        let url = "https://cloud.example:8443/remote.php/dav/files/anna/";

        assert_eq!(account_text(url, "anna"), "anna@cloud.example:8443");
        assert_eq!(
            account_text("https://cloud.example/remote.php/dav/files/anna/", "anna"),
            "anna@cloud.example"
        );
        assert_eq!(
            account_text("cloud.example/dav", "anna"),
            "anna@cloud.example"
        );
    }

    #[test]
    fn the_state_follows_the_run() {
        let mut lauf = Lauf::default();
        assert_eq!(state_of(&lauf), STATE_OK);

        lauf.conflicts.push(Konflikt {
            path: "a.fountain".into(),
            kind: ConflictKind::BothChanged,
        });
        assert_eq!(state_of(&lauf), STATE_CONFLICTS);
    }

    #[test]
    fn a_case_clash_has_no_choice() {
        let conflicts = [
            Konflikt {
                path: "a".into(),
                kind: ConflictKind::BothChanged,
            },
            Konflikt {
                path: "B".into(),
                kind: ConflictKind::CaseClash,
            },
        ];

        let json: serde_json::Value = serde_json::from_str(&conflicts_json(&conflicts)).unwrap();

        assert_eq!(json[0]["choose"], true);
        assert_eq!(json[1]["choose"], false);
        assert_eq!(json[1]["kind"], "caseClash");
    }

    #[test]
    fn a_refused_connection_is_offline_and_a_missing_link_is_not() {
        use klappe_services::{Abgleich, Konto};

        let dir = std::env::temp_dir().join("klappe-sync-offline");
        std::fs::create_dir_all(&dir).unwrap();
        // Nothing listens on port 1 of this machine.
        let konto = Konto::new("https://127.0.0.1:1/remote.php/dav/files/anna/", "anna");
        let abgleich = Abgleich::new(&dir, &konto, "x").unwrap();

        let refused = abgleich.check().unwrap_err();
        let unlinked = abgleich.run().unwrap_err();

        assert!(refused.is_offline());
        assert!(!unlinked.is_offline());
    }
}
