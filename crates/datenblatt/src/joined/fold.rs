//! Reading joined entries as one: the projects of a device, then the days of a project.
//!
//! ```text
//! read_as_one(stored)            one sheet per oldest project
//!   fold(members)                project name, settings: the later change
//!     Maps                       field, lens and filter ids of the younger -> the older's
//!     template, lenses           united by (level, key, kind) / (name, focal, optics);
//!                                filters by name
//!     days, takes, ...           all of them, values under the united ids; media as they are
//!   fold_days                    day: later change per field; takes, splats, answers
//!                                of the younger day go to the older (answers by setup)
//! ```
//! A project or day nobody joined is returned as it is.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use uuid::Uuid;

use super::{age, roots};
use crate::mark::Reg;
use crate::merge::{join_field, join_list};
use crate::model::{Day, Deleted, Entity, Filter, Lens, Optics, SetupAnswers, Sheet, Splat, Take};
use crate::projects::same_name;
use crate::template::{Field, FieldId, Kind, Template};

/// The projects as the app shows them: each oldest project with everything that belongs to
/// it, in the order of age. Pure: `sheets` is not changed.
pub fn read_as_one(sheets: &[Sheet]) -> Vec<Sheet> {
    let roots = roots(sheets);
    let mut order: Vec<&Sheet> = sheets.iter().collect();
    order.sort_by_key(|s| age(*s));

    order
        .iter()
        .filter(|s| roots.get(&s.id) == Some(&s.id))
        .map(|root| {
            let members: Vec<&Sheet> = order
                .iter()
                .filter(|s| roots.get(&s.id) == Some(&root.id))
                .copied()
                .collect();

            fold(&members)
        })
        .collect()
}

/// The project of `members` (the oldest first) as one sheet.
pub(super) fn fold(members: &[&Sheet]) -> Sheet {
    let mut sheet = match members {
        [only] => (*only).clone(),
        _ => unite(members),
    };
    fold_days(&mut sheet);

    sheet
}

/// Which field, lens and filter of an earlier project a later one's is the same as.
pub(super) struct Maps {
    fields: BTreeMap<FieldId, FieldId>,
    lenses: BTreeMap<Uuid, Uuid>,
    filters: BTreeMap<Uuid, Uuid>,
}

impl Maps {
    /// `members` in the order of age: each field, lens or filter that has a twin in an earlier
    /// member (not the same one twice) maps to it.
    pub(super) fn of(members: &[&Sheet]) -> Self {
        let mut fields = BTreeMap::new();
        let mut kept: Vec<&Field> = Vec::new();

        for member in members {
            let mut used = BTreeSet::new();
            let mut fresh = Vec::new();
            for field in &member.template.fields {
                if kept.iter().any(|k| k.id == field.id) {
                    continue;
                }
                let twin = kept
                    .iter()
                    .find(|k| !used.contains(&k.id) && same_field(k, field));
                match twin {
                    Some(k) => {
                        used.insert(k.id.clone());
                        fields.insert(field.id.clone(), k.id.clone());
                    }
                    None => fresh.push(field),
                }
            }
            kept.extend(fresh);
        }

        Self {
            fields,
            lenses: twins(members, |m| &m.lenses, same_lens),
            filters: twins(members, |m| &m.filters, same_filter),
        }
    }

    pub(super) fn field(&self, id: &FieldId) -> FieldId {
        self.fields.get(id).unwrap_or(id).clone()
    }

    pub(super) fn lens(&self, id: Uuid) -> Uuid {
        self.lenses.get(&id).copied().unwrap_or(id)
    }

    pub(super) fn filter(&self, id: Uuid) -> Uuid {
        self.filters.get(&id).copied().unwrap_or(id)
    }
}

/// Each entity of a later member that has a twin in an earlier one (not the same one twice,
/// one in the same state, living or deleted, first) maps to it: its id -> the earlier id.
fn twins<T: Entity>(
    members: &[&Sheet],
    list: impl Fn(&Sheet) -> &[T],
    same: impl Fn(&T, &T) -> bool,
) -> BTreeMap<Uuid, Uuid> {
    let mut kept: Vec<&T> = Vec::new();
    let mut map = BTreeMap::new();

    for member in members {
        let mut used = BTreeSet::new();
        let mut fresh = Vec::new();
        // Living items take their twins first, so a deleted copy does not hold one.
        let items = list(member).iter();
        let ordered = items
            .clone()
            .filter(|i| !i.is_deleted())
            .chain(items.filter(|i| i.is_deleted()));
        for item in ordered {
            if kept.iter().any(|k| k.id() == item.id()) {
                continue;
            }
            // A twin in the same state first: a deleted one would hide a living item, a living
            // one would be deleted with a deleted item.
            let free = |k: &&&T| !used.contains(&k.id()) && same(k, item);
            let twin = kept
                .iter()
                .filter(free)
                .find(|k| k.is_deleted() == item.is_deleted())
                .or_else(|| kept.iter().find(free));
            match twin {
                Some(k) => {
                    used.insert(k.id());
                    map.insert(item.id(), k.id());
                }
                None => fresh.push(item),
            }
        }
        kept.extend(fresh);
    }

    map
}

