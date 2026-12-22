//! The locations module (K-61): a new location, its profile and its photos; the role's photo
//! (K-60) goes the same way.

use super::qobject;
use crate::{fileurl, photo};
use core::pin::Pin;
use cxx_qt::CxxQtType;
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

/// The photo of `file` (a path or `file://` URL) made ready for the project; `Err` is the name
/// of a file that is no readable image.
fn read_photo(file: &str) -> Result<Vec<u8>, String> {
    let path = fileurl::to_path(file);

    photo::shrink(&path).ok_or_else(|| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    })
}

impl qobject::Controller {
    fn say_unread(self: Pin<&mut Self>, names: &[String]) {
        let text = self
            .rust()
            .language
            .text("locations.photoBad")
            .replace("{names}", &names.join(", "));
        self.say(text);
    }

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

    pub(super) fn add_location_photos(
        mut self: Pin<&mut Self>,
        id: &QString,
        files: &QString,
    ) -> bool {
        let files: Vec<String> = serde_json::from_str(&files.to_string()).unwrap_or_default();
        let (mut photos, mut unread) = (Vec::new(), Vec::new());
        for file in files {
            match read_photo(&file) {
                Ok(bytes) => photos.push(bytes),
                Err(name) => unread.push(name),
            }
        }

        let id = id.to_string();
        let result = match photos.is_empty() {
            true => None,
            false => self
                .as_mut()
                .session()
                .map(|s| s.add_location_photos(&id, &photos)),
        };
        let added = self.as_mut().report(result);
        if unread.is_empty() {
            return added;
        }

        self.say_unread(&unread);
        false
    }

    pub(super) fn set_role_photo(mut self: Pin<&mut Self>, id: &QString, file: &QString) -> bool {
        let photo = match read_photo(&file.to_string()) {
            Ok(bytes) => bytes,
            Err(name) => {
                self.say_unread(&[name]);
                return false;
            }
        };

        let id = id.to_string();
        let result = self
            .as_mut()
            .session()
            .map(|s| s.set_role_photo(&id, &photo));
        self.report(result)
    }

    pub(super) fn remove_role_photo(self: Pin<&mut Self>, id: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::SetRolePhoto {
            id: id.to_string(),
            file: None,
        }))
    }

    pub(super) fn move_location_photo(
        self: Pin<&mut Self>,
        id: &QString,
        file: &QString,
        index: u32,
    ) -> bool {
        self.commit_project(Ok(ProjectEdit::Location(LocationEdit::MovePhoto {
            location: id.to_string(),
            file: file.to_string(),
            index: index as usize,
        })))
    }

    pub(super) fn remove_location_photo(
        self: Pin<&mut Self>,
        id: &QString,
        file: &QString,
    ) -> bool {
        self.commit_project(Ok(ProjectEdit::Location(LocationEdit::RemovePhoto {
            location: id.to_string(),
            file: file.to_string(),
        })))
    }
}
