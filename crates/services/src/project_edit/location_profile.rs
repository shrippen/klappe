//! Edits of a shooting location's profile (K-61, D-80).

use klappe_model::{LocationKind, LocationProfile, Project};

use super::{name_of, team::check_person};
use crate::error::ServiceError;
use crate::field::Field;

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
    /// Appends photos of `fotos/` (`Session::add_location_photos` puts them there); one the
    /// location has already is left out.
    AddPhotos {
        location: String,
        files: Vec<String>,
    },
    /// Puts the photo at position `index`, 0 for first.
    MovePhoto {
        location: String,
        file: String,
        index: usize,
    },
    RemovePhoto {
        location: String,
        file: String,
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
        LocationEdit::AddPhotos { location, files } => add_photos(project, location, files),
        LocationEdit::MovePhoto {
            location,
            file,
            index,
        } => {
            let photos = photos_of(project, location)?;
            let from = place_of(photos, file)?;
            let moved = photos.remove(from);
            photos.insert((*index).min(photos.len()), moved);
            Ok(())
        }
        LocationEdit::RemovePhoto { location, file } => {
            let photos = photos_of(project, location)?;
            let at = place_of(photos, file)?;
            photos.remove(at);
            Ok(())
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

fn photos_of<'a>(project: &'a mut Project, id: &str) -> Result<&'a mut Vec<String>, ServiceError> {
    project
        .locations
        .iter_mut()
        .find(|l| l.id == id)
        .map(|l| &mut l.photos)
        .ok_or_else(|| ServiceError::NoLocation(id.to_owned()))
}

fn place_of(photos: &[String], file: &str) -> Result<usize, ServiceError> {
    photos
        .iter()
        .position(|p| p == file)
        .ok_or(ServiceError::Gone)
}

fn add_photos(project: &mut Project, id: &str, files: &[String]) -> Result<(), ServiceError> {
    if let Some(bad) = files.iter().find(|f| !klappe_store::is_photo_path(f)) {
        return Err(ServiceError::BadValue {
            field: Field::Name,
            value: bad.clone(),
        });
    }

    let photos = photos_of(project, id)?;
    for file in files {
        if !photos.contains(file) {
            photos.push(file.clone());
        }
    }

    Ok(())
}
