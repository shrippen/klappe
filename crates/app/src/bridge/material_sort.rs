//! Sorting the files of a source into folders (D-68, M4): the preview at once, the moving, its
//! undo and the copy to another folder (D-80) on a thread, like the reading of a source.

use super::material::id_of;
use super::q;
use super::qobject;
use super::view::to_json;
use crate::catalog::Language;
use crate::fileurl;
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_services::{
    copied_text, copy_progress_text, error_text, list_progress_text, list_warning, sorted_text,
    undone_copy_text, unsorted_text, CopyCount, CopyRequest, CopyWatch, ListReport, Materials,
    OnFile, ProxyPlace, ServiceError, SortOptions, SortPreview,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Between two lines of progress.
const PROGRESS_PAUSE: Duration = Duration::from_millis(200);

/// Words for how many files moved, and what became of the checksum list.
type Done = fn(Language, usize, &ListReport) -> String;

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
        self: Pin<&mut Self>,
        source: &QString,
        folders: &QString,
        proxy_folder: bool,
    ) -> QString {
        let language = self.rust().language;
        let options = id_of(folders).map(|_| options_of(folders, proxy_folder));
        let source = source.to_string();

        self.preview_json(move |m| m.sort_preview(language, &source, options))
    }

    pub(super) fn material_copy_preview(
        self: Pin<&mut Self>,
        source: &QString,
        folders: &QString,
        proxy_folder: bool,
        target: &QString,
    ) -> QString {
        let language = self.rust().language;
        let options = id_of(folders).map(|_| options_of(folders, proxy_folder));
        let source = source.to_string();
        let target = fileurl::to_path(&target.to_string());

        self.preview_json(move |m| m.copy_preview(language, &source, options, &target))
    }

    /// The preview as JSON; empty when refused (the status line says why).
    fn preview_json(
        mut self: Pin<&mut Self>,
        make: impl FnOnce(&Materials) -> Result<SortPreview, ServiceError>,
    ) -> QString {
        let language = self.rust().language;
        let preview = self.as_mut().materials().map(|m| m.and_then(|m| make(&m)));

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

        self.move_files(
            source,
            sorted_text,
            move |materials, language, id, on_file| {
                materials.sort_files(language, id, &options, &shown, on_file)
            },
        )
    }

    pub(super) fn material_sort_undo(
        self: Pin<&mut Self>,
        source: &QString,
        shown: &QString,
    ) -> bool {
        let shown = shown.to_string();

        self.move_files(source, unsorted_text, move |materials, _, id, on_file| {
            materials.undo_sort(id, &shown, on_file)
        })
    }

    pub(super) fn material_copy(
        mut self: Pin<&mut Self>,
        source: &QString,
        folders: &QString,
        proxy_folder: bool,
        shown: &QString,
        target: &QString,
    ) -> bool {
        let request = CopyRequest {
            source: source.to_string(),
            options: options_of(folders, proxy_folder),
            shown: shown.to_string(),
            target: fileurl::to_path(&target.to_string()),
        };
        let Some(materials) = self.as_mut().start_files(source) else {
            return false;
        };
        let language = self.rust().language;
        let cancel = Arc::new(AtomicBool::new(false));
        self.as_mut().rust_mut().get_mut().copy_cancel = cancel.clone();
        let none = CopyCount::default();
        self.as_mut()
            .set_material_copying(q(&copy_progress_text(language, &none)));
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let mut shown = None;
            let mut on_count = |count: CopyCount| {
                if shown.is_some_and(|at: Instant| at.elapsed() < PROGRESS_PAUSE) {
                    return;
                }
                shown = Some(Instant::now());
                let text = copy_progress_text(language, &count);
                let _ = qt.queue(move |this| this.set_material_copying(q(&text)));
            };
            let watch = CopyWatch {
                cancel: &cancel,
                on_count: &mut on_count,
                on_file: &mut |done, all| {
                    let text = list_progress_text(language, done, all);
                    let _ = qt.queue(move |this| this.say(text));
                },
            };
            // Words are made here: the error type stays on this thread.
            let text = match materials.copy_source(language, &request, watch) {
                Ok(report) => copied_text(language, &report),
                Err(e) => error_text(language, &e),
            };
            let warning = list_warning(language, &materials.take_list_report());

            // Fails only when the window is gone; then nobody reads the result.
            let _ = qt.queue(move |mut this| {
                this.as_mut().material_show(&QString::default());
                this.as_mut().add_list_warning(&warning, &text);
                this.as_mut().set_material_copying(QString::default());
                this.as_mut().set_material_busy(QString::default());
                // The notice holds the list; the status line its first line.
                let first = text.lines().next().unwrap_or_default().to_string();
                this.as_mut().say(first);
                this.rescan_next();
            });
        });

        true
    }

    pub(super) fn material_copy_cancel(self: Pin<&mut Self>) {
        self.rust().copy_cancel.store(true, Ordering::Relaxed);
    }

    /// Marks the source busy for a thread that moves or copies its files; `None` while a
    /// source is busy, without a project or when refused.
    fn start_files(mut self: Pin<&mut Self>, source: &QString) -> Option<Materials> {
        if !self.material_busy().is_empty() {
            return None;
        }
        let language = self.rust().language;
        let materials = match self.as_mut().materials() {
            Some(Ok(materials)) => materials,
            Some(Err(e)) => {
                self.say(error_text(language, &e));
                return None;
            }
            None => return None,
        };

        self.as_mut().forget_list_warning();
        self.as_mut().set_material_notice(QString::default());
        self.as_mut().set_material_busy(source.clone());

        Some(materials)
    }

    pub(super) fn material_drop_run(self: Pin<&mut Self>, device: &QString) -> bool {
        self.material_edit(|m| m.drop_klecks_run(&device.to_string()))
    }

    /// Runs `work` on the source's files on a thread of its own; the status line says how it
    /// ended. `false` while a source is busy or without a project.
    fn move_files(
        mut self: Pin<&mut Self>,
        source: &QString,
        done: Done,
        work: impl FnOnce(&Materials, Language, &str, OnFile) -> Result<usize, ServiceError>
            + Send
            + 'static,
    ) -> bool {
        let Some(materials) = self.as_mut().start_files(source) else {
            return false;
        };
        let language = self.rust().language;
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
            let moved = work(&materials, language, &id, &mut on_file);
            let list = materials.take_list_report();
            let warning = list_warning(language, &list);
            let status = match (moved, materials.take_copy_left()) {
                (Ok(_), Some(left)) => undone_copy_text(language, &left),
                (Ok(files), None) => done(language, files, &list),
                (Err(e), _) => error_text(language, &e),
            };

            // Fails only when the window is gone; then nobody reads the result.
            let _ = qt.queue(move |mut this| {
                // The data first: whoever sees the source free reads the new paths.
                this.as_mut().material_show(&QString::default());
                this.as_mut().add_list_warning(&warning, "");
                this.as_mut().set_material_busy(QString::default());
                this.as_mut().say(status);
                // An offload that came meanwhile waits for its turn.
                this.rescan_next();
            });
        });

        true
    }
}
