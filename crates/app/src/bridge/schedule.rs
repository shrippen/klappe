//! The shooting schedule (Drehplan, D-79): the window asks for the version on view while its
//! module shows, and sends each change as one `ScheduleEdit`.

use super::q;
use super::qobject;
use super::view::to_json;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{
    Field, ProjectEdit, ScheduleChoices, ScheduleEdit, ScheduleName, ScheduleView, ServiceError,
    SortKey,
};

/// What the schedule module reads.
#[derive(serde::Serialize)]
struct Board {
    versions: Vec<ScheduleName>,
    shown: Option<ScheduleView>,
    choices: ScheduleChoices,
}

impl qobject::Controller {
    /// The versions and the one to show: `id`, else the active one, else the first. `sort`, a
    /// JSON list of sort keys, orders the scenes on no day.
    pub(super) fn schedule_json(mut self: Pin<&mut Self>, id: &QString, sort: &QString) -> QString {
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
        let sort: Vec<SortKey> = serde_json::from_str(&sort.to_string()).unwrap_or_default();
        let shown = chosen.and_then(|v| s.schedule_sorted(&v.id, &sort));
        let choices = ScheduleChoices::default();

        let board = q(&to_json(&Board {
            versions,
            shown,
            choices,
        }));
        // What can be reported is part of the project's view.
        if reports_changed {
            self.refresh();
        }

        board
    }

    /// What the `ScheduleEdit` `edit` (a rough plan or a splitting) would give; empty when it
    /// would be refused.
    pub(super) fn preview_schedule(&self, edit: &QString) -> QString {
        let edit = serde_json::from_str::<ScheduleEdit>(&edit.to_string()).ok();
        let session = self.rust().session.as_ref();
        let found = edit
            .zip(session)
            .and_then(|(edit, s)| s.preview_plan(&edit).ok());

        q(&found.map_or_else(String::new, |p| to_json(&p)))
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
