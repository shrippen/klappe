//! A card offload of `klappe-abzug` (D-70): the window notices a new run of this machine, also
//! while the project is open, and reads its first target in the background like a source
//! added by hand.

use super::q;
use super::qobject;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{error_text, offload_text, Offload};

/// What the window knows of card offloads: when the report was last read (`None` before the
/// first look), whether a run waits for its drive (look again, report changed or not), the runs
/// on the list or being read (not asked for again meanwhile) and the list of sources to read.
#[derive(Default)]
pub(super) struct Offloads {
    pub(super) stamp: Option<std::time::SystemTime>,
    pub(super) waiting: bool,
    pub(super) busy: Vec<String>,
    pub(super) queue: Vec<Queued>,
}

/// A source an offload made ready, waiting for its read; runs onto one source share an entry.
pub(super) struct Queued {
    source: String,
    card: String,
    files: u64,
    runs: Vec<String>,
}

impl qobject::Controller {
    /// Asks what the report of this machine holds that is not read in yet: when it was written
    /// since the last look (at the opening of a project: the first look), or while a run waits
    /// for its drive. Each source is read, one after the other; a run counts as read in when
    /// its source was (`rescan_with`), so a read that did not finish is made again at the
    /// next opening.
    pub(super) fn check_abzug(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let seen = self.rust().offload.stamp;
        let waiting = self.rust().offload.waiting;
        let found = match self.as_mut().session().map(|s| s.materials()) {
            Some(Ok(materials)) => materials,
            Some(Err(e)) => {
                self.say(error_text(language, &e));
                return;
            }
            None => return,
        };

        let stamp = found.offload_stamp();
        if stamp == seen && !waiting {
            return;
        }
        self.as_mut().rust_mut().get_mut().offload.stamp = stamp;

        let pending = match found.pending_offloads() {
            Ok(pending) => pending,
            Err(e) => {
                // Said once: without a new report, nothing asks again.
                self.as_mut().rust_mut().get_mut().offload.waiting = false;
                self.say(error_text(language, &e));
                return;
            }
        };
        self.as_mut().rust_mut().get_mut().offload.waiting = pending.waiting;
        if !self.as_mut().queue_rescans(pending.offloads) {
            return;
        }

        self.as_mut().material_show(&QString::default());
        self.rescan_next();
    }

    /// Puts the runs not yet on the list on it, by source. `true` if something was added.
    fn queue_rescans(mut self: Pin<&mut Self>, offloads: Vec<Offload>) -> bool {
        let this = self.as_mut().rust_mut().get_mut();
        let mut added = false;
        for one in offloads {
            if this.offload.busy.contains(&one.run) {
                continue;
            }

            added = true;
            this.offload.busy.push(one.run.clone());
            let queued = this
                .offload
                .queue
                .iter_mut()
                .find(|q| q.source == one.source);
            let Some(queued) = queued else {
                this.offload.queue.push(Queued {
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
            self.offload_read(&runs);
        }
    }

    /// The runs are off the list: read in, or not to be tried again before the next look.
    pub(super) fn offload_read(self: Pin<&mut Self>, runs: &[String]) {
        self.rust_mut()
            .get_mut()
            .offload
            .busy
            .retain(|run| !runs.contains(run));
    }
}
