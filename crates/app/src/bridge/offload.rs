//! A card offload of `klappe-abzug` (D-70): the window notices a new run of this machine, also
//! while the project is open, and reads its first target in the background like a source
//! added by hand.

use super::q;
use super::qobject;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{error_text, offload_text, waiting_text, Offload, Waiting};
use std::path::Path;
use std::time::SystemTime;

/// Between the lines for runs that wait.
const WAITING_SEPARATOR: &str = "\n";

/// What the window knows of card offloads: when the report was last read (`None` before the
/// first look), the runs that wait for their drive, the runs on the list or being read (not
/// asked for again meanwhile), the runs whose read failed (not tried again before a new report
/// or the next opening) and the list of sources to read.
#[derive(Default)]
pub(super) struct Offloads {
    /// What the last sorting found wrong with the checksum list: it stays in `material_notice`
    /// through the reading of an offload that follows by itself.
    pub(super) list_warning: String,
    stamp: Option<SystemTime>,
    waiting: Vec<Waiting>,
    busy: Vec<String>,
    failed: Vec<String>,
    queue: Vec<Queued>,
}

/// How the read of a source ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Outcome {
    Read,
    Failed,
}

/// The outcome of a result of reading a source: only success counts as read.
pub(super) fn outcome_of<T, E>(result: &Result<T, E>) -> Outcome {
    match result {
        Ok(_) => Outcome::Read,
        Err(_) => Outcome::Failed,
    }
}

/// A source an offload made ready, waiting for its read; runs onto one source share an entry.
pub(super) struct Queued {
    source: String,
    card: String,
    files: u64,
    runs: Vec<String>,
}

/// The texts that are not empty, each on a line of its own.
fn join_lines(texts: &[&str]) -> String {
    let said: Vec<&str> = texts.iter().copied().filter(|t| !t.is_empty()).collect();

    said.join("\n")
}

impl Offloads {
    /// Keeps the warning `found` about a checksum list and returns what to show: all such
    /// warnings since the user last started something, then `notice`.
    pub(super) fn warn(&mut self, found: &str, notice: &str) -> String {
        self.list_warning = join_lines(&[&self.list_warning, found]);

        join_lines(&[&self.list_warning, notice])
    }

    /// Whether to ask the services: the report was written, or the folder of a waiting run is
    /// there now. Otherwise a look costs a `stat` per waiting folder, not a read of the report.
    fn look_needed(&self, stamp: Option<SystemTime>, is_dir: impl Fn(&Path) -> bool) -> bool {
        stamp != self.stamp || self.waiting.iter().any(|w| is_dir(&w.target))
    }

    /// A report not seen before: what failed may be tried again.
    fn see_report(&mut self, stamp: Option<SystemTime>) {
        self.stamp = stamp;
        self.failed.clear();
    }

    /// Puts the runs not on the list or failed on it, by source. `true` if something was added.
    fn admit(&mut self, offloads: Vec<Offload>) -> bool {
        let mut added = false;
        for one in offloads {
            if self.busy.contains(&one.run) || self.failed.contains(&one.run) {
                continue;
            }

            added = true;
            self.busy.push(one.run.clone());
            let queued = self.queue.iter_mut().find(|q| q.source == one.source);
            let Some(queued) = queued else {
                self.queue.push(Queued {
                    source: one.source,
                    card: one.card,
                    files: one.file_count,
                    runs: vec![one.run],
                });
                continue;
            };
            queued.card = one.card;
            queued.files += one.file_count;
            queued.runs.push(one.run);
        }

        added
    }

    /// The runs are off the list; a failed read is not tried again before a new report.
    fn finish(&mut self, runs: &[String], outcome: Outcome) {
        self.busy.retain(|run| !runs.contains(run));
        if outcome == Outcome::Failed {
            self.failed.extend_from_slice(runs);
        }
    }

