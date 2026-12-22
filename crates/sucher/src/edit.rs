//! Changes, each with the mark of the edit, and what is shown of the stills.

use klappe_unterwegs::{Deleted, Now, Reg, Stamp};
use uuid::Uuid;

use crate::error::SucherError;
use crate::model::{Format, Frame, Position, Sheet, Still};

/// What a new still is made of.
#[derive(Debug, Clone)]
pub struct NewStill {
    pub taken: Stamp,
    pub focal_mm: f64,
    pub format: Format,
    pub frame: Option<Frame>,
    pub lut: Option<String>,
    pub position: Option<Position>,
    pub place: Option<String>,
    pub name: String,
    pub note: String,
}

impl Sheet {
    /// The project's format: the one set, else Super 35.
    pub fn project_format(&self) -> Format {
        self.format
            .as_ref()
            .map_or_else(Format::standard, |f| f.v.clone())
    }

    /// Nothing changes when the size is not above 0.
    pub fn set_format(&mut self, format: Format, now: Now) -> Result<(), SucherError> {
        if !format.is_valid() {
            return Err(SucherError::OutOfBounds);
        }
        self.format = Some(Reg::new(format, now.mark));

        Ok(())
    }

    /// Nothing is added when a value is out of bounds.
    pub fn add_still(&mut self, new: NewStill, now: Now) -> Result<Uuid, SucherError> {
        let still = Still {
            id: Uuid::new_v4(),
            born: now.mark,
            deleted: Reg::zero(None),
            taken: new.taken,
            focal_mm: new.focal_mm,
            format: new.format,
            frame: new.frame,
            lut: new.lut,
            position: new.position,
            place: Reg::new(new.place, now.mark),
            name: Reg::new(new.name, now.mark),
            note: Reg::new(new.note, now.mark),
        };
        if !still.is_valid() {
            return Err(SucherError::OutOfBounds);
        }
        let id = still.id;
        self.stills.push(still);

        Ok(id)
    }

    /// Assigns the still to a location, or `None` to leave it without one.
    pub fn set_place(
        &mut self,
        id: Uuid,
        place: Option<String>,
        now: Now,
    ) -> Result<(), SucherError> {
        self.still_mut(id)?.place = Reg::new(place, now.mark);

        Ok(())
    }

    pub fn set_name(&mut self, id: Uuid, name: &str, now: Now) -> Result<(), SucherError> {
        self.still_mut(id)?.name = Reg::new(name.to_string(), now.mark);

        Ok(())
    }

    pub fn set_note(&mut self, id: Uuid, note: &str, now: Now) -> Result<(), SucherError> {
        self.still_mut(id)?.note = Reg::new(note.to_string(), now.mark);

        Ok(())
    }

    /// Hides the still; nothing is removed.
    pub fn delete_still(&mut self, id: Uuid, now: Now) -> Result<(), SucherError> {
        self.still_mut(id)?.deleted = Deleted::deleted_at(now.mark);

        Ok(())
    }

    pub fn restore_still(&mut self, id: Uuid, now: Now) -> Result<(), SucherError> {
        self.still_mut(id)?.deleted = Deleted::restored_at(now.mark);

        Ok(())
    }

    /// The living stills of a location, or with `None` those without one, newest first.
    /// `places` are the ids of the locations that exist: a still of a deleted location
    /// counts as one without.
    pub fn stills_at(&self, place: Option<&str>, places: &[String]) -> Vec<&Still> {
        let mut found: Vec<&Still> = self
            .stills
            .iter()
            .filter(|s| s.deleted.v.is_none() && s.place_in(places) == place)
            .collect();
        found.sort_by(|a, b| b.taken.cmp(&a.taken).then(b.id.cmp(&a.id)));

        found
    }

    fn still_mut(&mut self, id: Uuid) -> Result<&mut Still, SucherError> {
        self.stills
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(SucherError::NotFound(id))
    }
}
