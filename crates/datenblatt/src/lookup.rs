//! Finding entities by id and walking the hierarchy.

use klappe_unterwegs::{same_name, Entity, Mark};
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Filter, Lens, SetupAnswers, Sheet, Splat, Take};
use crate::template::{Field, Values};
use crate::value::Value;

/// The entry with this id that is not deleted.
fn find<'a, T: Entity>(list: &'a [T], kind: &'static str, id: Uuid) -> Result<&'a T, VfxError> {
    list.iter()
        .find(|e| e.id() == id && !e.is_deleted())
        .ok_or(VfxError::NotFound { kind, id })
}

fn find_mut<'a, T: Entity>(
    list: &'a mut [T],
    kind: &'static str,
    id: Uuid,
) -> Result<&'a mut T, VfxError> {
    list.iter_mut()
        .find(|e| e.id() == id && !e.is_deleted())
        .ok_or(VfxError::NotFound { kind, id })
}

impl Sheet {
    /// A day that is shown: see `live_days`.
    pub fn day(&self, id: Uuid) -> Result<&Day, VfxError> {
        let not_found = VfxError::NotFound { kind: "day", id };
        let day = self.days.iter().find(|d| d.id == id).ok_or(not_found)?;
        if !self.is_live(day) {
            return Err(VfxError::NotFound { kind: "day", id });
        }

        Ok(day)
    }

    pub fn take(&self, id: Uuid) -> Result<&Take, VfxError> {
        find(&self.takes, "take", id)
    }

    pub fn splat(&self, id: Uuid) -> Result<&Splat, VfxError> {
        find(&self.splats, "splat", id)
    }

    pub fn setup(&self, id: Uuid) -> Result<&SetupAnswers, VfxError> {
        find(&self.setups, "setup", id)
    }

    pub fn lens(&self, id: Uuid) -> Result<&Lens, VfxError> {
        find(&self.lenses, "lens", id)
    }

    /// A filter that is not deleted: what a page may choose.
    pub fn filter(&self, id: Uuid) -> Result<&Filter, VfxError> {
        find(&self.filters, "filter", id)
    }

    /// A filter by id, deleted ones too: a value keeps naming its filter (LF-63).
    pub fn filter_any(&self, id: Uuid) -> Option<&Filter> {
        self.filters.iter().find(|f| f.id == id)
    }

    pub(crate) fn day_mut(&mut self, id: Uuid) -> Result<&mut Day, VfxError> {
        self.day(id)?;

        let not_found = VfxError::NotFound { kind: "day", id };
        self.days.iter_mut().find(|d| d.id == id).ok_or(not_found)
    }

    pub(crate) fn take_mut(&mut self, id: Uuid) -> Result<&mut Take, VfxError> {
        find_mut(&mut self.takes, "take", id)
    }

    pub(crate) fn splat_mut(&mut self, id: Uuid) -> Result<&mut Splat, VfxError> {
        find_mut(&mut self.splats, "splat", id)
    }

    pub(crate) fn setup_mut(&mut self, id: Uuid) -> Result<&mut SetupAnswers, VfxError> {
        find_mut(&mut self.setups, "setup", id)
    }

    pub(crate) fn lens_mut(&mut self, id: Uuid) -> Result<&mut Lens, VfxError> {
        find_mut(&mut self.lenses, "lens", id)
    }

    pub(crate) fn filter_mut(&mut self, id: Uuid) -> Result<&mut Filter, VfxError> {
        find_mut(&mut self.filters, "filter", id)
    }

    /// A deleted day is shown while an entry of it is not deleted, which the device that
    /// deleted it did not know (LF-61). Takes and splats are the entries.
    fn is_live(&self, day: &Day) -> bool {
        !day.is_deleted()
            || self
                .takes
                .iter()
                .any(|t| t.day_id == day.id && !t.is_deleted())
            || self
                .splats
                .iter()
                .any(|s| s.day_id == day.id && !s.is_deleted())
    }

    /// The shown day of this name.
    pub fn find_day(&self, name: &str) -> Option<&Day> {
        self.live_days()
            .into_iter()
            .find(|d| same_name(&d.name.v, name))
    }

