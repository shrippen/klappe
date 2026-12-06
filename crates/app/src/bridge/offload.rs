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
    stamp: Option<SystemTime>,
    waiting: Vec<Waiting>,
    busy: Vec<String>,
    failed: Vec<String>,
    queue: Vec<Queued>,
}

/// A source an offload made ready, waiting for its read; runs onto one source share an entry.
pub(super) struct Queued {
    source: String,
    card: String,
    files: u64,
    runs: Vec<String>,
}

impl Offloads {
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

    /// The runs are off the list: read in, or failed (`failed`).
    fn leave(&mut self, runs: &[String]) {
        self.busy.retain(|run| !runs.contains(run));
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

        let pending = match found.pending_offloads() {
            Ok(pending) => pending,
            Err(e) => {
                // Said once: nothing asks again before a new report.
                self.as_mut().rust_mut().get_mut().offload.waiting.clear();
                self.say(error_text(language, &e));
                return;
            }
        };
        let this = self.as_mut().rust_mut().get_mut();
        this.offload.waiting = pending.waiting;
        let lines = this.offload.waiting_lines(language);
        let added = this.offload.admit(pending.offloads);
        self.as_mut().set_offload_waiting(q(&lines));
        if !added {
            return;
        }

        self.as_mut().material_show(&QString::default());
        self.rescan_next();
    }

    /// Stops waiting for the drives: the waiting runs count as read in, unread.
    pub(super) fn offload_give_up(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let runs: Vec<String> = self
            .rust()
            .offload
            .waiting
            .iter()
            .map(|w| w.run.clone())
            .collect();
        let marked = match self.as_mut().session().map(|s| s.materials()) {
            Some(Ok(materials)) => materials.mark_offloads_read(&runs),
            Some(Err(e)) => Err(e),
            None => return,
        };
        if let Err(e) = marked {
            self.say(error_text(language, &e));
            return;
        }

        self.as_mut().rust_mut().get_mut().offload.waiting.clear();
        self.set_offload_waiting(QString::default());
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
            self.offload_read(&runs, false);
        }
    }

    /// The runs are off the list: read in, or (`ok` false) not to be tried again before a new
    /// report.
    pub(super) fn offload_read(self: Pin<&mut Self>, runs: &[String], ok: bool) {
        let list = &mut self.rust_mut().get_mut().offload;
        list.leave(runs);
        if !ok {
            list.failed.extend_from_slice(runs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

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
    fn a_run_whose_read_failed_is_not_asked_for_until_a_new_report() {
        let mut list = Offloads::default();
        list.see_report(at(1));
        list.admit(vec![offload("r1", "s")]);
        list.leave(&["r1".to_string()]);
        list.failed.push("r1".into());

        // The waiting run of another drive makes the next look: r1 comes up again.
        assert!(!list.admit(vec![offload("r1", "s")]));

        // A new report: tried again.
        list.see_report(at(2));
        assert!(list.admit(vec![offload("r1", "s")]));
    }
}