    /// The waiting runs that "Nicht mehr warten" gives up: those whose folder is still not
    /// there. A run whose drive is back is left; the next look reads it.
    fn giveable(&self, is_dir: impl Fn(&Path) -> bool) -> Vec<String> {
        let out = self.waiting.iter().filter(|w| !is_dir(&w.target));

        out.map(|w| w.run.clone()).collect()
    }

    /// The runs are given up: they wait no more.
    fn forget_waiting(&mut self, runs: &[String]) {
        self.waiting.retain(|w| !runs.contains(&w.run));
    }

    /// The text of the runs that wait, a line each.
    fn waiting_lines(&self, language: crate::catalog::Language) -> String {
        let lines: Vec<String> = self
            .waiting
            .iter()
            .map(|w| waiting_text(language, w))
            .collect();

        lines.join(WAITING_SEPARATOR)
    }
}

impl qobject::Controller {
    /// Asks what the report of this machine holds that is not read in yet: when it was written
    /// since the last look (at the opening of a project: the first look), or when the folder of
    /// a waiting run appeared. Each source is read, one after the other; a run counts as read
    /// in when its source was (`rescan_with`), so a read that did not finish is made again at
    /// the next opening.
    pub(super) fn check_abzug(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let found = match self.as_mut().session().map(|s| s.materials()) {
            Some(Ok(materials)) => materials,
            Some(Err(e)) => {
                self.say(error_text(language, &e));
                return;
            }
            None => return,
        };

        let stamp = found.offload_stamp();
        let known = &self.rust().offload;
        if !known.look_needed(stamp, Path::is_dir) {
            return;
        }
        if stamp != known.stamp {
            self.as_mut().rust_mut().get_mut().offload.see_report(stamp);
        }

        // What waits follows the answer; on an error nothing is known to wait, and the error is
        // said once: nothing asks again before a new report.
        let answer = found.pending_offloads();
        let this = self.as_mut().rust_mut().get_mut();
        let (offloads, error) = match answer {
            Ok(pending) => {
                this.offload.waiting = pending.waiting;
                (pending.offloads, None)
            }
            Err(e) => {
                this.offload.waiting.clear();
                (Vec::new(), Some(e))
            }
        };
        let lines = this.offload.waiting_lines(language);
        let added = this.offload.admit(offloads);
        self.as_mut().set_offload_waiting(q(&lines));
        if let Some(e) = error {
            self.say(error_text(language, &e));
            return;
        }
        if !added {
            return;
        }

        self.as_mut().material_show(&QString::default());
        self.rescan_next();
    }

    /// Stops waiting for the drives that are still out: those runs count as read in, unread. A
    /// run whose folder is there now stays and is read at the next look. Refused while a source
    /// is read: that thread writes the same list of runs.
    pub(super) fn offload_give_up(mut self: Pin<&mut Self>) {
        if self.as_mut().reading_refuses() {
            return;
        }
        let language = self.rust().language;
        let runs = self.rust().offload.giveable(Path::is_dir);
        let marked = match self.as_mut().session().map(|s| s.materials()) {
            Some(Ok(materials)) => materials.mark_offloads_read(&runs),
            Some(Err(e)) => Err(e),
            None => return,
        };
        if let Err(e) = marked {
            self.say(error_text(language, &e));
            return;
        }

        let this = self.as_mut().rust_mut().get_mut();
        this.offload.forget_waiting(&runs);
        let lines = this.offload.waiting_lines(language);
        self.set_offload_waiting(q(&lines));
    }

    /// Starts the next source of the list if nothing is being read.
    pub(super) fn rescan_next(mut self: Pin<&mut Self>) {
        if !self.material_busy().is_empty() {
            return;
        }
        let language = self.rust().language;
        let queue = &mut self.as_mut().rust_mut().get_mut().offload.queue;
        if queue.is_empty() {
            return;
        }

        let next = queue.remove(0);
        let lead = offload_text(language, &next.card, next.files);
        let runs = next.runs.clone();
        if !self.as_mut().rescan_with(&q(&next.source), lead, next.runs) {
            self.offload_read(&runs, Outcome::Failed);
        }
    }

