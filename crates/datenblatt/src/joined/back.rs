//! Writing an edit of the read-as-one data back to the stored entries.
//!
//! ```text
//! before = read_as_one(stored)[project]      after = the edit applied to a copy of it
//! write_back: each entry that differs between them goes to the stored entry of its id,
//!             a new entry to the oldest project; the stored entry keeps its parent
//! ```
//! An entry joined into an older one is written where it lives; what is new, and the name,
//! settings and deletion of a project, go to the older entry (LF-05).

use std::collections::BTreeMap;

use super::fold::Maps;
use super::{age, roots};
use klappe_unterwegs::Entity;

use crate::model::{Day, Filter, Lens, Media, SetupAnswers, Sheet, Splat, Take};
use crate::template::Field;

/// The stored projects of one joined project, the oldest first, and what maps their fields.
struct Group<'a> {
    sheets: &'a mut [Sheet],
    members: Vec<usize>,
    maps: Maps,
}

/// The entries of `after` that are new or differ from `before`.
fn changed<'a, T: PartialEq, K: Ord>(
    before: &[T],
    after: &'a [T],
    key: impl Fn(&T) -> K,
) -> Vec<&'a T> {
    let old: BTreeMap<K, &T> = before.iter().map(|e| (key(e), e)).collect();

    after
        .iter()
        .filter(|e| old.get(&key(e)) != Some(e))
        .collect()
}

impl Group<'_> {
    /// Updates the stored entry of `item`'s id with `update`, or adds `item` to the oldest
    /// project when there is none.
    fn put<T: Entity + Clone>(
        &mut self,
        item: &T,
        list: fn(&mut Sheet) -> &mut Vec<T>,
        update: fn(&mut T, &T),
    ) {
        for &i in &self.members {
            let found = list(&mut self.sheets[i])
                .iter_mut()
                .find(|e| e.id() == item.id());
            if let Some(stored) = found {
                update(stored, item);

                return;
            }
        }

        list(&mut self.sheets[self.members[0]]).push(item.clone());
    }

    /// A field is written to every stored copy of it (the older's and the younger's, which
    /// the read-as-one data united), so an edit does not come back from the other copy.
    fn put_field(&mut self, field: &Field) {
        let mut found = false;
        for &i in &self.members {
            for stored in &mut self.sheets[i].template.fields {
                if self.maps.field(&stored.id) != field.id {
                    continue;
                }
                *stored = Field {
                    id: stored.id.clone(),
                    born: stored.born,
                    ..field.clone()
                };
                found = true;
            }
        }
        if found {
            return;
        }

        let template = &mut self.sheets[self.members[0]].template;
        template.fields.push(field.clone());
        template.normalize();
    }

    /// A lens is written to every stored copy of it, as a field is, so an edit does not
    /// split the united lens again.
    fn put_lens(&mut self, lens: &Lens) {
        let mut found = false;
        for &i in &self.members {
            for stored in &mut self.sheets[i].lenses {
                if self.maps.lens(stored.id) != lens.id {
                    continue;
                }
                stored.spec = lens.spec.clone();
                stored.deleted = lens.deleted.clone();
                found = true;
            }
        }
        if !found {
            self.sheets[self.members[0]].lenses.push(lens.clone());
        }
    }

    /// A filter is written to every stored copy of it, as a lens is.
    fn put_filter(&mut self, filter: &Filter) {
        let mut found = false;
        for &i in &self.members {
            for stored in &mut self.sheets[i].filters {
                if self.maps.filter(stored.id) != filter.id {
                    continue;
                }
                update_filter(stored, filter);
                found = true;
            }
        }
        if !found {
            self.sheets[self.members[0]].filters.push(filter.clone());
        }
    }
}

/// Writes the edit `before` -> `after` of the project `after.id` back into `stored`.
pub fn write_back(stored: &mut [Sheet], before: &Sheet, after: &Sheet) {
    let roots = roots(stored);
    let mut members: Vec<usize> = (0..stored.len())
        .filter(|&i| roots.get(&stored[i].id) == Some(&after.id))
        .collect();
    members.sort_by_key(|&i| age(&stored[i]));
    if members.is_empty() {
        return;
    }

    let maps = {
        let sheets: Vec<&Sheet> = members.iter().map(|&i| &stored[i]).collect();
        Maps::of(&sheets)
    };
    let mut group = Group {
        sheets: stored,
        members,
        maps,
    };
    group.project(before, after);
    group.lists(before, after);
}

impl Group<'_> {
    /// What the project holds itself: name, settings, deletion, template.
    fn project(&mut self, before: &Sheet, after: &Sheet) {
        let root = &mut self.sheets[self.members[0]];
        if after.project != before.project {
            root.project = after.project.clone();
        }
        if after.settings != before.settings {
            root.settings = after.settings.clone();
        }
        if after.deleted != before.deleted {
            root.deleted = after.deleted.clone();
        }

        for field in changed(&before.template.fields, &after.template.fields, |f| {
            f.id.clone()
        }) {
            self.put_field(field);
        }
    }

    fn lists(&mut self, before: &Sheet, after: &Sheet) {
        for lens in changed(&before.lenses, &after.lenses, Entity::id) {
            self.put_lens(lens);
        }
        for filter in changed(&before.filters, &after.filters, Entity::id) {
            self.put_filter(filter);
        }
        for day in changed(&before.days, &after.days, Entity::id) {
            self.put(day, |s| &mut s.days, update_day);
        }
        for take in changed(&before.takes, &after.takes, Entity::id) {
            self.put(take, |s| &mut s.takes, update_take);
        }
        for splat in changed(&before.splats, &after.splats, Entity::id) {
            self.put(splat, |s| &mut s.splats, update_splat);
        }
        for setup in changed(&before.setups, &after.setups, Entity::id) {
            self.put(setup, |s| &mut s.setups, update_setup);
        }
        for media in changed(&before.media, &after.media, Entity::id) {
            self.put(media, |s| &mut s.media, update_media);
        }
    }
}

fn update_filter(stored: &mut Filter, item: &Filter) {
    stored.spec = item.spec.clone();
    stored.deleted = item.deleted.clone();
}

fn update_day(stored: &mut Day, item: &Day) {
    stored.name = item.name.clone();
    stored.date = item.date.clone();
    stored.deleted = item.deleted.clone();
    stored.belongs = stored.belongs.join(&item.belongs);
    stored.values = stored.values.join(&item.values);
}

fn update_take(stored: &mut Take, item: &Take) {
    stored.slate = item.slate.clone();
    stored.time = item.time.clone();
    stored.deleted = item.deleted.clone();
    stored.values = stored.values.join(&item.values);
    stored.splat = stored.splat.join(&item.splat);
}

fn update_splat(stored: &mut Splat, item: &Splat) {
    stored.room = item.room.clone();
    stored.light = item.light.clone();
    stored.time = item.time.clone();
    stored.deleted = item.deleted.clone();
    stored.values = stored.values.join(&item.values);
}

fn update_media(stored: &mut Media, item: &Media) {
    stored.deleted = item.deleted.clone();
}

fn update_setup(stored: &mut SetupAnswers, item: &SetupAnswers) {
    stored.values = stored.values.join(&item.values);
    stored.shot = stored.shot.join(&item.shot);
}
