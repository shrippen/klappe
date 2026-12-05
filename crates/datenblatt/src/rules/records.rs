//! Edits of days, takes, splats and the lens list.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Now, Reg};
use crate::model::{
    Belongs, Day, Entity, Filter, FilterSpec, Lens, LensSpec, Optics, Sheet, Splat,
};
use crate::projects::{clean_name, Added};
use crate::stamp::Stamp;
use crate::template::Values;

/// Which list of the sheet an id belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Day,
    Take,
    /// The answers of a new setup.
    Setup,
    Splat,
    Lens,
    Filter,
}

/// Changes to a splat; `None` leaves a part as it is.
#[derive(Debug, Clone, Default)]
pub struct SplatEdit {
    pub room: Option<String>,
    pub light: Option<String>,
    pub time: Option<Option<Stamp>>,
}

/// Changes to a lens; `None` leaves a part as it is.
#[derive(Debug, Clone, Default)]
pub struct LensEdit {
    pub name: Option<String>,
    pub focal_mm: Option<Option<f64>>,
    pub optics: Option<Optics>,
    pub squeeze: Option<Option<f64>>,
}

/// Changes to a filter; `None` leaves a part as it is.
#[derive(Debug, Clone, Default)]
pub struct FilterEdit {
    pub name: Option<String>,
    pub strengths: Option<Vec<String>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterPart {
    Name,
    Strength,
}

/// A name or strength as stored: trimmed, not empty, and free of what the exports use as
/// separators (6.1). The name `-` is the CSV's "no filters".
fn filter_text(text: &str, part: FilterPart) -> Result<String, VfxError> {
    let text = text.trim();
    let bad =
        text.is_empty() || text.contains(['=', '|']) || (part == FilterPart::Name && text == "-");
    if bad {
        return Err(VfxError::BadFilter(text.to_string()));
    }

    Ok(text.to_string())
}

impl Sheet {
    /// The name to offer for a new day: the newest day's name counted on, keeping its
    /// digits' width (`DT05` gives `DT06`, `Tag 9` gives `Tag 10`); `first` while there is
    /// no day; empty when the newest name ends in no number. `first` comes from the app's
    /// catalogue: this crate holds no text.
    pub fn propose_day(&self, first: &str) -> String {
        let Some(newest) = self.live_days().last().map(|d| d.name.v.clone()) else {
            return first.to_string();
        };
        let head = newest.trim_end_matches(|c: char| c.is_ascii_digit());
        let digits = &newest[head.len()..];
        let Some(next) = digits.parse::<u64>().ok().and_then(|n| n.checked_add(1)) else {
            return String::new();
        };

        format!("{head}{next:0width$}", width = digits.len())
    }

    /// A new shooting day dated by `now`'s local date, or the day that already has the name
    /// (LF-04). Its id is random: a day of the same name made on another device is another
    /// day (LF-05).
    pub fn add_day(&mut self, name: &str, now: Now) -> Result<Added, VfxError> {
        let name = clean_name(name)?;
        if let Some(day) = self.find_day(&name) {
            return Ok(Added::Existing(day.id));
        }

        let day = Day {
            id: Uuid::new_v4(),
            born: now.mark,
            name: Reg::new(name, now.mark),
            date: Reg::new(now.stamp.local().date(), now.mark),
            values: Values::new(),
            deleted: Reg::zero(None),
            belongs: Belongs::default(),
        };
        let id = day.id;
        self.days.push(day);

        Ok(Added::New(id))
    }

    /// Changes what differs from the stored name and date; an empty name is refused.
    pub fn edit_day(&mut self, id: Uuid, name: &str, date: Date, now: Now) -> Result<(), VfxError> {
        let name = clean_name(name)?;
        let day = self.day_mut(id)?;
        if day.name.v != name {
            day.name = Reg::new(name, now.mark);
        }
        if day.date.v != date {
            day.date = Reg::new(date, now.mark);
        }

        Ok(())
    }

    pub fn set_take_time(&mut self, id: Uuid, time: Stamp, now: Now) -> Result<(), VfxError> {
        let take = self.take_mut(id)?;
        take.time = Reg::new(time, now.mark);

        Ok(())
    }

    /// A new splat, numbered after the highest of the day, deleted ones included: one may
    /// come back (S1, S2, ...). Two devices may give the same number; that is warned about,
    /// never changed (LF-30). Its time is `now`.
    pub fn add_splat(&mut self, day_id: Uuid, now: Now) -> Result<Uuid, VfxError> {
        self.day(day_id)?;
        let taken = self.splats.iter().filter(|s| s.day_id == day_id);
        let number = taken.map(|s| s.number).max().unwrap_or(0) + 1;
        let splat = Splat {
            id: Uuid::new_v4(),
            born: now.mark,
            day_id,
            number,
            room: Reg::new(String::new(), now.mark),
            light: Reg::new(String::new(), now.mark),
            time: Reg::new(Some(now.stamp), now.mark),
            values: Values::new(),
            deleted: Reg::zero(None),
        };
        let id = splat.id;
        self.splats.push(splat);

        Ok(id)
    }