/// Same level, export key and kind (a choice's options may differ).
fn same_field(a: &Field, b: &Field) -> bool {
    a.level == b.level && a.export_key == b.export_key && a.kind.name() == b.kind.name()
}

/// Same name, focal length and optics (and the squeeze when it is the lens's own).
fn same_lens(a: &Lens, b: &Lens) -> bool {
    let (a, b) = (&a.spec.v, &b.spec.v);
    let squeeze = a.optics != Optics::CustomSqueeze || a.squeeze == b.squeeze;

    same_name(&a.name, &b.name) && a.focal_mm == b.focal_mm && a.optics == b.optics && squeeze
}

/// Same name.
fn same_filter(a: &Filter, b: &Filter) -> bool {
    same_name(&a.spec.v.name, &b.spec.v.name)
}

/// Two united fields: the later edit as a whole, with the options of both.
fn unite_fields(a: &Field, b: &Field) -> Field {
    let mut out = join_field(a, b);
    // Deleted or not is the state of the copy changed last, of any kind: a creation or an
    // edit after a deletion beats it.
    let latest = |f: &Field| {
        let touched = f.born.max(f.at).max(f.deleted.at);

        (
            touched,
            serde_json::to_string(&f.deleted).unwrap_or_default(),
        )
    };
    out.deleted = if latest(a) >= latest(b) {
        a.deleted.clone()
    } else {
        b.deleted.clone()
    };
    if let Kind::Choice { options } = &mut out.kind {
        for other in [a, b] {
            let Kind::Choice { options: more } = &other.kind else {
                continue;
            };
            for option in more {
                if !options.iter().any(|o| o.value == option.value) {
                    options.push(option.clone());
                }
            }
        }
    }

    out
}

fn unite_template(members: &[&Sheet], maps: &Maps) -> Template {
    let mut by_id: BTreeMap<FieldId, Field> = BTreeMap::new();
    for field in members.iter().flat_map(|m| &m.template.fields) {
        let mut field = field.clone();
        field.id = maps.field(&field.id);
        field.condition = field.condition.map(|c| maps.field(&c));
        let united = match by_id.get(&field.id) {
            Some(mine) => unite_fields(mine, &field),
            None => field,
        };
        by_id.insert(united.id.clone(), united);
    }

    let mut template = Template {
        fields: by_id.into_values().collect(),
    };
    template.normalize();

    template
}

/// The deletion state of the lens copy changed last, of any kind (creation, edit, deletion).
fn latest_deleted(a: &Lens, b: &Lens) -> Deleted {
    let latest = |l: &Lens| {
        let touched = l.born.max(l.spec.at).max(l.deleted.at);

        (
            touched,
            serde_json::to_string(&l.deleted).unwrap_or_default(),
        )
    };
    if latest(a) >= latest(b) {
        return a.deleted.clone();
    }

    b.deleted.clone()
}

fn unite_lenses(members: &[&Sheet], maps: &Maps) -> Vec<Lens> {
    let mut by_id: BTreeMap<Uuid, Lens> = BTreeMap::new();
    for lens in members.iter().flat_map(|m| &m.lenses) {
        let id = maps.lens(lens.id);
        let united = match by_id.get(&id) {
            Some(mine) => Lens {
                id,
                born: mine.born.min(lens.born),
                spec: mine.spec.join(&lens.spec),
                deleted: latest_deleted(mine, lens),
            },
            None => Lens { id, ..lens.clone() },
        };
        by_id.insert(id, united);
    }

    let mut out: Vec<Lens> = by_id.into_values().collect();
    out.sort_by_key(age);

    out
}

/// The deletion state of the filter copy changed last, of any kind (creation, edit, deletion).
fn latest_filter_deleted(a: &Filter, b: &Filter) -> Deleted {
    let latest = |f: &Filter| {
        let touched = f.born.max(f.spec.at).max(f.deleted.at);

        (
            touched,
            serde_json::to_string(&f.deleted).unwrap_or_default(),
        )
    };
    if latest(a) >= latest(b) {
        return a.deleted.clone();
    }

    b.deleted.clone()
}

/// One filter per name: the later edit's name, the strengths of both (the older's first),
/// the deletion state changed last.
fn unite_filters(members: &[&Sheet], maps: &Maps) -> Vec<Filter> {
    let mut by_id: BTreeMap<Uuid, Filter> = BTreeMap::new();
    for filter in members.iter().flat_map(|m| &m.filters) {
        let id = maps.filter(filter.id);
        let united = match by_id.get(&id) {
            Some(mine) => {
                let mut spec = mine.spec.join(&filter.spec);
                spec.v.strengths = mine.spec.v.strengths.clone();
                for strength in &filter.spec.v.strengths {
                    if !spec.v.strengths.contains(strength) {
                        spec.v.strengths.push(strength.clone());
                    }
                }
                Filter {
                    id,
                    born: mine.born.min(filter.born),
                    spec,
                    deleted: latest_filter_deleted(mine, filter),
                }
            }
            None => Filter {
                id,
                ..filter.clone()
            },
        };
        by_id.insert(id, united);
    }

    let mut out: Vec<Filter> = by_id.into_values().collect();
    out.sort_by_key(age);

    out
}

