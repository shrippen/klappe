//! Joining (LF-05): two projects, or two days of a project, that are one in fact. Joining
//! copies nothing: the younger entry gets an edge `belongs` to the older, and from then on
//! the app reads both as one.
//!
//! ```text
//! stored                         read as one (read_as_one)            edit (write_back)
//! P1 ─ days, takes ...           P1' = P1 + P2, one template,         the change goes back to
//! P2 ─ belongs → P1              one lens list, days joined           the stored entries:
//!      days, takes ...                                                 new things into P1
//! ```
//! The edges only accumulate (`Belongs`), so two devices that join different entries both
//! hold. Entries connected by edges are one group, rooted at the oldest (by `born`, then id):
//! this is a union-find, so there is no cycle to fear, whatever two devices join. Everything
//! above the rules (the session, the pages, the exports) sees only the read-as-one data.

mod back;
mod fold;

use std::collections::{BTreeMap, BTreeSet};

use klappe_unterwegs::{age, roots, same_name, Entity, Now, Part};
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Sheet};

pub use back::write_back;
pub use fold::read_as_one;

impl Part for Sheet {
    fn links(&self) -> Vec<Uuid> {
        self.belongs.links()
    }
}

impl Part for Day {
    fn links(&self) -> Vec<Uuid> {
        self.belongs.links()
    }
}

/// The id under which the app shows each stored project and day: that of the oldest entry of
/// its group. A project or day that is on its own maps to itself. Lets a caller that remembers
/// an id (the project in use) follow it when a merge joins an older entry into the group.
pub fn view_ids(sheets: &[Sheet]) -> BTreeMap<Uuid, Uuid> {
    let projects = roots(sheets);
    let mut out = projects.clone();
    let heads: BTreeSet<Uuid> = projects.values().copied().collect();
    for head in heads {
        let days: Vec<Day> = sheets
            .iter()
            .filter(|s| projects.get(&s.id) == Some(&head))
            .flat_map(|s| s.days.clone())
            .collect();
        out.extend(roots(&days));
    }

    out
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

/// The shown projects of the read-as-one list that share a name: pairs (older, younger).
pub fn project_offers(view: &[Sheet]) -> Vec<(Uuid, Uuid)> {
    let mut shown: Vec<&Sheet> = view.iter().filter(|s| s.shown()).collect();
    shown.sort_by_key(|s| age(*s));

    same_name_pairs(shown.into_iter(), |s| s.project.v.as_str())
}

/// Joins the projects `a` and `b` (or the projects they already belong to): the younger gets
/// the mark. Nothing else is changed.
pub fn join_projects(sheets: &mut [Sheet], a: Uuid, b: Uuid, now: Now) -> Result<(), VfxError> {
    let roots = roots(sheets);
    let root = |id: Uuid| {
        let found = roots.get(&id).copied();
        found.ok_or(VfxError::NotFound {
            kind: "project",
            id,
        })
    };
    let (ra, rb) = (root(a)?, root(b)?);
    if ra == rb {
        return Err(VfxError::NotJoinable);
    }

    let find = |id: Uuid| {
        let found = sheets.iter().find(|s| s.id == id);
        found.ok_or(VfxError::NotFound {
            kind: "project",
            id,
        })
    };
    let (older, younger) = by_age(find(ra)?, find(rb)?);
    for sheet in sheets.iter_mut().filter(|s| s.id == younger) {
        sheet.belongs.add(older, now.mark);
    }

    Ok(())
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
