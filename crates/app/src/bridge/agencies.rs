//! The agencies and distribution lists of the team (N-54). A refusal goes to the status line
//! like every other edit.

use super::qobject;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::{ProjectEdit, ServiceError, TeamEdit};

/// The ids of a JSON array, as QML sends them.
fn ids_of(json: &QString) -> Vec<String> {
    serde_json::from_str(&json.to_string()).unwrap_or_default()
}

impl qobject::Controller {
    fn commit_team(self: Pin<&mut Self>, edit: TeamEdit) -> bool {
        self.commit_project(Ok::<_, ServiceError>(ProjectEdit::Team(edit)))
    }

    /// The new agency's id; empty when it was refused.
    pub(super) fn add_agency(mut self: Pin<&mut Self>, name: &QString) -> QString {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.add_agency(&name.to_string()));

        self.made(result)
    }

    pub(super) fn edit_agency(
        self: Pin<&mut Self>,
        id: &QString,
        name: &QString,
        contact_person: &QString,
        phone: &QString,
        mail: &QString,
    ) -> bool {
        self.commit_team(TeamEdit::EditAgency {
            id: id.to_string(),
            name: name.to_string(),
            contact_person: contact_person.to_string(),
            phone: phone.to_string(),
            mail: mail.to_string(),
        })
    }

    pub(super) fn remove_agency(self: Pin<&mut Self>, id: &QString) -> bool {
        self.commit_team(TeamEdit::RemoveAgency { id: id.to_string() })
    }

    /// The new list's id; empty when it was refused.
    pub(super) fn add_list(mut self: Pin<&mut Self>, name: &QString) -> QString {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.add_list(&name.to_string()));

        self.made(result)
    }

    pub(super) fn rename_list(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool {
        self.commit_team(TeamEdit::RenameList {
            id: id.to_string(),
            name: name.to_string(),
        })
    }

    pub(super) fn set_list_members(
        self: Pin<&mut Self>,
        id: &QString,
        persons: &QString,
        agencies: &QString,
    ) -> bool {
        self.commit_team(TeamEdit::SetListMembers {
            id: id.to_string(),
            persons: ids_of(persons),
            agencies: ids_of(agencies),
        })
    }

    pub(super) fn remove_list(self: Pin<&mut Self>, id: &QString) -> bool {
        self.commit_team(TeamEdit::RemoveList { id: id.to_string() })
    }
}
