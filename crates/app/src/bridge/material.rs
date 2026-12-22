//! The material of the project (D-68): sources, recordings, roles and suggestions. The data
//! goes to the window as `materialJson`; every call that changes a catalogue builds it again.
//! Reading a source can take minutes (exiftool once, ffprobe per clip), so it runs on a thread
//! of its own, like the video, and the window shows `materialBusy` meanwhile.

use super::qobject;
use super::view::to_json;
use super::{q, ControllerRust};
use crate::fileurl;
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_services::{
    error_text, list_warning, missing_tool_text, Field, Materials, ProbeTool, ServiceError,
};

/// Between the hints of the programs that are missing.
const NOTICE_SEPARATOR: &str = " ";

/// The take as typed; empty is none.
fn take_of(text: &QString) -> Result<Option<u32>, ServiceError> {
    let text = text.to_string();
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }

    text.parse().map(Some).map_err(|_| ServiceError::BadValue {
        field: Field::Number,
        value: text.to_owned(),
    })
}

/// An id; empty is none.
pub(super) fn id_of(id: &QString) -> Option<String> {
    Some(id.to_string()).filter(|id| !id.is_empty())
}

impl ControllerRust {
    /// What the window knew of the material goes with the project.
    pub(super) fn forget_material(&mut self) {
        self.material_json = QString::default();
        self.material_source = String::new();
        self.offload = Default::default();
    }
}

impl qobject::Controller {
    /// The project's material; `None` without a project.
    pub(super) fn materials(self: Pin<&mut Self>) -> Option<Result<Materials, ServiceError>> {
        self.session().map(|s| s.materials())
    }

    /// Forgets the material of the project that went: the data, the notice, the source in view.
    pub(super) fn material_reset(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().get_mut().forget_material();
        self.as_mut().set_material_json(QString::default());
        self.as_mut().set_material_notice(QString::default());
        self.set_offload_waiting(QString::default());
    }

    /// Builds `materialJson` for `source` again, the one in view when it is empty.
    pub(super) fn material_show(mut self: Pin<&mut Self>, source: &QString) {
        if !source.is_empty() {
            self.as_mut().rust_mut().get_mut().material_source = source.to_string();
        }
        let language = self.rust().language;
        let source = self.rust().material_source.clone();
        let view = self
            .as_mut()
            .materials()
            .map(|m| m.and_then(|m| m.view(language, &source)));
        self.as_mut().show_device();
        let view = match view {
            Some(Ok(view)) => view,
            Some(Err(e)) => {
                self.as_mut().say(error_text(language, &e));
                return;
            }
            None => {
                self.material_reset();
                return;
            }
        };

        self.as_mut().rust_mut().get_mut().material_source = view.current.clone();
        self.set_material_json(q(&to_json(&view)));
    }

    /// Runs one change on the material and shows the result; `false` when it was refused (the
    /// status line says why) or a source is being read, which would write the catalogue under it.
    pub(super) fn material_edit(
        mut self: Pin<&mut Self>,
        change: impl FnOnce(&Materials) -> Result<(), ServiceError>,
    ) -> bool {
        if !self.material_busy().is_empty() {
            return false;
        }
        let language = self.rust().language;
        let result = self
            .as_mut()
            .materials()
            .map(|m| m.and_then(|m| change(&m)));
        let Some(result) = result else {
            return false;
        };

        let done = result.is_ok();
        if let Err(e) = result {
            self.as_mut().say(error_text(language, &e));
        }
        self.material_show(&QString::default());

        done
    }

    /// Adds the folder as a source named after it and reads it. The id; empty when refused.
    pub(super) fn material_add(mut self: Pin<&mut Self>, folder: &QString) -> QString {
        let folder = fileurl::to_path(&folder.to_string());
        let name = folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut added = String::new();
        let done = self.as_mut().material_edit(|m| {
            added = m.add_source(&name, &folder)?;

            Ok(())
        });
        if !done {
            return QString::default();
        }

        let id = q(&added);
        self.as_mut().material_show(&id);
        self.as_mut().material_rescan(&id);

        id
    }

    pub(super) fn material_accept(
        self: Pin<&mut Self>,
        source: &QString,
        recording: &QString,
        key: &QString,
    ) -> bool {
        self.material_edit(|m| {
            m.accept(
                &source.to_string(),
                &recording.to_string(),
                &key.to_string(),
            )
        })
    }

    pub(super) fn material_reject(
        self: Pin<&mut Self>,
        source: &QString,
        recording: &QString,
        key: &QString,
    ) -> bool {
        self.material_edit(|m| {
            m.reject(
                &source.to_string(),
                &recording.to_string(),
                &key.to_string(),
            )
        })
    }

    /// The role of a recording; an empty id clears it.
    pub(super) fn material_role(
        self: Pin<&mut Self>,
        source: &QString,
        recording: &QString,
        role: &QString,
    ) -> bool {
        self.material_edit(|m| {
            m.set_role(
                &source.to_string(),
                &recording.to_string(),
                id_of(role).as_deref(),
            )
        })
    }

