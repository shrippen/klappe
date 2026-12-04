//! The projects of a device: a list of sheets, the name rule (LF-04) and deleting a project
//! (LF-63).
//!
//! ```text
//! device = [Sheet, Sheet, ...]      one sheet per project, each with its own id
//! same_name: trim, then compare without case ("DT05 " is "dt05")
//! ```

use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Now, Reg};
use crate::model::{Day, Entity, Sheet};

/// What a "new" with a name came to: a new entry, or the one that already has the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Added {
    New(Uuid),
    Existing(Uuid),
}

impl Added {
    pub fn id(self) -> Uuid {
        match self {
            Added::New(id) | Added::Existing(id) => id,
        }
    }

    pub fn is_new(self) -> bool {
        matches!(self, Added::New(_))
    }
}

/// Two names are the same when they differ only in the spaces at the edge or in case
/// (LF-04). The one comparison for days and projects.
pub fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// A day's or project's name as stored: trimmed; empty is refused, as the ZIP of the day
/// would be named after it.
pub fn clean_name(name: &str) -> Result<String, VfxError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(VfxError::EmptyName);
    }

    Ok(name.to_string())
}

/// The shown project of this name among `sheets`.
pub fn find_project<'a>(sheets: &'a [Sheet], name: &str) -> Option<&'a Sheet> {
    sheets
        .iter()
        .find(|s| s.shown() && same_name(&s.project.v, name))
}

/// What a replacing import leaves on this device: the projects of the backup, and the
/// projects `own` deleted that the backup does not hold: they stay in its trash.
pub fn replace_projects(own: &[Sheet], mut backup: Vec<Sheet>) -> Vec<Sheet> {
    let kept: Vec<Sheet> = own
        .iter()
        .filter(|s| s.is_deleted() && !s.shown() && !backup.iter().any(|b| b.id == s.id))
        .cloned()
        .collect();
    backup.extend(kept);

    backup
}

impl Sheet {
    /// Renames the project; an empty name is refused.
    pub fn rename(&mut self, name: &str, now: Now) -> Result<(), VfxError> {
        let name = clean_name(name)?;
        if self.project.v != name {
            self.project = Reg::new(name, now.mark);
        }

        Ok(())
    }

    /// A project is shown while it is not deleted, and after a deletion while it holds a
    /// day with entries the deleting device did not know (LF-61): deleting marks the days
    /// it knew, so a day that is shown now came later.
    pub fn shown(&self) -> bool {
        !self.is_deleted() || !self.live_days().is_empty()
    }

    /// The shown day of this name.
    pub fn find_day(&self, name: &str) -> Option<&Day> {
        self.live_days()
            .into_iter()
            .find(|d| same_name(&d.name.v, name))
    }

    /// Deletes the project with its days and what they hold; nothing is removed (LF-63).
    pub fn remove_project(&mut self, now: Now) {
        let days: Vec<Uuid> = self.live_days().iter().map(|d| d.id).collect();
        for day in days {
            // A day listed as shown is found; its removal cannot fail.
            let _ = self.remove(crate::EntityKind::Day, day, now);
        }
        self.deleted = Reg::new(Some(now.mark), now.mark);
    }
}
