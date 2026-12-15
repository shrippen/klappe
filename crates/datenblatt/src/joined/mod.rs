//! Joining (LF-05): two sheets of a project, or two days of it, that are one in fact. Joining
//! copies nothing: the sheets lie side by side, the younger day gets an edge `belongs` to the
//! older, and the app reads both as one.
//!
//! ```text
//! stored                         read as one (read_as_one)            edit (write_back)
//! S1 ─ days, takes ...           S' = S1 + S2, one template,          the change goes back to
//! S2 ─ days, takes ...           one lens list, days joined           the stored entries:
//!                                                                      new things into S1
//! ```
//! Which sheets are one project is the caller's. The edges of days only accumulate (`Belongs`),
//! so two devices that join different days both hold. Days connected by edges are one group,
//! rooted at the oldest (by `born`, then id): this is a union-find, so there is no cycle to
//! fear, whatever two devices join. Everything above the rules (the session, the pages, the
//! exports) sees only the read-as-one data.

mod back;
mod fold;

use std::collections::{BTreeMap, BTreeSet};

use klappe_unterwegs::{age, roots, same_name, Entity, Mark, Now, Part};
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Sheet};

pub use back::write_back;
pub use fold::read_as_one;

impl Part for Day {
    fn links(&self) -> Vec<Uuid> {
        self.belongs.links()
    }
}

/// The id under which the app shows each stored day of a project's sheets: that of the oldest of
/// its group. A day that is on its own maps to itself.
pub fn day_ids(sheets: &[Sheet]) -> BTreeMap<Uuid, Uuid> {
    let days: Vec<Day> = sheets.iter().flat_map(|s| s.days.clone()).collect();

    roots(&days)
}

/// How old a sheet is: the oldest of a project gives the others their field and lens ids.
pub(crate) fn sheet_age(sheet: &Sheet) -> (Mark, Uuid) {
    (sheet.born, sheet.id)
}

/// Pairs (older, younger) of entries of the same name: each later one with the oldest of
/// its name. `items` is in the order of age.
fn same_name_pairs<'a, T: Entity + 'a>(
    items: impl Iterator<Item = &'a T>,
    name: impl Fn(&T) -> &str,
) -> Vec<(Uuid, Uuid)> {
    let mut firsts: Vec<&T> = Vec::new();
    let mut pairs = Vec::new();
    for item in items {
        match firsts.iter().find(|f| same_name(name(f), name(item))) {
            Some(first) => pairs.push((first.id(), item.id())),
            None => firsts.push(item),
        }
    }

    pairs
}

/// The two ids as (older, younger).
fn by_age<T: Entity>(a: &T, b: &T) -> (Uuid, Uuid) {
    if age(a) <= age(b) {
        return (a.id(), b.id());
    }

    (b.id(), a.id())
}

impl Sheet {
    /// Pairs (older, younger) of shown days of the same name (LF-05).
    pub fn day_offers(&self) -> Vec<(Uuid, Uuid)> {
        same_name_pairs(self.live_days().into_iter(), |d| d.name.v.as_str())
    }

    /// Joins the days `a` and `b`: the younger gets the mark. Both must be shown days of
    /// this project as it is read (one that already belongs to another is not).
    pub fn join_days(&mut self, a: Uuid, b: Uuid, now: Now) -> Result<(), VfxError> {
        if a == b {
            return Err(VfxError::NotJoinable);
        }

        let (older, younger) = by_age(self.day(a)?, self.day(b)?);
        self.day_mut(younger)?.belongs.add(older, now.mark);

        Ok(())
    }

    /// Names of the lenses that are two although they share a name (their focal length or
    /// optics differ): reported after joining (LF-05).
    pub fn same_name_lenses(&self) -> Vec<String> {
        let lenses = self.live_lenses();
        let pairs = same_name_pairs(lenses.iter().copied(), |l| l.spec.v.name.as_str());
        let name = |id: Uuid| {
            lenses
                .iter()
                .find(|l| l.id == id)
                .map(|l| l.spec.v.name.clone())
        };

        let names: BTreeSet<String> = pairs.iter().filter_map(|(first, _)| name(*first)).collect();

        names.into_iter().collect()
    }
}