    /// The runs are off the list: read in, or not to be tried again before a new report.
    pub(super) fn offload_read(self: Pin<&mut Self>, runs: &[String], outcome: Outcome) {
        self.rust_mut().get_mut().offload.finish(runs, outcome);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

    /// An offload that came during the sorting is read right after it, with its own notice.
    #[test]
    fn a_warning_outlives_the_next_reading() {
        let mut offloads = Offloads::default();

        assert_eq!(offloads.warn("A.NEV changed", ""), "A.NEV changed");
        assert_eq!(
            offloads.warn("", "A001 read in"),
            "A.NEV changed\nA001 read in"
        );
    }

    fn offload(run: &str, source: &str) -> Offload {
        Offload {
            run: run.into(),
            source: source.into(),
            card: "A001".into(),
            file_count: 2,
        }
    }

    fn waits(run: &str, target: &str) -> Waiting {
        Waiting {
            run: run.into(),
            card: "A001".into(),
            target: PathBuf::from(target),
        }
    }

    fn at(seconds: u64) -> Option<SystemTime> {
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
    }

    #[test]
    fn runs_onto_one_source_share_a_read() {
        let mut list = Offloads::default();

        assert!(list.admit(vec![offload("r1", "s"), offload("r2", "s")]));

        assert_eq!(list.queue.len(), 1);
        assert_eq!(list.queue[0].runs, ["r1", "r2"]);
        assert_eq!(list.queue[0].files, 4);
    }

    #[test]
    fn a_run_on_the_list_is_not_added_again() {
        let mut list = Offloads::default();
        list.admit(vec![offload("r1", "s")]);

        assert!(!list.admit(vec![offload("r1", "s")]));
        assert_eq!(list.queue.len(), 1);
    }

    #[test]
    fn a_waiting_run_costs_no_look_until_its_folder_is_there() {
        let mut list = Offloads::default();
        list.see_report(at(1));
        list.waiting = vec![waits("r1", "/mnt/shuttle")];

        assert!(!list.look_needed(at(1), |_| false));
        assert!(list.look_needed(at(1), |p| p == Path::new("/mnt/shuttle")));
        assert!(list.look_needed(at(2), |_| false));
    }

    #[test]
    fn a_failed_read_is_failed_and_a_good_one_is_read() {
        let failed: Result<String, String> = Err("x".into());
        let read: Result<String, String> = Ok(String::new());

        assert_eq!(outcome_of(&failed), Outcome::Failed);
        assert_eq!(outcome_of(&read), Outcome::Read);
    }

    #[test]
    fn a_read_run_is_off_the_list_and_may_be_asked_again() {
        let mut list = Offloads::default();
        list.admit(vec![offload("r1", "s")]);

        list.finish(&["r1".to_string()], Outcome::Read);

        assert!(list.busy.is_empty());
        assert!(list.failed.is_empty());
    }

    #[test]
    fn giving_up_leaves_a_run_whose_drive_is_back() {
        let mut list = Offloads {
            waiting: vec![waits("r1", "/mnt/out"), waits("r2", "/mnt/back")],
            ..Offloads::default()
        };

        let runs = list.giveable(|p| p == Path::new("/mnt/back"));
        list.forget_waiting(&runs);

        assert_eq!(runs, ["r1"]);
        assert_eq!(list.waiting.len(), 1);
        assert_eq!(list.waiting[0].run, "r2");
    }

    #[test]
    fn a_run_whose_read_failed_is_not_asked_for_until_a_new_report() {
        let mut list = Offloads::default();
        list.see_report(at(1));
        list.admit(vec![offload("r1", "s")]);
        let result: Result<(), String> = Err("no catalogue".into());
        list.finish(&["r1".to_string()], outcome_of(&result));

        // The waiting run of another drive makes the next look: r1 comes up again.
        assert!(!list.admit(vec![offload("r1", "s")]));

        // A new report: tried again.
        list.see_report(at(2));
        assert!(list.admit(vec![offload("r1", "s")]));
    }
}
