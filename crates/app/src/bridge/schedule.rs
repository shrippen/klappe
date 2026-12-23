//! The shooting schedule (Drehplan, D-79): the window asks for the version on view while its
//! module shows, and sends each change as one `ScheduleEdit`.

use super::q;
use super::qobject;
use super::view::to_json;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{Field, ProjectEdit, ScheduleEdit, ScheduleName, ScheduleView, ServiceError};

/// What the schedule module reads.
#[derive(serde::Serialize)]
struct Board {
    versions: Vec<ScheduleName>,
    shown: Option<ScheduleView>,
}

impl qobject::Controller {
    /// The versions and the one to show: `id`, else the active one, else the first.
    pub(super) fn schedule_json(mut self: Pin<&mut Self>, id: &QString) -> QString {
        let id = id.to_string();
        let mut rust = self.as_mut().rust_mut();
        let Some(s) = rust.session.as_mut() else {
            return q("");
        };
        // The reports of the schedule follow the version on view.
        let reports_changed = s.show_schedule(&id);
        let versions = s.schedule_list();
        let chosen = versions
            .iter()
            .find(|v| v.id == id)
            .or_else(|| versions.iter().find(|v| v.active))
            .or_else(|| versions.first());
        let shown = chosen.and_then(|v| s.schedule(&v.id));

        let board = q(&to_json(&Board { versions, shown }));
        // What can be reported is part of the project's view.
        if reports_changed {
            self.refresh();
        }

        board
    }

    /// `edit` is a `ScheduleEdit` as JSON, e.g. `{"RemoveDay":{"schedule":"a","day":"b"}}`.
    pub(super) fn edit_schedule(self: Pin<&mut Self>, edit: &QString) -> bool {
        let text = edit.to_string();
        let edit = serde_json::from_str::<ScheduleEdit>(&text)
            .map(ProjectEdit::Schedule)
            .map_err(|_| ServiceError::BadValue {
                field: Field::Kind,
                value: text,
            });

        self.commit_project(edit)
    }
}
