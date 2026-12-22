//! The project's photos (`fotos/`): adding them to a location, and clearing away those nobody
//! names, only at a save, so Undo gets a removed photo back.
//!
//! Only what had no owner when the project was opened is cleared: a file that arrives later
//! (sync, Git, another window) may be named by a location file that is not here yet.

use std::collections::HashSet;
use std::path::Path;

use klappe_model::Project;

use super::{BackupState, Session};
use crate::error::ServiceError;
use crate::project_edit::{LocationEdit, ProjectEdit};

/// The photo files a project names.
fn named(project: &Project) -> impl Iterator<Item = &String> {
    project.locations.iter().flat_map(|l| &l.photos)
}

/// The photos of `dir` without an owner in `project`: what a later save may remove.
pub(super) fn orphans(dir: &Path, project: &Project) -> Result<HashSet<String>, ServiceError> {
    let mut files = klappe_store::photo_files(dir)?;
    for file in named(project) {
        files.remove(file);
    }

    Ok(files)
}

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

    /// Removes the orphans of the opening that neither the project nor an undo or redo state
    /// names. Not while a backup or a change from outside waits for an answer: it may name one.
    /// A file that cannot be removed stays an orphan; the save before it is done all the same.
    pub(super) fn sweep_photos(&mut self) {
        let waiting = self.backup != BackupState::None || !self.conflicts.is_empty();
        if waiting || self.orphans.is_empty() {
            return;
        }

        let kept: HashSet<&String> = self
            .states()
            .chain(std::iter::once(&self.project))
            .flat_map(named)
            .collect();
        let gone: Vec<String> = self
            .orphans
            .iter()
            .filter(|f| !kept.contains(f))
            .cloned()
            .collect();
        for file in gone {
            if klappe_store::remove_photo(&self.dir, &file).is_ok() {
                self.orphans.remove(&file);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use klappe_model::Venue;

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

    #[test]
    fn a_removed_photo_can_be_undone_and_goes_at_a_later_save() {
        let (dir, mut s) = project_in("photo-undo");
        let id = s
            .add_location("Hof", Venue::Outdoor, (8.0, 5.0), 2.6, None)
            .unwrap();
        s.add_location_photos(&id, &[JPEG.to_vec()]).unwrap();
        let file = photos(&s, &id)[0].clone();
        s.save(OnOutside::Ask).unwrap();

        s.edit_project(ProjectEdit::Location(LocationEdit::RemovePhoto {
            location: id.clone(),
            file: file.clone(),
        }))
        .unwrap();
        s.save(OnOutside::Ask).unwrap();
        assert!(dir.join(&file).exists(), "undo needs the file");
        s.undo();
        assert_eq!(photos(&s, &id), std::slice::from_ref(&file));
        s.redo();
        s.save(OnOutside::Ask).unwrap();

        let mut s = Session::open(&dir).unwrap();
        assert!(dir.join(&file).exists(), "opening removes nothing");
        s.save(OnOutside::Ask).unwrap();
        assert!(!dir.join(&file).exists());
    }

    /// The project is written when the photos are cleared, so a photo that cannot go is no
    /// failed save. A folder in its place cannot be removed as a file.
    #[test]
    fn a_photo_that_cannot_go_does_not_fail_the_save() {
        let (dir, s) = project_in("photo-stuck");
        drop(s);
        let stuck = dir.join("fotos").join(format!("{}.jpg", "a".repeat(32)));
        std::fs::create_dir_all(stuck.join("inside")).unwrap();

        let mut s = Session::open(&dir).unwrap();

        assert!(s.save(OnOutside::Ask).is_ok());
        assert!(stuck.exists());
    }

    #[test]
    fn a_photo_that_arrives_after_opening_stays() {
        let (dir, mut s) = project_in("photo-late");

        let file = klappe_store::add_photo(&dir, JPEG).unwrap();
        s.save(OnOutside::Ask).unwrap();

        assert!(dir.join(file).exists());
    }
}
