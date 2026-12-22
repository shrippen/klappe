//! The blocked times (N-51) of persons and shooting locations: each change is one
//! `BlockedEdit`; the rows come with the project's overview.

use super::qobject;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::{BlockedEdit, Field, ProjectEdit, ServiceError};

impl qobject::Controller {
    /// `edit` is a `BlockedEdit` as JSON, e.g.
    /// `{"RemoveBlocked":{"owner":{"Person":"a"},"index":0}}`.
    pub(super) fn edit_blocked(self: Pin<&mut Self>, edit: &QString) -> bool {
        let text = edit.to_string();
        let edit = serde_json::from_str::<BlockedEdit>(&text)
            .map(ProjectEdit::Blocked)
            .map_err(|_| ServiceError::BadValue {
                field: Field::Date,
                value: text,
            });

        self.commit_project(edit)
    }
}