    /// The lenses that are not deleted, in the order they were made.
    pub fn live_lenses(&self) -> Vec<&Lens> {
        let mut lenses: Vec<&Lens> = self.lenses.iter().filter(|l| !l.is_deleted()).collect();
        lenses.sort_by_key(|l| (l.born, l.id));

        lenses
    }

    /// The filters that are not deleted, in the order they were made.
    pub fn live_filters(&self) -> Vec<&Filter> {
        let mut filters: Vec<&Filter> = self.filters.iter().filter(|f| !f.is_deleted()).collect();
        filters.sort_by_key(|f| (f.born, f.id));

        filters
    }

    /// The days that are shown, in the order they were made.
    pub fn live_days(&self) -> Vec<&Day> {
        let mut days: Vec<&Day> = self.days.iter().filter(|d| self.is_live(d)).collect();
        days.sort_by_key(|d| (d.born, d.id));

        days
    }

    /// Takes of a day, in the order they were made (by `born`, then id).
    pub fn takes_of(&self, day_id: Uuid) -> impl Iterator<Item = &Take> {
        let mut takes: Vec<&Take> = self
            .takes
            .iter()
            .filter(|t| t.day_id == day_id && !t.is_deleted())
            .collect();
        takes.sort_by_key(|t| (t.born, t.id));

        takes.into_iter()
    }

    /// The splat a take belongs to (LF-17); a deleted one reads as none (LF-63).
    pub fn take_splat(&self, take: &Take) -> Option<&Splat> {
        let id = take.splat.v?;
        self.splats.iter().find(|s| s.id == id && !s.is_deleted())
    }

    /// Splats of a day, in the order they were made.
    pub fn splats_of(&self, day_id: Uuid) -> impl Iterator<Item = &Splat> {
        let mut splats: Vec<&Splat> = self
            .splats
            .iter()
            .filter(|s| s.day_id == day_id && !s.is_deleted())
            .collect();
        splats.sort_by_key(|s| (s.born, s.id));

        splats.into_iter()
    }

    /// The new-setup answers of the take's day, picture and setup.
    pub fn answers_of(&self, take: &Take) -> Option<&SetupAnswers> {
        let slate = &take.slate.v;
        let id = SetupAnswers::make_id(take.day_id, &slate.picture, &slate.setup);

        self.setups.iter().find(|s| s.id == id)
    }

    /// The value of `field` as it reads: empty when it is of another type than the field's
    /// or names a lens that is deleted.
    pub fn read<'a>(&self, field: &Field, values: &'a Values) -> Option<&'a Value> {
        field.read(values).filter(|v| match v {
            Value::Lens(id) => self.lens(*id).is_ok(),
            _ => true,
        })
    }

    /// The highest mark in the sheet: an edit's mark must be above it (`Mark::after`).
    pub fn high(&self) -> Mark {
        let own = [self.born, self.settings.at];
        let template = self
            .template
            .fields
            .iter()
            .flat_map(|f| [f.born, f.at, f.deleted.at]);
        let lists = self
            .lenses
            .iter()
            .flat_map(|l| [l.born, l.spec.at, l.deleted.at])
            .chain(
                self.filters
                    .iter()
                    .flat_map(|f| [f.born, f.spec.at, f.deleted.at]),
            )
            .chain(self.days.iter().flat_map(|d| {
                [d.born, d.name.at, d.date.at, d.deleted.at]
                    .into_iter()
                    .chain(d.belongs.marks())
                    .chain(d.values.marks())
            }))
            .chain(self.takes.iter().flat_map(|t| {
                [t.born, t.slate.at, t.time.at, t.deleted.at, t.splat.at]
                    .into_iter()
                    .chain(t.values.marks())
            }))
            .chain(self.splats.iter().flat_map(|s| {
                [s.born, s.room.at, s.light.at, s.time.at, s.deleted.at]
                    .into_iter()
                    .chain(s.values.marks())
            }))
            .chain(self.media.iter().flat_map(|m| [m.born, m.deleted.at]))
            .chain(
                self.setups
                    .iter()
                    .flat_map(|s| [s.born, s.shot.at].into_iter().chain(s.values.marks())),
            );

        own.into_iter()
            .chain(template)
            .chain(lists)
            .max()
            .unwrap_or(Mark::ZERO)
    }
}
