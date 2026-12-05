//! Edits of the field template (LF-40, LF-43). Each edit is checked on a copy first, so a
//! refused one changes nothing. Only the edited field is checked: a merge may leave others
//! in a state a local edit would have refused (a clashing key, a lost condition), and those
//! are handled on reading.

use std::collections::BTreeSet;

use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Now, Reg};
use crate::model::Sheet;
use crate::template::{Field, FieldId, Kind, Label, Level, Template};

/// Parts of `take.yaml` the app writes itself; no field may use these paths.
const TAKE_RESERVED: [&str; 6] = [
    "schema",
    "klappe",
    "drehtag",
    "uhrzeit",
    "hero.datei",
    "witness.datei",
];
const DAY_RESERVED: [&str; 2] = ["schema", "drehtag"];
const SPLAT_RESERVED: [&str; 6] = ["schema", "splat", "drehtag", "raum", "licht", "uhrzeit"];
/// What a lens field writes below its key.
pub(crate) const LENS_KEYS: [&str; 4] = ["name", "brennweite_mm", "anamorph", "squeeze"];
/// Number of files fields write into: see `group`.
const GROUPS: usize = 3;
/// Gap between orders, so a field can be put in between by hand.
const ORDER_STEP: u32 = 10;
/// Length of the generated export key's id part.
const KEY_ID_LEN: usize = 8;

/// Changes to a field; `None` leaves a part as it is.
#[derive(Debug, Clone, Default)]
pub struct FieldEdit {
    /// The user's own name; the field stops using its catalogue key.
    pub label: Option<String>,
    /// Only user fields.
    pub kind: Option<Kind>,
    pub enabled: Option<bool>,
    pub required: Option<bool>,
    pub carry: Option<bool>,
    pub condition: Option<Option<FieldId>>,
    pub export_key: Option<String>,
    pub order: Option<u32>,
    pub suggestions: Option<Vec<String>>,
}

/// Which way a field moves among the fields of its level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
}

fn path(key: &str) -> Vec<String> {
    key.split('.').map(str::to_string).collect()
}

/// The files a level's fields write into: day, take (with new setup), splat.
fn group(level: Level) -> usize {
    match level {
        Level::Day => 0,
        Level::Take | Level::NewSetup => 1,
        Level::Splat => 2,
    }
}

fn reserved(group: usize) -> Vec<Vec<String>> {
    let keys: &[&str] = match group {
        0 => &DAY_RESERVED,
        1 => &TAKE_RESERVED,
        _ => &SPLAT_RESERVED,
    };

    keys.iter().map(|k| path(k)).collect()
}

/// Every leaf path a field writes; a lens writes four below its key.
fn leaves(field: &Field) -> Vec<Vec<String>> {
    if field.kind != Kind::Lens {
        return vec![path(&field.export_key)];
    }

    LENS_KEYS
        .iter()
        .map(|part| {
            let mut p = path(&field.export_key);
            p.push(part.to_string());
            p
        })
        .collect()
}

/// An empty segment, or a path equal to, below or above one already taken.
fn clashes(leaves: &[Vec<String>], taken: &[Vec<String>]) -> bool {
    leaves.iter().any(|a| {
        a.iter().any(|s| s.trim().is_empty())
            || taken.iter().any(|b| a.starts_with(b) || b.starts_with(a))
    })
}

impl Template {
    /// Fields switched off by an export key that clashes with an earlier one (LF-61): the
    /// fields in the order of `born`, then id; the first of two clashing ones stays, the
    /// later is off. Derived, never stored: a new key brings the field back.
    pub fn effective_off(&self) -> BTreeSet<FieldId> {
        let mut taken: Vec<Vec<Vec<String>>> = (0..GROUPS).map(reserved).collect();
        let mut off = BTreeSet::new();

        for field in self.by_birth().into_iter().filter(|f| f.enabled) {
            let mine = leaves(field);
            let taken = &mut taken[group(field.level)];
            if clashes(&mine, taken) {
                off.insert(field.id.clone());
                continue;
            }
            taken.extend(mine);
        }

        off
    }

