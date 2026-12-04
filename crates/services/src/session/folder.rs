//! The open project's folder: its name follows the title, and it can move (D-67). Both write
//! to the disk, so neither is an undo step.

use std::path::Path;

use super::{check_title, OnOutside, Saved, Session};
use crate::error::ServiceError;

impl Session {
    /// Gives the open project the title `title` and its folder the name `<title>.klappe`
    /// (see `rename_project`). The project is saved first; a file changed outside and here
    /// is `Conflict` and nothing happens. The session goes on in the renamed folder, also when
    /// the title cannot be saved in it afterwards (the error says so; `dir` has changed).
    /// Refused: an empty title.
    pub fn rename_folder(&mut self, title: &str) -> Result<Saved, ServiceError> {
        let title = check_title(title)?;
        if self.save(OnOutside::Ask)? == Saved::Conflict {
            return Ok(Saved::Conflict);
        }

        // The folder first: a rename that fails leaves the title as it was.
        self.dir = crate::folder::name_folder(&self.dir, title)?;
        if self.project.title != title {
            // Written at once, not with the next save: the folder is named after it.
            self.set_title(title);
            self.save(OnOutside::Ask)?;
        }

        Ok(Saved::Done)
    }

    /// Moves the open project's folder below `parent` (see `move_project`). The project is
    /// saved first; a file changed outside and here is `Conflict` and nothing happens. The
    /// session goes on in the new folder.
    pub fn move_folder(&mut self, parent: &Path) -> Result<Saved, ServiceError> {
        if self.save(OnOutside::Ask)? == Saved::Conflict {
            return Ok(Saved::Conflict);
        }

        self.dir = crate::folder::move_project(&self.dir, parent)?;

        Ok(Saved::Done)
    }
}