    pub fn edit_splat(&mut self, id: Uuid, edit: SplatEdit, now: Now) -> Result<(), VfxError> {
        let splat = self.splat_mut(id)?;
        if let Some(room) = edit.room {
            splat.room = Reg::new(room, now.mark);
        }
        if let Some(light) = edit.light {
            splat.light = Reg::new(light, now.mark);
        }
        if let Some(time) = edit.time {
            splat.time = Reg::new(time, now.mark);
        }

        Ok(())
    }

    pub fn add_lens(&mut self, name: &str, now: Now) -> Uuid {
        let spec = LensSpec {
            name: name.to_string(),
            focal_mm: None,
            optics: Optics::Spherical,
            squeeze: None,
        };
        let lens = Lens {
            id: Uuid::new_v4(),
            born: now.mark,
            spec: Reg::new(spec, now.mark),
            deleted: Reg::zero(None),
        };
        let id = lens.id;
        self.lenses.push(lens);

        id
    }

    pub fn edit_lens(&mut self, id: Uuid, edit: LensEdit, now: Now) -> Result<(), VfxError> {
        let lens = self.lens_mut(id)?;
        let mut spec = lens.spec.v.clone();
        if let Some(name) = edit.name {
            spec.name = name;
        }
        if let Some(focal) = edit.focal_mm {
            spec.focal_mm = focal;
        }
        if let Some(optics) = edit.optics {
            spec.optics = optics;
        }
        if let Some(squeeze) = edit.squeeze {
            spec.squeeze = squeeze;
        }
        lens.spec = Reg::new(spec, now.mark);

        Ok(())
    }

    /// A filter without strengths; they are set with `edit_filter`.
    pub fn add_filter(&mut self, name: &str, now: Now) -> Result<Uuid, VfxError> {
        let spec = FilterSpec {
            name: filter_text(name, FilterPart::Name)?,
            strengths: Vec::new(),
        };
        let filter = Filter {
            id: Uuid::new_v4(),
            born: now.mark,
            spec: Reg::new(spec, now.mark),
            deleted: Reg::zero(None),
        };
        let id = filter.id;
        self.filters.push(filter);

        Ok(id)
    }

    /// Nothing changes when a part is refused.
    pub fn edit_filter(&mut self, id: Uuid, edit: FilterEdit, now: Now) -> Result<(), VfxError> {
        let mut spec = self.filter(id)?.spec.v.clone();
        if let Some(name) = edit.name {
            spec.name = filter_text(&name, FilterPart::Name)?;
        }
        if let Some(strengths) = edit.strengths {
            let mut clean = Vec::new();
            for strength in &strengths {
                let strength = filter_text(strength, FilterPart::Strength)?;
                if !clean.contains(&strength) {
                    clean.push(strength);
                }
            }
            spec.strengths = clean;
        }
        self.filter_mut(id)?.spec = Reg::new(spec, now.mark);

        Ok(())
    }

    /// Deletes the entity: it is marked deleted, hidden, nothing is removed (LF-63). A day
    /// takes its takes and splats along with the same mark and stays shown while an entry of
    /// it that nobody here deleted is on it (`live_days`). A lens keeps the values that name
    /// it, they read as empty; a filter keeps them and they read as before. The answers of a setup cannot be deleted, only emptied.
    pub fn remove(&mut self, kind: EntityKind, id: Uuid, now: Now) -> Result<(), VfxError> {
        let gone = Reg::new(Some(now.mark), now.mark);
        match kind {
            EntityKind::Day => {
                // The day first: marking its takes can hide it, then it is not found.
                self.day_mut(id)?.deleted = gone.clone();
                self.takes
                    .iter_mut()
                    .filter(|t| t.day_id == id && !t.is_deleted())
                    .for_each(|t| t.deleted = gone.clone());
                self.splats
                    .iter_mut()
                    .filter(|s| s.day_id == id && !s.is_deleted())
                    .for_each(|s| s.deleted = gone.clone());
            }
            EntityKind::Take => self.take_mut(id)?.deleted = gone,
            EntityKind::Splat => self.splat_mut(id)?.deleted = gone,
            EntityKind::Lens => self.lens_mut(id)?.deleted = gone,
            EntityKind::Filter => self.filter_mut(id)?.deleted = gone,
            EntityKind::Setup => self
                .setup_mut(id)?
                .values
                .clear_where(now.mark, |_, _| true),
        }

        Ok(())
    }
}