    /// The key of the enabled field `id` clashes with no other enabled field of its file
    /// or with a key the app writes itself. Fields in `skip` are not counted.
    fn check_key(&self, id: &FieldId, skip: &BTreeSet<FieldId>) -> Result<(), VfxError> {
        let Some(field) = self.field(id).filter(|f| f.enabled) else {
            return Ok(());
        };

        let mut taken = reserved(group(field.level));
        let others = self.fields.iter().filter(|f| {
            f.enabled
                && f.deleted.v.is_none()
                && &f.id != id
                && group(f.level) == group(field.level)
                && !skip.contains(&f.id)
        });
        for other in others {
            taken.extend(leaves(other));
        }
        if clashes(&leaves(field), &taken) {
            return Err(VfxError::BadKey(field.export_key.clone()));
        }

        Ok(())
    }

    /// A check field that another field names as its condition stays a check.
    fn check_retype(&self, id: &FieldId, kind: Option<&Kind>) -> Result<(), VfxError> {
        let was_check = self.field(id).is_some_and(|f| f.kind == Kind::Check);
        if !was_check || kind.is_none_or(|k| k == &Kind::Check) {
            return Ok(());
        }

        let user = self
            .fields
            .iter()
            .find(|f| f.deleted.v.is_none() && f.condition.as_ref() == Some(id));
        match user {
            Some(user) => Err(VfxError::BadCondition(user.id.0.clone())),
            None => Ok(()),
        }
    }

    /// The condition of `field` is another check field of its level.
    fn check_condition(&self, field: &Field) -> Result<(), VfxError> {
        if field.condition.is_some() && self.condition_of(field).is_none() {
            return Err(VfxError::BadCondition(field.id.0.clone()));
        }

        Ok(())
    }

    /// No clash and every condition fits.
    #[cfg(test)]
    pub(crate) fn check(&self) -> Result<(), VfxError> {
        if let Some(id) = self.effective_off().into_iter().next() {
            return Err(VfxError::BadKey(id.0));
        }

        self.fields.iter().try_for_each(|f| self.check_condition(f))
    }
}

impl Field {
    /// Sets the parts the edit names and marks the field as changed.
    fn apply(&mut self, edit: FieldEdit, now: Now) {
        if let Some(label) = edit.label {
            self.label = Label::Text(label);
        }
        if let Some(kind) = edit.kind {
            self.kind = kind;
        }
        if let Some(list) = edit.suggestions {
            self.suggestions = list;
        }
        self.enabled = edit.enabled.unwrap_or(self.enabled);
        self.required = edit.required.unwrap_or(self.required);
        self.carry = edit.carry.unwrap_or(self.carry);
        self.order = edit.order.unwrap_or(self.order);
        if let Some(condition) = edit.condition {
            self.condition = condition;
        }
        if let Some(key) = edit.export_key {
            self.export_key = key;
        }
        self.at = now.mark;
    }
}

impl Sheet {
    /// A new user field at the end of its level; the export key is a placeholder until
    /// the page sets one.
    pub fn add_field(
        &mut self,
        level: Level,
        label: &str,
        kind: Kind,
        now: Now,
    ) -> Result<FieldId, VfxError> {
        own_kind(&kind)?;
        let id = Uuid::new_v4().to_string();
        let top = self.template.of_level(level).last().map_or(0, |f| f.order);
        let short: String = id.chars().take(KEY_ID_LEN).collect();
        let field = Field {
            id: FieldId(id),
            level,
            label: Label::Text(label.to_string()),
            kind,
            order: top + ORDER_STEP,
            enabled: true,
            carry: level == Level::Take,
            required: false,
            condition: None,
            export_key: format!("feld_{short}"),
            suggestions: Vec::new(),
            born: now.mark,
            at: now.mark,
            deleted: Reg::zero(None),
        };
        let id = field.id.clone();

        let mut next = self.template.clone();
        next.fields.push(field);
        next.normalize();
        next.check_key(&id, &self.template.effective_off())?;
        self.template = next;

        Ok(id)
    }

