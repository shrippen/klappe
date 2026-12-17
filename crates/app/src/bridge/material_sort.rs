//! Sorting the files of a source into folders (D-68, M4): the preview at once, the moving and
//! its undo on a thread, like the reading of a source.

use super::material::id_of;
use super::q;
use super::qobject;
use super::view::to_json;
use crate::catalog::Language;
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_services::{
    error_text, list_progress_text, list_warning, sorted_text, unsorted_text, Materials, OnFile,
    ProxyPlace, ServiceError, SortOptions, Sorted,
};
use std::time::{Duration, Instant};

/// Between two lines of progress.
const PROGRESS_PAUSE: Duration = Duration::from_millis(200);

/// How a sorting ended, in words.
struct Said {
    status: String,
    /// Stays in view until the next one; empty for none.
    notice: String,
}

impl Said {
    fn of(language: Language, status: fn(Language, &Sorted) -> String, sorted: &Sorted) -> Self {
        Said {
            status: status(language, sorted),
            notice: list_warning(language, sorted),
        }
    }
}

/// The options the dialog holds.
fn options_of(folders: &QString, proxy_folder: bool) -> SortOptions {
    SortOptions {
        template: folders.to_string(),
        proxies: match proxy_folder {
            true => ProxyPlace::Subfolder,
            false => ProxyPlace::AsTheyLie,
        },
    }
}

impl qobject::Controller {
    pub(super) fn material_sort_preview(
        mut self: Pin<&mut Self>,
        source: &QString,
        folders: &QString,
        proxy_folder: bool,
    ) -> QString {
        let language = self.rust().language;
        let options = id_of(folders).map(|_| options_of(folders, proxy_folder));
        let preview = self
            .as_mut()
            .materials()
            .map(|m| m.and_then(|m| m.sort_preview(language, &source.to_string(), options)));

        match preview {
            Some(Ok(preview)) => q(&to_json(&preview)),
            Some(Err(e)) => {
                self.say(error_text(language, &e));
                QString::default()
            }
            None => QString::default(),
        }
    }

    pub(super) fn material_sort(
        self: Pin<&mut Self>,
        source: &QString,
        folders: &QString,
        proxy_folder: bool,
        shown: &QString,
    ) -> bool {
        let options = options_of(folders, proxy_folder);
        let shown = shown.to_string();

        self.move_files(source, move |materials, language, id, on_file| {
            materials
                .sort_files(language, id, &options, &shown, on_file)
                .map(|sorted| Said::of(language, sorted_text, &sorted))
        })
    }

    pub(super) fn material_sort_undo(
        self: Pin<&mut Self>,
        source: &QString,
        shown: &QString,
    ) -> bool {
        let shown = shown.to_string();

        self.move_files(source, move |materials, language, id, on_file| {
            materials
                .undo_sort(id, &shown, on_file)
                .map(|sorted| Said::of(language, unsorted_text, &sorted))
        })
    }

    pub(super) fn material_drop_run(self: Pin<&mut Self>, device: &QString) -> bool {
        self.material_edit(|m| m.drop_klecks_run(&device.to_string()))
    }

    /// Runs `work` on the source's files on a thread of its own; the status line says how it
    /// ended. `false` while a source is busy or without a project.
    fn move_files(
        mut self: Pin<&mut Self>,
        source: &QString,
        work: impl FnOnce(&Materials, Language, &str, OnFile) -> Result<Said, ServiceError>
            + Send
            + 'static,
    ) -> bool {
        if !self.material_busy().is_empty() {
            return false;
        }
        let language = self.rust().language;
        let materials = match self.as_mut().materials() {
            Some(Ok(materials)) => materials,
            Some(Err(e)) => {
                self.say(error_text(language, &e));
                return false;
            }
            None => return false,
        };

        self.as_mut().set_material_notice(QString::default());
        self.as_mut().set_material_busy(source.clone());
        let qt = self.qt_thread();
        let id = source.to_string();
        std::thread::spawn(move || {
            let mut shown = None;
            let mut on_file = |done: usize, all: usize| {
                // Small files come faster than anyone reads.
                if shown.is_some_and(|at: Instant| at.elapsed() < PROGRESS_PAUSE) {
                    return;
                }
                shown = Some(Instant::now());
                let text = list_progress_text(language, done, all);
                let _ = qt.queue(move |this| this.say(text));
            };
            // Words are made here: the error type stays on this thread.
            let said = work(&materials, language, &id, &mut on_file).unwrap_or_else(|e| Said {
                status: error_text(language, &e),
                notice: String::new(),
            });

            // Fails only when the window is gone; then nobody reads the result.
            let _ = qt.queue(move |mut this| {
                // The data first: whoever sees the source free reads the new paths.
                this.as_mut().material_show(&QString::default());
                this.as_mut().set_material_busy(QString::default());
                this.as_mut().set_material_notice(q(&said.notice));
                this.as_mut().say(said.status);
                // An offload that came meanwhile waits for its turn.
                this.rescan_next();
            });
        });

        true
    }
}
