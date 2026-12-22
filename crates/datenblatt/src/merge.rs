//! Joining two devices' sheets (LF-61): a state-based join, so the result is the same on
//! both devices, whatever the order and however often it runs.
//!
//! ```text
//! merge(a, b)  =  per id: union          per value: the later mark wins (Reg::join)
//!                 deleted: a value too      nothing is removed
//! ```
//! Neither side is changed and nothing is renumbered or rewritten: the join is commutative
//! (`merge(a, b) == merge(b, a)`), idempotent and associative, which is why an old file
//! can be merged again without harm.

use std::collections::BTreeMap;

use klappe_unterwegs::{base_first, union_into, Entity};
use uuid::Uuid;

use crate::model::{Day, Filter, Lens, Media, SetupAnswers, Sheet, Splat, Take, SCHEMA};
use crate::template::{Field, FieldId, Template};

/// An entity that two copies of can be joined.
pub(crate) trait Join: Entity + Clone + serde::Serialize {
    /// The join of the changeable parts of two copies of one id; the unchangeable parts
    /// (parent, number, `born`) are `self`'s.
    fn join_with(&self, other: &Self) -> Self;
}

/// The text two copies born at once are ordered by.
fn json<T: Join>(entry: &T) -> String {
    serde_json::to_string(entry).unwrap_or_default()
}

impl Join for Day {
    fn join_with(&self, other: &Self) -> Self {
        Day {
            name: self.name.join(&other.name),
            date: self.date.join(&other.date),
            deleted: self.deleted.join(&other.deleted),
            belongs: self.belongs.join(&other.belongs),
            values: self.values.join(&other.values),
            ..self.clone()
        }
    }
}

impl Join for Take {
    fn join_with(&self, other: &Self) -> Self {
        Take {
            slate: self.slate.join(&other.slate),
            time: self.time.join(&other.time),
            deleted: self.deleted.join(&other.deleted),
            values: self.values.join(&other.values),
            splat: self.splat.join(&other.splat),
            ..self.clone()
        }
    }
}

impl Join for SetupAnswers {
    fn join_with(&self, other: &Self) -> Self {
        SetupAnswers {
            values: self.values.join(&other.values),
            shot: self.shot.join(&other.shot),
            ..self.clone()
        }
    }
}

impl Join for Splat {
    fn join_with(&self, other: &Self) -> Self {
        Splat {
            room: self.room.join(&other.room),
            light: self.light.join(&other.light),
            time: self.time.join(&other.time),
            deleted: self.deleted.join(&other.deleted),
            values: self.values.join(&other.values),
            ..self.clone()
        }
    }
}

impl Join for Lens {
    fn join_with(&self, other: &Self) -> Self {
        Lens {
            spec: self.spec.join(&other.spec),
            deleted: self.deleted.join(&other.deleted),
            ..self.clone()
        }
    }
}

impl Join for Media {
    fn join_with(&self, other: &Self) -> Self {
        Media {
            deleted: self.deleted.join(&other.deleted),
            ..self.clone()
        }
    }
}

impl Join for Filter {
    fn join_with(&self, other: &Self) -> Self {
        Filter {
            spec: self.spec.join(&other.spec),
            deleted: self.deleted.join(&other.deleted),
            ..self.clone()
        }
    }
}

/// The union of two lists by id, in the order of `born`, then id.
pub(crate) fn join_list<T: Join>(a: &[T], b: &[T]) -> Vec<T> {
    let mut by_id: BTreeMap<Uuid, T> = a.iter().map(|e| (e.id(), e.clone())).collect();
    union_into(&mut by_id, b, T::id, |mine, other| {
        let (base, more) = base_first(mine, other, json);
        base.join_with(more)
    });

    let mut out: Vec<T> = by_id.into_values().collect();
    out.sort_by_key(|e| (e.born(), e.id()));

    out
}

/// The union of two templates by field id; of a field both have, the later edit as a whole,
/// born at the earlier of the two.
fn join_template(a: &Template, b: &Template) -> Template {
    let mut by_id: BTreeMap<FieldId, Field> =
        a.fields.iter().map(|f| (f.id.clone(), f.clone())).collect();
    union_into(&mut by_id, &b.fields, |f| f.id.clone(), join_field);

    let mut template = Template {
        fields: by_id.into_values().collect(),
    };
    template.normalize();

    template
}

/// The union of two copies of one field: the later edit as a whole, born at the earlier.
pub(crate) fn join_field(a: &Field, b: &Field) -> Field {
    let key = |f: &Field| (f.at, serde_json::to_string(f).unwrap_or_default());
    let mut later = if key(a) >= key(b) {
        a.clone()
    } else {
        b.clone()
    };
    later.born = a.born.min(b.born);
    later.deleted = a.deleted.join(&b.deleted);

    later
}

/// The join of two copies of one sheet. Pure: neither is changed. Nothing is removed: a
/// deleted entry is marked deleted, and its id stays taken. Copies of different sheets
/// (not meant) still join the same way on both sides: the earlier born gives id and `born`.
pub fn merge(a: &Sheet, b: &Sheet) -> Sheet {
    Sheet {
        schema: SCHEMA,
        id: a.id.min(b.id),
        born: a.born.min(b.born),
        settings: a.settings.join(&b.settings),
        template: join_template(&a.template, &b.template),
        lenses: join_list(&a.lenses, &b.lenses),
        filters: join_list(&a.filters, &b.filters),
        days: join_list(&a.days, &b.days),
        takes: join_list(&a.takes, &b.takes),
        splats: join_list(&a.splats, &b.splats),
        setups: join_list(&a.setups, &b.setups),
        media: join_list(&a.media, &b.media),
    }
}

/// The join of two devices' lists of sheets: a sheet in both is joined by `merge`, any
/// other is kept. Same laws as `merge`; the result is in the order of `born`, then id.
pub fn merge_sheets(a: &[Sheet], b: &[Sheet]) -> Vec<Sheet> {
    let mut by_id: BTreeMap<Uuid, Sheet> = a.iter().map(|s| (s.id, s.clone())).collect();
    union_into(&mut by_id, b, |s| s.id, merge);

    let mut out: Vec<Sheet> = by_id.into_values().collect();
    out.sort_by_key(|s| (s.born, s.id));

    out
}
