//! The locations module (K-61): a new location and its profile.

use super::qobject;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::{Field, LocationEdit, LocationKind, ProjectEdit, ServiceError};

/// The set a location made in the module starts with, in metres; the project dialog changes
/// it.
const NEW_SIZE_M: (f64, f64) = (10.0, 8.0);
const NEW_ROOM_HEIGHT_M: f64 = 2.6;

/// A kind's name as the form sends it; empty is none.
fn kind_of(name: &QString) -> Result<Option<LocationKind>, ServiceError> {
    let name = name.to_string();
    if name.is_empty() {
        return Ok(None);
    }

    LocationKind::ALL
        .into_iter()
        .find(|k| k.name() == name)
        .map(Some)
        .ok_or(ServiceError::BadValue {
            field: Field::Kind,
            value: name,
        })
}

impl qobject::Controller {
    pub(super) fn edit_location_profile(
        self: Pin<&mut Self>,
        id: &QString,
        name: &QString,
        kind: &QString,
        address: &QString,
        description: &QString,
        contact: &QString,
    ) -> bool {
        let edit = kind_of(kind).map(|kind| {
            ProjectEdit::Location(LocationEdit::SetProfile {
                id: id.to_string(),
                name: name.to_string(),
                kind,
                address: address.to_string(),
                description: description.to_string(),
                contact: Some(contact.to_string()).filter(|c| !c.is_empty()),
            })
        });
        self.commit_project(edit)
    }

    pub(super) fn add_named_location(mut self: Pin<&mut Self>, name: &QString) -> QString {
        let result = self.as_mut().session().map(|s| {
            let venue = s.new_venue("");

            s.add_location(
                &name.to_string(),
                venue,
                NEW_SIZE_M,
                NEW_ROOM_HEIGHT_M,
                None,
            )
        });

        self.made(result)
    }
}
