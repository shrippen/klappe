//! Opening and creating projects, the recent list, scene selection and the status line.

use super::q;
use super::qobject;
use super::set_data::Reread;
use super::view::{to_json, Shown};
use crate::fileurl;
use crate::tools::Preview;
use crate::{folders, overview, recent};
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_services::{book_report_text, error_text, load_notes_text};
use klappe_services::{ProjectEdit, Saved, ServiceError, Session};
use std::path::Path;

impl qobject::Controller {
    pub(super) fn load_recent(self: Pin<&mut Self>, stored: &QString) {
        let mut list = recent::parse_recent(&stored.to_string());
        // A project opened from the command line counts as opened last.
        if let Some(s) = self.rust().session.as_ref() {
            list = recent::push_recent(&list, &s.dir().to_string_lossy());
        }

        self.show_recent(&list);
    }

    pub(super) fn forget_recent(self: Pin<&mut Self>, path: &QString) {
        let list = recent::parse_recent(&self.rust().recent_store.to_string());
        let list = recent::forget_recent(&list, &path.to_string());

        self.show_recent(&list);
    }

    pub(super) fn rename_recent(mut self: Pin<&mut Self>, path: &QString, title: &QString) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let renamed =
            klappe_services::rename_project(Path::new(&path.to_string()), &title.to_string());
        let (dir, error) = match renamed {
            Ok(r) => (Some(r.dir), r.unsaved),
            Err(e) => (None, Some(e)),
        };

        // The folder has a new name, whatever became of the title: the tile follows it, and
        // reads the card again.
        if let Some(dir) = dir {
            self.as_mut()
                .replace_recent(&path.to_string(), &dir.to_string_lossy());
        }