/// The register of the members that was changed last.
fn later<T: Serialize + Clone>(members: &[&Sheet], each: impl Fn(&Sheet) -> &Reg<T>) -> Reg<T> {
    let first = each(members[0]).clone();

    members[1..].iter().fold(first, |acc, m| acc.join(each(m)))
}

/// Several projects as one: the oldest gives id, `born` and deletion; name and settings are
/// the later change; the rest is the union under the united ids.
fn unite(members: &[&Sheet]) -> Sheet {
    let root = members[0];
    let maps = Maps::of(members);
    let values = |v: &crate::template::Values| {
        v.remap(|f| maps.field(f), |l| maps.lens(l), |f| maps.filter(f))
    };

    let mut sheet = Sheet {
        project: later(members, |s| &s.project),
        settings: later(members, |s| &s.settings),
        template: unite_template(members, &maps),
        lenses: unite_lenses(members, &maps),
        filters: unite_filters(members, &maps),
        days: Vec::new(),
        takes: Vec::new(),
        splats: Vec::new(),
        setups: Vec::new(),
        media: Vec::new(),
        ..root.clone()
    };
    for member in members {
        let days: Vec<Day> = member
            .days
            .iter()
            .map(|d| Day {
                values: values(&d.values),
                ..d.clone()
            })
            .collect();
        let takes: Vec<Take> = member
            .takes
            .iter()
            .map(|t| Take {
                values: values(&t.values),
                ..t.clone()
            })
            .collect();
        let splats: Vec<Splat> = member
            .splats
            .iter()
            .map(|p| Splat {
                values: values(&p.values),
                ..p.clone()
            })
            .collect();
        let setups: Vec<SetupAnswers> = member
            .setups
            .iter()
            .map(|p| SetupAnswers {
                values: values(&p.values),
                ..p.clone()
            })
            .collect();
        // Entries of one id in two projects (the same setup's answers made on two devices)
        // are one entry: their registers join.
        sheet.days = join_list(&sheet.days, &days);
        sheet.takes = join_list(&sheet.takes, &takes);
        sheet.splats = join_list(&sheet.splats, &splats);
        sheet.setups = join_list(&sheet.setups, &setups);
        // Media point at takes and splats, whose ids no join changes: they need no mapping.
        sheet.media = join_list(&sheet.media, &member.media);
    }

    sheet
}

/// The days that belong to an older day become that day: its name, date, deletion and
/// values are the later change of both, its takes, splats and answers are those of both.
/// The answers of one setup (picture and setup) in both days are one record.
fn fold_days(sheet: &mut Sheet) {
    let roots = roots(&sheet.days);
    if roots.iter().all(|(id, root)| id == root) {
        return;
    }
    let root = |id: Uuid| roots.get(&id).copied().unwrap_or(id);

    let mut days = std::mem::take(&mut sheet.days);
    days.sort_by_key(age);
    let mut folded: BTreeMap<Uuid, Day> = BTreeMap::new();
    for day in days {
        let Some(base) = folded.get_mut(&root(day.id)) else {
            folded.insert(day.id, day);
            continue;
        };
        base.name = base.name.join(&day.name);
        base.date = base.date.join(&day.date);
        base.deleted = base.deleted.join(&day.deleted);
        base.values = base.values.join(&day.values);
    }
    sheet.days = folded.into_values().collect();
    sheet.days.sort_by_key(age);

    for take in &mut sheet.takes {
        take.day_id = root(take.day_id);
    }
    for splat in &mut sheet.splats {
        splat.day_id = root(splat.day_id);
    }

    let mut setups: Vec<SetupAnswers> = Vec::new();
    let mut at: BTreeMap<Uuid, usize> = BTreeMap::new();
    for setup in std::mem::take(&mut sheet.setups) {
        let day_id = root(setup.day_id);
        let id = match day_id == setup.day_id {
            true => setup.id,
            false => SetupAnswers::make_id(day_id, &setup.picture, &setup.setup),
        };
        let Some(&i) = at.get(&id) else {
            at.insert(id, setups.len());
            setups.push(SetupAnswers {
                id,
                day_id,
                ..setup
            });
            continue;
        };
        setups[i].values = setups[i].values.join(&setup.values);
        setups[i].shot = setups[i].shot.join(&setup.shot);
        setups[i].born = setups[i].born.min(setup.born);
    }
    sheet.setups = setups;
}
