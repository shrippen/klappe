//! Edits of a shooting location's profile (K-61, D-80).

use klappe_model::{LocationKind, LocationProfile, Project};

use super::{name_of, team::check_person};
use crate::error::ServiceError;

/// Edits of one shooting location beyond its set.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub enum LocationEdit {
    /// Name and profile in one step. Refused: an empty name, an unknown location or contact.
    SetProfile {
        id: String,
        name: String,
        kind: Option<LocationKind>,
        address: String,
        description: String,
        contact: Option<String>,
    },
}

/// What the edits of a location do.
pub(super) fn apply(project: &mut Project, edit: &LocationEdit) -> Result<(), ServiceError> {
    match edit {
        LocationEdit::SetProfile {
            id,
            name,
            kind,
            address,
            description,
            contact,
        } => {
            let profile = LocationProfile {
                kind: *kind,
                address: address.trim().to_owned(),
                description: description.trim().to_owned(),
                contact: contact.clone(),
            };
            set_profile(project, id, name, profile)
        }
    }
}

fn set_profile(
    project: &mut Project,
    id: &str,
    name: &str,
    profile: LocationProfile,
) -> Result<(), ServiceError> {
    let name = name_of(name)?;
    let kept = project
        .location(id)
        .and_then(|l| l.profile.contact.as_deref());
    // A contact gone by a change from outside stays until another one is chosen.
    if let Some(person) = profile.contact.as_deref().filter(|c| Some(*c) != kept) {
        check_person(project, person)?;
    }

    let Some(location) = project.locations.iter_mut().find(|l| l.id == id) else {
        return Err(ServiceError::NoLocation(id.to_owned()));
    };
    location.name = name;
    location.profile = profile;

    Ok(())
}
