//! The field template: what a project asks per take, per new setup, per splat and per day.
//!
//! ```text
//! Template -> Field { level, label, kind, order, enabled, carry, required, condition, key }
//! entity.values: FieldId -> Value        (a disabled field keeps its value, LF-43)
//! ```
//! A field is one register as a whole (`at`): of two devices' edits of it the later wins.
//! What is asked is derived on reading: a field whose export key clashes with an earlier
//! one (by `born`, then id) counts as switched off, a condition that no longer fits counts
//! as none.

use klappe_unterwegs::{Mark, Reg};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::value::Value;
pub use crate::value::Values;

/// Export key endings of the two halves of a pair (`fokus.start`, `fokus.ende`).
const PAIR_START: &str = ".start";
const PAIR_END: &str = ".ende";

/// Stable id: a short word for a standard field (`iso`), a UUID for a user field.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FieldId(pub String);

impl FieldId {
    pub fn new(id: &str) -> Self {
        Self(id.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// User fields have a UUID as id; only they can be removed.
    pub fn is_user(&self) -> bool {
        Uuid::parse_str(&self.0).is_ok()
    }
}

/// What an entity the field belongs to is asked once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Once per shooting day.
    Day,
    Take,
    /// Once per setup (picture + setup of a day).
    NewSetup,
    Splat,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Day, Level::Take, Level::NewSetup, Level::Splat];

    pub fn key(&self) -> &'static str {
        match self {
            Level::Day => "vfx.level.day",
            Level::Take => "vfx.level.take",
            Level::NewSetup => "vfx.level.new_setup",
            Level::Splat => "vfx.level.splat",
        }
    }
}

/// A name: a catalogue key (standard fields) or the user's own text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Label {
    Key(String),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChoiceOption {
    pub value: String,
    pub label: Label,
}

/// How a field is asked and what it holds. A new kind goes into `Kind::ALL` too.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Check,
    YesNo,
    Text,
    Number {
        unit: Option<String>,
    },
    Choice {
        options: Vec<ChoiceOption>,
    },
    Lens,
    Filter,
    Time,
    /// A focus distance with its unit, or ∞ (LF-14).
    Distance,
}

impl Kind {
    /// Every kind, in the order a field's kind is offered (those `for_own_fields` allows);
    /// number and choice empty. Names are read back and catalogue keys checked through this
    /// list.
    pub const ALL: [Kind; 9] = [
        Kind::Check,
        Kind::YesNo,
        Kind::Text,
        Kind::Number { unit: None },
        Kind::Choice {
            options: Vec::new(),
        },
        Kind::Lens,
        Kind::Filter,
        Kind::Time,
        Kind::Distance,
    ];

    /// A field of one's own may have this kind: not a distance, as long as the export has no
    /// place for its unit (`fokus.einheit` belongs to the focus pair).
    pub fn for_own_fields(&self) -> bool {
        *self != Kind::Distance
    }

    /// A field of this kind offers presets as chips: only a number or a text (LF-46 of the Companion). The
    /// Companion's pages ask this instead of naming the kinds themselves (its audit, finding 3).
    pub fn takes_suggestions(&self) -> bool {
        matches!(self, Kind::Number { .. } | Kind::Text)
    }

    pub fn key(&self) -> &'static str {
        match self {
            Kind::Check => "vfx.kind.check",
            Kind::YesNo => "vfx.kind.yes_no",
            Kind::Text => "vfx.kind.text",
            Kind::Number { .. } => "vfx.kind.number",
            Kind::Choice { .. } => "vfx.kind.choice",
            Kind::Lens => "vfx.kind.lens",
            Kind::Filter => "vfx.kind.filter",
            Kind::Time => "vfx.kind.time",
            Kind::Distance => "vfx.kind.distance",
        }
    }

    /// Machine name, the same as the stored `type`.
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Check => "check",
            Kind::YesNo => "yes_no",
            Kind::Text => "text",
            Kind::Number { .. } => "number",
            Kind::Choice { .. } => "choice",
            Kind::Lens => "lens",
            Kind::Filter => "filter",
            Kind::Time => "time",
            Kind::Distance => "distance",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub id: FieldId,
    pub level: Level,
    pub label: Label,
    pub kind: Kind,
    pub order: u32,
    pub enabled: bool,
    /// Take level: take the value over from the previous take.
    pub carry: bool,
    pub required: bool,
    /// Shown only while this check field of the same level is true.
    pub condition: Option<FieldId>,
    /// Dotted path in `take.yaml` / `splat.yaml`: `hero.iso` is `hero: {iso: ..}`.
    pub export_key: String,
    #[serde(default)]
    pub suggestions: Vec<String>,
    /// Creation of the field; `Mark::ZERO` for the standard fields.
    pub born: Mark,
    /// Last edit of the field as a whole.
    pub at: Mark,
    /// Deleted: hidden and reading as empty, the values stay (LF-63). Its own register, so a
    /// deletion and an edit of another device both count.
    pub deleted: Reg<Option<Mark>>,
}

