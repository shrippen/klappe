//! Undo and redo, saving, and the backup of unsaved changes.

use super::q;
use super::qobject;
use crate::notice::backup_view;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use klappe_services::error_text;
use klappe_services::Autosave;
use klappe_services::OnOutside;
use klappe_services::Saved;

impl qobject::Controller {
    pub(super) fn undo(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let mut failed = None;
        if let Some(s) = self.as_mut().session() {
            s.undo();
            // The answer to a figure or place question is on disk already: so is its undo.
            failed = s.save_answer_step().err();
        }
        self.as_mut().changed();
        if let Some(e) = failed {
            self.as_mut().say(error_text(language, &e));
        }
        self.refresh();
    }

    pub(super) fn redo(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let mut failed = None;
        if let Some(s) = self.as_mut().session() {
            s.redo();
            failed = s.save_answer_step().err();
        }
        self.as_mut().changed();
        if let Some(e) = failed {
            self.as_mut().say(error_text(language, &e));
        }
        self.refresh();
    }

    pub(super) fn save(self: Pin<&mut Self>) -> bool {
        self.save_with(OnOutside::Ask)
    }

    pub(super) fn save_overwrite(self: Pin<&mut Self>) -> bool {
        self.save_with(OnOutside::Overwrite)
    }

    /// Saves; a file changed outside and here is no save under `Ask` but a question.
    fn save_with(mut self: Pin<&mut Self>, on: OnOutside) -> bool {
        // The save takes over what changed outside only; this tells it (`outsideTaken`).
        self.as_mut().check_outside();
        let language = self.rust().language;
        let result = match self.as_mut().session() {
            Some(s) => s.save(on).map_err(|e| error_text(language, &e)),
            None => return false,
        };

        self.as_mut().show_outside();
        if result == Ok(Saved::Conflict) {
            self.outside_asked();
            return false;
        }

        let message = match &result {
            Ok(_) => language.text("menu.saved"),
            Err(e) => e.clone(),
        };
        self.as_mut().say(message);
        self.as_mut().refresh();
        if result.is_ok() {
            self.as_mut().sync_now();
        }
        result.is_ok()
    }

    pub(super) fn autosave(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let Some(s) = self.as_mut().session() else {
            return;
        };

        // Written: nothing to show. Clean and Held: nothing to write.
        match s.autosave() {
            Ok(Autosave::Written) => self.sync_now(),
            Ok(Autosave::Clean | Autosave::Held) => {}
            Err(e) => self.say(error_text(language, &e)),
        }
    }

    pub(super) fn restore_backup(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let Some(s) = self.as_mut().session() else {
            return;
        };

        if let Err(e) = s.restore_backup() {
            self.say(error_text(language, &e));
            return;
        }
        self.as_mut().changed();
        self.as_mut().refresh();
        self.show_backup();
    }

    pub(super) fn discard_backup(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let Some(s) = self.as_mut().session() else {
            return;
        };

        if let Err(e) = s.discard_backup() {
            self.say(error_text(language, &e));
            return;
        }
        self.show_backup();
    }

    /// Pushes the session's backup state to QML.
    pub(super) fn show_backup(mut self: Pin<&mut Self>) {
        let view = match self.as_mut().session() {
            Some(s) => backup_view(s.backup()),
            None => return,
        };
        self.as_mut().set_backup_state(q(view.0));
        self.set_backup_message(q(&view.1));
    }
}
