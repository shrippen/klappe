//! The profile of a role (K-60): checked and put on its character.

use klappe_model::{Project, RoleProfile};

use crate::error::ServiceError;
use crate::field::Field;

/// Sets the profile of the character `id`, its texts trimmed. Refused: playing ages that do not
/// fit, and a sentence of more than one line.
pub(super) fn set(
    project: &mut Project,
    id: &str,
    profile: &RoleProfile,
) -> Result<(), ServiceError> {
    let profile = checked(profile)?;
    let Some(character) = project.characters.iter_mut().find(|c| c.id == id) else {
        return Err(ServiceError::NoCharacter(id.to_owned()));
    };
    character.profile = profile;

    Ok(())
}

fn checked(profile: &RoleProfile) -> Result<RoleProfile, ServiceError> {
    if !profile.has_usable_ages() {
        let shown = |age: Option<u32>| age.map(|a| a.to_string()).unwrap_or_default();
        return Err(ServiceError::BadValue {
            field: Field::Age,
            value: format!("{}-{}", shown(profile.age_from), shown(profile.age_to)),
        });
    }

    let summary = profile.summary.trim();
    if summary.contains(['\n', '\r']) {
        return Err(ServiceError::BadValue {
            field: Field::Description,
            value: summary.to_owned(),
        });
    }

    Ok(RoleProfile {
        summary: summary.to_owned(),
        description: profile.description.trim().to_owned(),
        ..profile.clone()
    })
}