/// The fields, kept sorted by id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub fields: Vec<Field>,
}

impl Kind {
    /// A value of this kind's type, for a choice one of its options; one that is not reads
    /// as empty (it stays stored, and reads again when the kind or option is back).
    pub fn fits(&self, value: &Value) -> bool {
        if let (Kind::Choice { options }, Value::Choice(chosen)) = (self, value) {
            return options.iter().any(|o| &o.value == chosen);
        }

        matches!(
            (self, value),
            (Kind::Check | Kind::YesNo, Value::Bool(_))
                | (Kind::Text, Value::Text(_))
                | (Kind::Number { .. }, Value::Number(_))
                | (Kind::Lens, Value::Lens(_))
                | (Kind::Filter, Value::Filters(_))
                | (Kind::Time, Value::Time(_))
                // Old focus text that reads as no distance is shown and exported as it is,
                // until a distance replaces it (LF-18); a page can set only a distance.
                | (Kind::Distance, Value::Distance(_) | Value::Text(_))
        )
    }
}

impl Template {
    /// A field that is not deleted.
    pub fn field(&self, id: &FieldId) -> Option<&Field> {
        self.fields
            .iter()
            .find(|f| &f.id == id && f.deleted.v.is_none())
    }

    /// Puts the fields in their stored order, by id.
    pub fn normalize(&mut self) {
        self.fields.sort_by(|a, b| a.id.cmp(&b.id));
    }

    /// Fields of a level in their order, switched off ones included, deleted ones not.
    pub fn of_level(&self, level: Level) -> Vec<&Field> {
        let mut out: Vec<&Field> = self
            .fields
            .iter()
            .filter(|f| f.level == level && f.deleted.v.is_none())
            .collect();
        out.sort_by(|a, b| (a.order, a.born, &a.id).cmp(&(b.order, b.born, &b.id)));

        out
    }

    /// Enabled fields of a level in order, without those off by a key clash: what is asked,
    /// exported and counted.
    pub fn active(&self, level: Level) -> Vec<&Field> {
        let off = self.effective_off();
        let mut out = self.of_level(level);
        out.retain(|f| f.enabled && !off.contains(&f.id));

        out
    }

    /// Active fields of a level whose condition holds for `values` (LF-40).
    pub fn visible(&self, level: Level, values: &Values) -> Vec<&Field> {
        let mut out = self.active(level);
        out.retain(|f| self.shown(f, values));

        out
    }

    /// The condition of a field as far as it still fits: its target is a check of the same
    /// level, other than the field. A condition that does not fit counts as none.
    pub fn condition_of<'a>(&'a self, field: &'a Field) -> Option<&'a FieldId> {
        let condition = field.condition.as_ref()?;
        let target = self.field(condition)?;
        let fits = target.level == field.level && target.kind == Kind::Check;

        (fits && condition != &field.id).then_some(condition)
    }

    /// The field's condition (if any) holds for `values`.
    pub fn shown(&self, field: &Field, values: &Values) -> bool {
        let Some(condition) = self.condition_of(field) else {
            return true;
        };

        values.get(condition) == Some(&Value::Bool(true))
    }

    /// All fields that are not deleted, the earliest born first: the order of the key clash
    /// rule.
    pub(crate) fn by_birth(&self) -> Vec<&Field> {
        let mut out: Vec<&Field> = self
            .fields
            .iter()
            .filter(|f| f.deleted.v.is_none())
            .collect();
        out.sort_by(|a, b| (a.born, &a.id).cmp(&(b.born, &b.id)));

        out
    }
}

impl Template {
    /// The field shown in one row with `field` (LF-14): a text or distance field with the
    /// export key `<group>.start` goes with the active field of the same kind of its level at
    /// `<group>.ende`.
    pub fn pair_of(&self, field: &Field) -> Option<&Field> {
        let group = field.export_key.strip_suffix(PAIR_START)?;
        let end = format!("{group}{PAIR_END}");
        let pairs = matches!(field.kind, Kind::Text | Kind::Distance);

        self.active(field.level)
            .into_iter()
            .find(|f| pairs && f.export_key == end && f.kind == field.kind)
    }
}

impl Field {
    /// The value of this field as it reads: empty when it is not of the field's type.
    pub fn read<'a>(&self, values: &'a Values) -> Option<&'a Value> {
        values.get(&self.id).filter(|v| self.kind.fits(v))
    }
}