    /// Where a recording belongs: scene and shot ids, empty for none, and the take as typed.
    pub(super) fn material_assign(
        mut self: Pin<&mut Self>,
        source: &QString,
        recording: &QString,
        scene: &QString,
        shot: &QString,
        take: &QString,
    ) -> bool {
        let take = match take_of(take) {
            Ok(take) => take,
            Err(e) => {
                let language = self.rust().language;
                self.as_mut().say(error_text(language, &e));
                return false;
            }
        };

        self.material_edit(|m| {
            m.set_slate(
                &source.to_string(),
                &recording.to_string(),
                id_of(scene).as_deref(),
                id_of(shot).as_deref(),
                take,
            )
        })
    }

    pub(super) fn material_forget(self: Pin<&mut Self>, source: &QString, path: &QString) -> bool {
        self.material_edit(|m| m.forget_file(&source.to_string(), &path.to_string()))
    }

    /// `true` (and the status line says why) while a source is read: the thread writes into the
    /// open project's folder, so that folder stays and stays open until it is done.
    pub(super) fn reading_refuses(mut self: Pin<&mut Self>) -> bool {
        if self.material_busy().is_empty() {
            return false;
        }
        let language = self.rust().language;
        self.as_mut().say(language.text("material.busyProject"));
        true
    }

    /// Reads the source's folder again on a thread of its own; the notice says which program is
    /// missing. `true` if it started.
    pub(super) fn material_rescan(mut self: Pin<&mut Self>, source: &QString) -> bool {
        if self.material_busy().is_empty() {
            self.as_mut().forget_list_warning();
        }
        self.rescan_with(source, String::new(), Vec::new())
    }

    /// The user started something new: the warning of the last sorting was seen.
    pub(super) fn forget_list_warning(self: Pin<&mut Self>) {
        self.rust_mut().get_mut().offload.list_warning.clear();
    }

    /// Shows `notice` below the warnings about the checksum list, see `Offloads::warn`.
    pub(super) fn add_list_warning(mut self: Pin<&mut Self>, found: &str, notice: &str) {
        let offload = &mut self.as_mut().rust_mut().get_mut().offload;
        let shown = offload.warn(found, notice);

        self.set_material_notice(q(&shown));
    }

    /// `material_rescan`, with `lead` (what an offload read in) before the notice when done and
    /// the offload `runs` that count as read in once the reading succeeded.
    pub(super) fn rescan_with(
        mut self: Pin<&mut Self>,
        source: &QString,
        lead: String,
        runs: Vec<String>,
    ) -> bool {
        if !self.material_busy().is_empty() {
            return false;
        }
        let language = self.rust().language;
        let materials = match self.as_mut().materials() {
            Some(Ok(materials)) => materials,
            Some(Err(e)) => {
                self.as_mut().say(error_text(language, &e));
                return false;
            }
            None => return false,
        };

        self.as_mut().set_material_busy(source.clone());
        let warning = self.rust().offload.list_warning.clone();
        self.as_mut().set_material_notice(q(&warning));
        let qt = self.qt_thread();
        let id = source.to_string();
        std::thread::spawn(move || {
            // Words are made here: the error type stays on this thread.
            // A run is read in only when its source was; a failure leaves it for the next look.
            let outcome = materials
                .rescan(&id)
                .and_then(|missing| {
                    materials.mark_offloads_read(&runs)?;

                    Ok(missing)
                })
                .map(|missing| notice_of(language, &missing, &lead))
                .map_err(|e| error_text(language, &e));
            let found = list_warning(language, &materials.take_list_report());

            // Fails only when the window is gone; then nobody reads the result.
            let _ = qt.queue(move |mut this| {
                let result = super::offload::outcome_of(&outcome);
                match outcome {
                    Ok(notice) => {
                        this.as_mut().add_list_warning(&found, &notice);
                        if !lead.is_empty() {
                            this.as_mut().say(lead);
                        }
                    }
                    Err(message) => {
                        this.as_mut().add_list_warning(&found, "");
                        this.as_mut().say(message);
                    }
                }
                // The data first: whoever sees the source free reads the new recordings.
                this.as_mut().material_show(&QString::default());
                this.as_mut().set_material_busy(QString::default());
                this.as_mut().offload_read(&runs, result);
                this.rescan_next();
            });
        });

        true
    }
}

/// What to tell: `lead`, then about the programs that were not found.
fn notice_of(language: crate::catalog::Language, missing: &[ProbeTool], lead: &str) -> String {
    let hints = missing
        .iter()
        .map(|tool| missing_tool_text(language, *tool))
        .collect::<Vec<_>>();

    std::iter::once(lead.to_string())
        .chain(hints)
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(NOTICE_SEPARATOR)
}