    pub fn edit_field(
        &mut self,
        id: &FieldId,
        mut edit: FieldEdit,
        now: Now,
    ) -> Result<(), VfxError> {
        let mut next = self.template.clone();
        let field = next
            .fields
            .iter_mut()
            .find(|f| &f.id == id && f.deleted.v.is_none())
            .ok_or_else(|| VfxError::UnknownField(id.0.clone()))?;

        retype(id, edit.kind.as_ref())?;
        self.template.check_retype(id, edit.kind.as_ref())?;
        if let Some(list) = edit.suggestions.take() {
            let kind = edit.kind.as_ref().unwrap_or(&field.kind);
            edit.suggestions = Some(field.clean_suggestions(kind, &list)?);
        }
        let key_touched =
            edit.export_key.is_some() || (edit.enabled == Some(true) && !field.enabled);
        let condition_set = matches!(edit.condition, Some(Some(_)));
        field.apply(edit, now);

        if condition_set {
            let field = next
                .field(id)
                .ok_or_else(|| VfxError::UnknownField(id.0.clone()))?;
            next.check_condition(field)?;
        }
        if key_touched {
            next.check_key(id, &self.template.effective_off())?;
        }
        self.template = next;

        Ok(())
    }

    /// Deletes a user field: it is hidden, reads as empty and is not exported; its values stay
    /// (LF-63). A standard field can only be switched off.
    pub fn remove_field(&mut self, id: &FieldId, now: Now) -> Result<(), VfxError> {
        if !id.is_user() {
            return Err(VfxError::StandardField(id.0.clone()));
        }

        if let Some(field) = self.template.fields.iter_mut().find(|f| &f.id == id) {
            field.deleted = Reg::new(Some(now.mark), now.mark);
        }

        Ok(())
    }

    /// Moves a field one place among the fields of its level, as `of_level` lists them
    /// (switched off ones included, deleted not). At the edge nothing changes.
    pub fn move_field(&mut self, id: &FieldId, step: Step, now: Now) -> Result<(), VfxError> {
        let field = self
            .template
            .field(id)
            .ok_or_else(|| VfxError::UnknownField(id.0.clone()))?;
        let mut list: Vec<FieldId> = self
            .template
            .of_level(field.level)
            .iter()
            .map(|f| f.id.clone())
            .collect();
        let at = list
            .iter()
            .position(|f| f == id)
            .ok_or_else(|| VfxError::UnknownField(id.0.clone()))?;
        let other = match step {
            Step::Up => at.checked_sub(1),
            Step::Down => Some(at + 1).filter(|&n| n < list.len()),
        };
        let Some(other) = other else {
            return Ok(());
        };

        let order_of = |f: &FieldId| self.template.field(f).map_or(0, |f| f.order);
        let mut orders: Vec<(FieldId, u32)> =
            list.iter().map(|f| (f.clone(), order_of(f))).collect();
        // A tie anywhere in the level (two devices adding a field) could make a swapped field
        // pass its new neighbour too: then number the level anew in the moved sequence.
        let tied = orders.windows(2).any(|w| w[0].1 == w[1].1);
        if tied {
            list.swap(at, other);
            orders = list
                .into_iter()
                .zip((1..).map(|n| n * ORDER_STEP))
                .collect();
        } else {
            let (a, b) = (orders[at].1, orders[other].1);
            orders[at].1 = b;
            orders[other].1 = a;
        }

        for (id, order) in orders {
            let Some(f) = self.template.fields.iter_mut().find(|f| f.id == id) else {
                continue;
            };
            if f.order != order {
                f.order = order;
                f.at = now.mark;
            }
        }

        Ok(())
    }
}

/// A new kind for field `id`: only a field of one's own takes one, and only a kind it may have.
fn retype(id: &FieldId, kind: Option<&Kind>) -> Result<(), VfxError> {
    let Some(kind) = kind else {
        return Ok(());
    };
    if !id.is_user() {
        return Err(VfxError::StandardField(id.0.clone()));
    }

    own_kind(kind)
}

/// A kind a field of one's own may have: a distance only once its export knows where the
/// unit goes (`fokus.einheit` belongs to the focus pair).
fn own_kind(kind: &Kind) -> Result<(), VfxError> {
    if *kind == Kind::Distance {
        return Err(VfxError::KindNotOffered(kind.name()));
    }

    Ok(())
}