        self.finish_folder(error.map_or(Ok(()), Err))
    }

    pub(super) fn rename_folder(self: Pin<&mut Self>, title: &QString) -> bool {
        let title = title.to_string();

        self.change_folder(|s| s.rename_folder(&title))
    }

    pub(super) fn move_folder(self: Pin<&mut Self>, parent: &QString) -> bool {
        let parent = fileurl::to_path(&parent.to_string());

        self.change_folder(|s| s.move_folder(&parent))
    }

    /// Runs `change` on the open project's folder and follows it: the list of recent
    /// projects, the title in the header. A file changed outside and here is a question, not
    /// an error.
    fn change_folder(
        mut self: Pin<&mut Self>,
        change: impl FnOnce(&mut Session) -> Result<Saved, ServiceError>,
    ) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        // The save takes over what changed outside only; this tells it (`outsideTaken`).
        self.as_mut().check_outside();
        let Some(s) = self.as_mut().session() else {
            return false;
        };
        let old = s.dir().to_string_lossy().into_owned();
        let result = change(s);
        let new = s.dir().to_string_lossy().into_owned();

        self.as_mut().show_outside();
        if matches!(result, Ok(Saved::Conflict)) {
            self.outside_asked();
            return false;
        }

        // The folder may have moved although the save after it failed: follow it anyway.
        if old != new {
            self.as_mut().replace_recent(&old, &new);
        }
        let done = self.as_mut().finish_folder(result.map(drop));
        self.refresh();
        done
    }

    /// `new` in the list of recent projects where `old` stood.
    fn replace_recent(self: Pin<&mut Self>, old: &str, new: &str) {
        let list = recent::parse_recent(&self.rust().recent_store.to_string());
        let list = recent::replace_recent(&list, old, new);

        self.show_recent(&list);
    }

    pub(super) fn archive_recent(mut self: Pin<&mut Self>, path: &QString) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let archived = klappe_services::archive_project(Path::new(&path.to_string()));
        if !self.as_mut().finish_folder(archived.map(|_| ())) {
            return false;
        }

        self.forget_recent(path);
        true
    }

    pub(super) fn trash_recent(mut self: Pin<&mut Self>, path: &QString) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let trashed = klappe_services::trash_project(Path::new(&path.to_string()));
        if !self.as_mut().finish_folder(trashed) {
            return false;
        }

        self.forget_recent(path);
        true
    }

    /// Says why a folder action failed; true when it did not. A success takes an earlier
    /// refusal's message away.
    fn finish_folder(mut self: Pin<&mut Self>, done: Result<(), ServiceError>) -> bool {
        let Err(e) = done else {
            self.clear_status();
            return true;
        };

        let language = self.rust().language;
        self.as_mut().say(error_text(language, &e));
        false
    }

    pub(super) fn create_project(
        mut self: Pin<&mut Self>,
        path: &QString,
        title: &QString,
    ) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let dir = fileurl::to_path(&path.to_string());
        let created = Session::create(&dir, &title.to_string(), self.rust().language);

        self.switch_to(created)
    }

    pub(super) fn open_project(self: Pin<&mut Self>, path: &QString) -> bool {
        let dir = fileurl::to_path(&path.to_string());
        let opened = Session::open(&dir);

        self.switch_to(opened)
    }

    pub(super) fn close_project(mut self: Pin<&mut Self>) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let language = self.rust().language;
        let Some(old) = self.as_mut().session() else {
            return true;
        };
        let dir = old.dir().to_string_lossy().into_owned();
        if let Err(e) = old.autosave() {
            self.say(error_text(language, &e));
            return false;
        }

        {
            let this = self.as_mut().rust_mut().get_mut();
            this.session = None;
            this.set_read = Default::default();
            this.drop_drafts();
        }

        // The start page stays, and no live page reads anything of the old project.
        self.as_mut().rust_mut().get_mut().shown = String::new();
        self.as_mut().rust_mut().get_mut().tools.preview = Preview::Hidden;
        self.as_mut().set_loaded(false);
        self.as_mut().material_reset();
        self.as_mut().sync_reset();
        self.as_mut().set_status(QString::default());
        self.as_mut().set_example_aside(QString::default());
        self.as_mut().rust_mut().get_mut().notice.say(String::new());
        self.as_mut().set_backup_state(QString::default());
        self.as_mut().set_backup_message(QString::default());
        self.as_mut().set_outside_files(QString::default());
        self.as_mut().show_set(Reread::Always);
        self.as_mut().show(Shown::default());
        self.remember(&dir);
        true
    }

    pub(super) fn open_example(mut self: Pin<&mut Self>) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let language = self.rust().language;

        // Without a data folder the copy would land in a temporary one and vanish unnoticed.
        let Some(data) = folders::data_dir() else {
            self.say(language.text("start.noDataDir"));
            return false;
        };

        let dir = folders::example_dir(language, &data);
        let aside = match klappe_services::ensure_example(language, &dir) {
            Ok(aside) => aside,
            Err(e) => {
                return self.switch_to(Err(e));
            }
        };
        if !self.as_mut().switch_to(Session::open(&dir)) {
            return false;
        }

        // After the switch, which clears the note of an earlier one. Not the status line: the
        // next edit would clear that.
        if let Some(aside) = aside {
            let path = aside.to_string_lossy();
            let note = language.text("start.exampleAside").replace("{path}", &path);
            self.as_mut().set_example_aside(q(&note));
        }
        true
    }

    pub(super) fn open_blank(mut self: Pin<&mut Self>) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let language = self.rust().language;

        let Some(data) = folders::data_dir() else {
            self.say(language.text("start.noDataDirBlank"));
            return false;
        };

        let blank = folders::blank_project(language, &data);
        self.switch_to(blank)
    }

    pub(super) fn select_scene(mut self: Pin<&mut Self>, id: &QString) -> bool {
        let Some(s) = self.as_mut().session() else {
            return false;
        };
        if s.select_scene(&id.to_string()).is_err() {
            return false;
        }

        self.as_mut().rust_mut().get_mut().drop_drafts();
        self.as_mut().refresh();
        self.switched();
        true
    }

    pub(super) fn uses_of(&self, kind: &QString, id: &QString) -> QString {
        let Some(s) = self.rust().session.as_ref() else {
            return QString::default();
        };

        q(&overview::uses_json(s, &kind.to_string(), &id.to_string()))
    }

    pub(super) fn scene_changes(
        &self,
        id: &QString,
        number: &QString,
        heading: &QString,
    ) -> QString {
        let Some(s) = self.rust().session.as_ref() else {
            return QString::default();
        };
        let changes =
            s.scene_script_changes(&id.to_string(), &number.to_string(), &heading.to_string());

        q(&to_json(&changes))
    }

    pub(super) fn character_changes(
        &self,
        id: &QString,
        name: &QString,
        aliases: &QString,
    ) -> QString {
        let Some(s) = self.rust().session.as_ref() else {
            return QString::default();
        };
        // Names the form cannot send are refused on apply; the preview keeps them.
        let aliases = super::script::aliases_of(aliases).ok();
        let changes =
            s.character_script_changes(&id.to_string(), &name.to_string(), aliases.as_deref());

        q(&to_json(&changes))
    }

    pub(super) fn not_figure_changes(&self, name: &QString) -> QString {
        let Some(s) = self.rust().session.as_ref() else {
            return QString::default();
        };

        q(&to_json(&s.not_figure_changes(&name.to_string())))
    }

    pub(super) fn clear_status(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().get_mut().notice.say(String::new());
        self.set_status(QString::default());
    }

    /// Applies `edit` (or says why its input was refused) to the project; an error goes to
    /// the status line.
    pub(super) fn commit_project(
        mut self: Pin<&mut Self>,
        edit: Result<ProjectEdit, ServiceError>,
    ) -> bool {
        let result = match (edit, self.as_mut().session()) {
            (Ok(edit), Some(s)) => s.edit_project(edit),
            (Err(e), _) => Err(e),
            (_, None) => return false,
        };

        self.report(Some(result))
    }

    /// Makes `next` the open project: the one on screen goes to its backup first, so a
    /// switch loses nothing. A refusal leaves the open project as it is.
    fn switch_to(mut self: Pin<&mut Self>, next: Result<Session, ServiceError>) -> bool {
        let switched = self.as_mut().take_over(next);

        // Opening `next` set its words for this thread (K-24), taken or not: those of the
        // project on screen hold.
        if let Some(shown) = self.rust().session.as_ref() {
            shown.activate_words();
        }

        switched
    }

    /// `switch_to` without the words.
    fn take_over(mut self: Pin<&mut Self>, next: Result<Session, ServiceError>) -> bool {
        if self.as_mut().reading_refuses() {
            return false;
        }
        let language = self.rust().language;
        let mut session = match next {
            Ok(session) => session,
            Err(e) => {
                self.say(error_text(language, &e));
                return false;
            }
        };

        if let Some(old) = self.as_mut().session() {
            if let Err(e) = old.autosave() {
                self.say(error_text(language, &e));
                return false;
            }
        }

        let dir = session.dir().to_string_lossy().into_owned();
        let report = session.book_report();
        let notes = [
            load_notes_text(language, session.load_notes()),
            book_report_text(language, &report),
        ];
        let notes = notes.join(" ").trim().to_owned();
        // The scene list shows lengths at once, also when the editor's text stays the same and
        // so does not lay out (DN-02: opening is no typing).
        session.paginate(language);
        {
            let this = self.as_mut().rust_mut().get_mut();
            session.set_mode(this.plan_mode);
            session.set_lengths(this.lengths);
            this.session = Some(session);
            this.set_read = Default::default();
            this.drop_drafts();
            this.tools.folds = Default::default();
        }
        self.as_mut().switched();
        self.as_mut().project_opened();
        self.as_mut().set_example_aside(QString::default());
        self.as_mut().material_reset();
        self.as_mut().set_loaded(true);
        self.as_mut().changed();
        self.as_mut().refresh();
        self.as_mut().show_backup();
        // On the status line, which the first edit clears.
        if !notes.is_empty() {
            self.as_mut().say(notes);
        }
        // An offload since the last opening is read in now (D-70).
        self.as_mut().check_abzug();
        self.as_mut().sync_open();
        self.remember(&dir);
        true
    }

    /// Puts the folder first in the list of recent projects.
    fn remember(self: Pin<&mut Self>, dir: &str) {
        let list = recent::parse_recent(&self.rust().recent_store.to_string());
        let list = recent::push_recent(&list, dir);

        self.show_recent(&list);
    }

    /// Shows `list` at once (names only), stores it, and reads the cards on a thread of
    /// their own: a preview takes a rendering and must not hold up the window. Each finished
    /// card reaches `recentJson` through the Qt thread, unless the list has changed since.
    fn show_recent(mut self: Pin<&mut Self>, list: &[String]) {
        let store = recent::recent_store(list);
        self.as_mut().set_recent_json(q(&recent::recent_view(list)));
        self.as_mut().set_recent_store(q(&store));

        let qt = self.qt_thread();
        let language = self.rust().language;
        let list = list.to_vec();
        std::thread::spawn(move || {
            let cache = folders::cache_dir().unwrap_or_else(std::env::temp_dir);
            let mut cards = Vec::new();
            for path in &list {
                cards.push(klappe_services::project_card(
                    Path::new(path),
                    &cache,
                    language,
                ));
                let json = recent::cards_view(&list, &cards);
                let store = store.clone();
                // Fails only when the window is gone; then nobody waits for the cards.
                let _ = qt.queue(move |mut this| {
                    if this.recent_store.to_string() == store {
                        this.as_mut().set_recent_json(q(&json));
                    }
                });
            }
        });
    }
}
