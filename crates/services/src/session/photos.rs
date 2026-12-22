//! Adding photos (`fotos/`) to a location or a role. Klappe removes none of these files: an undo step,
//! another window or a sync still waiting may name one this session knows nothing of.

use super::Session;
use crate::error::ServiceError;
use crate::project_edit::{LocationEdit, ProjectEdit};

impl Session {
    /// Puts the JPEGs into `fotos/` and appends them to the location `id`; one undo step. The
    /// bytes are taken as they are: the caller has rewritten them without metadata.
    pub fn add_location_photos(
        &mut self,
        id: &str,
        photos: &[Vec<u8>],
    ) -> Result<(), ServiceError> {
        if self.project.location(id).is_none() {
            return Err(ServiceError::NoLocation(id.to_owned()));
        }
        self.check_folder()?;

        let files = photos
            .iter()
            .map(|bytes| klappe_store::add_photo(&self.dir, bytes))
            .collect::<Result<Vec<_>, _>>()?;

        self.edit_project(ProjectEdit::Location(LocationEdit::AddPhotos {
            location: id.to_owned(),
            files,
        }))
    }

    /// Puts the JPEG into `fotos/` and makes it the photo of the role `id`; one undo step. The
    /// bytes are taken as for `add_location_photos`.
    pub fn set_role_photo(&mut self, id: &str, photo: &[u8]) -> Result<(), ServiceError> {
        if self.project.character(id).is_none() {
            return Err(ServiceError::NoCharacter(id.to_owned()));
        }
        self.check_folder()?;

        let file = klappe_store::add_photo(&self.dir, photo)?;

        self.edit_project(ProjectEdit::SetRolePhoto {
            id: id.to_owned(),
            file: Some(file),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use klappe_model::{LocationKind, Venue};

    use super::super::OnOutside;
    use super::*;
    use crate::catalog::Language;

    /// A JPEG frame header; enough for the store.
    const JPEG: &[u8] = &[
        0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x08, 0x00, 0x08, 0x03, 0x01, 0x22, 0x00,
        0x02, 0x11, 0x01, 0x03, 0x11, 0x01, 0xFF, 0xD9,
    ];

    /// An empty project of its own folder.
    fn project_in(name: &str) -> (std::path::PathBuf, Session) {
        let temp = std::env::temp_dir().join(format!("klappe-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        std::fs::create_dir_all(&temp).unwrap();
        let dir = temp.join("f.klappe");
        let session = Session::create(&dir, "F", Language::German).unwrap();

        (dir, session)
    }

    fn photos(s: &Session, id: &str) -> Vec<String> {
        s.project().location(id).unwrap().photos.clone()
    }

    /// Another window that opens and saves meanwhile, or the undo after it, finds the file.
    #[test]
    fn a_removed_photo_stays_for_undo_and_other_windows() {
        let (dir, mut s) = project_in("photo-undo");
        let id = s
            .add_location("Hof", Venue::Outdoor, (8.0, 5.0), 2.6, None)
            .unwrap();
        s.save(OnOutside::Ask).unwrap();
        s.add_location_photos(&id, &[JPEG.to_vec()]).unwrap();
        let file = photos(&s, &id)[0].clone();

        let mut other = Session::open(&dir).unwrap();
        other.save(OnOutside::Ask).unwrap();
        assert!(dir.join(&file).exists(), "added, not saved yet");

        s.save(OnOutside::Ask).unwrap();
        s.edit_project(ProjectEdit::Location(LocationEdit::RemovePhoto {
            location: id.clone(),
            file: file.clone(),
        }))
        .unwrap();
        s.save(OnOutside::Ask).unwrap();
        let mut other = Session::open(&dir).unwrap();
        other.save(OnOutside::Ask).unwrap();
        s.undo();

        assert_eq!(photos(&s, &id), std::slice::from_ref(&file));
        assert!(dir.join(&file).exists(), "undo needs the file");
    }

    #[test]
    fn a_profile_is_saved_and_loaded() {
        let (dir, mut s) = project_in("photo-profile");
        let id = s
            .add_location("Hof", Venue::Outdoor, (8.0, 5.0), 2.6, None)
            .unwrap();
        s.edit_project(ProjectEdit::Location(LocationEdit::SetProfile {
            id: id.clone(),
            name: "Burghof".to_owned(),
            kind: Some(LocationKind::Motive),
            address: "Weg 1\n99817 Eisenach".to_owned(),
            description: "Groß.".to_owned(),
            contact: None,
        }))
        .unwrap();
        s.add_location_photos(&id, &[JPEG.to_vec()]).unwrap();
        s.save(OnOutside::Ask).unwrap();

        let loaded = Session::open(&dir).unwrap();

        let (old, new) = (s.project().location(&id), loaded.project().location(&id));
        assert_eq!(old.unwrap().profile, new.unwrap().profile);
        assert_eq!(new.unwrap().profile.address, "Weg 1\n99817 Eisenach");
        assert_eq!(photos(&s, &id), photos(&loaded, &id));
    }
}
