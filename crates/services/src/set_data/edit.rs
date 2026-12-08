//! Klappe's edits of the template, lenses and filters, written to Klappe's own file.

use std::collections::BTreeMap;

use jiff::tz::TimeZone;
use jiff::Timestamp;
use klappe_datenblatt::{
    device_yaml, merge_projects, read_as_one, write_back, DeviceId, Entity, EntityKind, FieldEdit,
    FieldId, FilterEdit, Kind, LensEdit, Level, Mark, Now, Sheet, Stamp, Step, TrashKind, VfxError,
};
use uuid::Uuid;

use super::problem::SetProblem;
use super::read::{device_of, unify};
use super::{SetData, MODULE};
use crate::error::ServiceError;

/// One change of what Klappe sets for the phones. Ids are the ones `SetConfig` lists.
#[derive(Debug, Clone)]
pub enum SetEdit {
    AddField {
        level: Level,
        label: String,
        kind: Kind,
    },
    EditField {
        id: FieldId,
        edit: FieldEdit,
    },
    /// A standard field can only be switched off (`EditField`).
    RemoveField(FieldId),
    MoveField {
        id: FieldId,
        step: Step,
    },
    AddLens(String),
    EditLens {
        id: String,
        edit: LensEdit,
    },
    RemoveLens(String),
    AddFilter(String),
    EditFilter {
        id: String,
        edit: FilterEdit,
    },
    RemoveFilter(String),
    /// Brings a deleted field, lens or filter back (`SetGone`).
    Restore {
        kind: TrashKind,
        key: String,
    },
}

impl SetData {
    /// Makes `edit` and writes Klappe's file at once. The file is read anew first and the
    /// change joined into it. Without any data sheet one is made, named after the project,
    /// with the standard template. Refused when Klappe's own file cannot be read.
    pub fn edit(&self, edit: SetEdit) -> Result<(), ServiceError> {
        let text = klappe_store::this_device(&self.config)?;
        let device = device_of(&text)?;
        let loaded = self.load()?;
        let own = loaded.own(&text)?;
        let mut stored = loaded.merged();

        let created = stored.is_empty();
        if created {
            // The name a phone gives its film wins over the project's title (lowest mark).
            let mut sheet = Sheet::new(&self.title, clock(Mark::ZERO, device));
            sheet.project.at = Mark::ZERO;
            stored.push(sheet);
        }

        let mut copy = unify(&stored);
        let before_copy = copy.clone();
        let Some(before) = read_as_one(&copy).into_iter().next() else {
            return Ok(());
        };
        let mut after = before.clone();
        apply(&mut after, edit, clock(before.high(), device)).map_err(refused)?;
        write_back(&mut copy, &before, &after);

        let base = if created { Vec::new() } else { before_copy };
        let changed = changes(&base, &copy, &stored);
        if changed.is_empty() {
            return Ok(());
        }

        let merged = merge_projects(&own, &changed);
        let yaml = device_yaml(&merged).map_err(refused)?;
        klappe_store::write_device_file(&self.dir, MODULE, &text, yaml.as_bytes())?;

        Ok(())
    }
}

fn refused(error: VfxError) -> SetProblem {
    SetProblem::Refused(error.to_string())
}

/// The moment of an edit: the clock, never behind `high`, the newest mark of the sheet.
fn clock(high: Mark, device: DeviceId) -> Now {
    let at = Timestamp::now();
    let offset = TimeZone::system().to_offset(at);

    Now {
        stamp: Stamp::new(at, offset),
        mark: Mark::after(high, at.as_second(), device),
    }
}

fn id_of(text: &str) -> Result<Uuid, VfxError> {
    Uuid::parse_str(text).map_err(|_| VfxError::BadId(text.to_string()))
}

fn apply(sheet: &mut Sheet, edit: SetEdit, now: Now) -> Result<(), VfxError> {
    match edit {
        SetEdit::AddField { level, label, kind } => {
            sheet.add_field(level, &label, kind, now).map(drop)
        }
        SetEdit::EditField { id, edit } => sheet.edit_field(&id, edit, now),
        SetEdit::RemoveField(id) => sheet.remove_field(&id, now),
        SetEdit::MoveField { id, step } => sheet.move_field(&id, step, now),
        SetEdit::AddLens(name) => {
            sheet.add_lens(&name, now);

            Ok(())
        }
        SetEdit::EditLens { id, edit } => sheet.edit_lens(id_of(&id)?, edit, now),
        SetEdit::RemoveLens(id) => sheet.remove(EntityKind::Lens, id_of(&id)?, now),
        SetEdit::AddFilter(name) => sheet.add_filter(&name, now).map(drop),
        SetEdit::EditFilter { id, edit } => sheet.edit_filter(id_of(&id)?, edit, now),
        SetEdit::RemoveFilter(id) => sheet.remove(EntityKind::Filter, id_of(&id)?, now),
        SetEdit::Restore { kind, key } => sheet.restore(kind, &key, now),
    }
}

/// The entries of `after` that are new or differ from `before`.
fn changed<T: Clone + PartialEq, K: Ord>(
    before: &[T],
    after: &[T],
    key: impl Fn(&T) -> K,
) -> Vec<T> {
    let old: BTreeMap<K, &T> = before.iter().map(|e| (key(e), e)).collect();

    after
        .iter()
        .filter(|e| old.get(&key(e)) != Some(e))
        .cloned()
        .collect()
}

/// What the edit changed, as sheets to join into Klappe's file: for each sheet of `after`
/// that is new (not in `before`) the edited one whole, else a copy of the stored one that holds
/// only the entries that differ (a few fields of the template, a lens), so Klappe's file never
/// carries what a phone recorded. The artificial joins of `unify` are not copied.
fn changes(before: &[Sheet], after: &[Sheet], stored: &[Sheet]) -> Vec<Sheet> {
    let mut out = Vec::new();
    for sheet in after {
        let Some(original) = stored.iter().find(|s| s.id == sheet.id) else {
            continue;
        };
        let Some(old) = before.iter().find(|s| s.id == sheet.id) else {
            let mut whole = sheet.clone();
            whole.deleted = original.deleted.clone();
            whole.belongs = original.belongs.clone();
            out.push(whole);
            continue;
        };
        out.extend(only_changes(original, old, sheet));
    }

    out
}

fn only_changes(original: &Sheet, old: &Sheet, new: &Sheet) -> Option<Sheet> {
    let mut out = original.clone();
    out.template.fields = changed(&old.template.fields, &new.template.fields, |f| f.id.clone());
    out.lenses = changed(&old.lenses, &new.lenses, Entity::id);
    out.filters = changed(&old.filters, &new.filters, Entity::id);
    out.days = changed(&old.days, &new.days, Entity::id);
    out.takes = changed(&old.takes, &new.takes, Entity::id);
    out.splats = changed(&old.splats, &new.splats, Entity::id);
    out.setups = changed(&old.setups, &new.setups, Entity::id);
    out.media = changed(&old.media, &new.media, Entity::id);
    if new.project != old.project {
        out.project = new.project.clone();
    }
    if new.settings != old.settings {
        out.settings = new.settings.clone();
    }

    let nothing = out.template.fields.is_empty()
        && out.lenses.is_empty()
        && out.filters.is_empty()
        && out.days.is_empty()
        && out.takes.is_empty()
        && out.splats.is_empty()
        && out.setups.is_empty()
        && out.media.is_empty()
        && out.project == original.project
        && out.settings == original.settings;

    (!nothing).then_some(out)
}
