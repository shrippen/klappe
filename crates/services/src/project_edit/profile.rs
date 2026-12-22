//! The profile of a role (K-60): checked and put on its character. Its photo is set apart, so a
//! changed field never drops it.

use klappe_model::{Project, RoleProfile};

use crate::error::ServiceError;
use crate::field::Field;

/// Sets the profile of the character `id`, its texts trimmed and the sentence on one line; the
/// photo stays. Refused: playing ages that do not fit.
pub(super) fn set(
    project: &mut Project,
    id: &str,
    profile: &RoleProfile,
) -> Result<(), ServiceError> {
    let profile = checked(profile)?;
    let kept = profile_of(project, id)?;
    *kept = RoleProfile {
        photo: kept.photo.take(),
        ..profile
    };

    Ok(())
}

/// Sets or removes the photo of the character `id`. Refused: a path that is no photo of `fotos/`.
pub(super) fn set_photo(
    project: &mut Project,
    id: &str,
    file: Option<&str>,
) -> Result<(), ServiceError> {
    if let Some(bad) = file.filter(|f| !klappe_store::is_photo_path(f)) {
        return Err(ServiceError::BadValue {
            field: Field::Name,
            value: bad.to_owned(),
        });
    }

    profile_of(project, id)?.photo = file.map(str::to_owned);

    Ok(())
}

fn profile_of<'a>(project: &'a mut Project, id: &str) -> Result<&'a mut RoleProfile, ServiceError> {
    project
        .characters
        .iter_mut()
        .find(|c| c.id == id)
        .map(|c| &mut c.profile)
        .ok_or_else(|| ServiceError::NoCharacter(id.to_owned()))
}

fn checked(profile: &RoleProfile) -> Result<RoleProfile, ServiceError> {
    if !profile.has_usable_ages() {
        let shown = |age: Option<u32>| age.map(|a| a.to_string()).unwrap_or_default();
        return Err(ServiceError::BadValue {
            field: Field::Age,
            value: format!("{}-{}", shown(profile.age_from), shown(profile.age_to)),
        });
    }

    let words: Vec<&str> = profile.summary.split_whitespace().collect();

    Ok(RoleProfile {
        // A pasted sentence may bring line breaks.
        summary: words.join(" "),
        description: profile.description.trim().to_owned(),
        ..profile.clone()
    })
}
