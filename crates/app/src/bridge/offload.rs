//! A card offload of `klappe-abzug` (D-70): the window notices a new run of this machine, also
//! while the project is open, and reads its first target in the background like a source
//! added by hand.

use super::q;
use super::qobject;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{error_text, offload_text, Taken};

impl qobject::Controller {
    /// Takes what the report of this machine holds anew, if it was written since the last look
    /// (at the opening of a project: the first look). Each source it made ready is read, one
    /// after the other, so no read waits for a person.
    pub(super) fn check_abzug(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let seen = self.rust().offload_stamp;
        let found = match self.as_mut().session().map(|s| s.materials()) {
            Some(Ok(materials)) => materials,
            Some(Err(e)) => {
                self.say(error_text(language, &e));
                return;
            }
            None => return,
        };

        let stamp = found.offload_stamp();
        if stamp == seen {
            return;
        }
        self.as_mut().rust_mut().get_mut().offload_stamp = stamp;

        let taken = match found.take_offloads() {
            Ok(taken) => taken,
            Err(e) => {
                self.say(error_text(language, &e));
                return;
            }
        };
        if taken.is_empty() {
            return;
        }

        self.as_mut().queue_rescans(&taken);
        self.as_mut().material_show(&QString::default());
        self.rescan_next();
    }

    /// Puts the sources on the list to be read, each with the words for what read it in.
    fn queue_rescans(mut self: Pin<&mut Self>, taken: &[Taken]) {
        let language = self.rust().language;
        let queue = &mut self.as_mut().rust_mut().get_mut().rescan_queue;
        for one in taken {
            queue.push((one.source.clone(), offload_text(language, one)));
        }
    }

    /// Starts the next source of the list if nothing is being read.
    pub(super) fn rescan_next(mut self: Pin<&mut Self>) {
        if !self.material_busy().is_empty() {
            return;
        }
        let queue = &mut self.as_mut().rust_mut().get_mut().rescan_queue;
        if queue.is_empty() {
            return;
        }

        let (source, lead) = queue.remove(0);
        self.rescan_with(&q(&source), lead);
    }
}
