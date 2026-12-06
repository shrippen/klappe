//! Values of fields and their check against the field's kind.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use uuid::Uuid;

use crate::distance::Distance;
use crate::error::VfxError;
use crate::mark::{Mark, Reg};
use crate::stamp::Stamp;
use crate::template::{ChoiceOption, Field, FieldId, Kind};

/// The standard field whose text is an angle or a time (LF-14).
const SHUTTER_ID: &str = "shutter";
const DEGREE: char = '°';

/// A shutter as stored: a plain number is an angle and gets its sign (`180` is `180°`), the
/// decimal sign is a point (`172,8` is `172.8°`); a time like `1/50` stays as it is.
fn shutter_text(text: &str) -> String {
    let text = text.trim();
    let number = text.strip_suffix(DEGREE).unwrap_or(text).replace(',', ".");
    let plain = number.chars().all(|c| c.is_ascii_digit() || c == '.');
    if !number.is_empty() && plain && number.parse::<f64>().is_ok() {
        return format!("{number}{DEGREE}");
    }

    text.replace(',', ".")
}

/// One filter on a take, with the strength chosen from its list; none for a filter without
/// strengths. The same filter may be used twice (stacked ND).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FilterUse {
    pub filter: Uuid,
    pub strength: Option<String>,
}

/// A number typed with a comma or a point (`2,8` and `2.8` are the same, NF-04).
fn decimal(text: &str) -> Option<f64> {
    text.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}

/// The number a page sent: a JSON number, or text with a comma or a point.
fn number_of(json: &Json) -> Option<f64> {
    match json {
        Json::Number(n) => n.as_f64().filter(|n| n.is_finite()),
        Json::String(s) => decimal(s),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Value {
    Bool(bool),
    Text(String),
    Number(f64),
    Choice(String),
    Lens(Uuid),
    /// The filters of a take; empty is "no filters", which is not the same as no value.
    Filters(Vec<FilterUse>),
    Time(Stamp),
    Distance(Distance),
}

impl Value {
    /// Empty text counts as no value.
    pub fn is_filled(&self) -> bool {
        match self {
            Value::Text(t) => !t.trim().is_empty(),
            _ => true,
        }
    }

    /// The same value as a page's change would mean it: for filters the collection, whatever
    /// its order (LF-48); any other value as it is.
    pub fn same(&self, other: &Value) -> bool {
        let (Value::Filters(mine), Value::Filters(theirs)) = (self, other) else {
            return self == other;
        };
        let (mut mine, mut theirs) = (mine.clone(), theirs.clone());
        mine.sort();
        theirs.sort();

        mine == theirs
    }

    /// Plain JSON for pages: bool, text, number, choice value, lens id, filters as a list of
    /// `{filter, strength}`, ISO time, a distance as `{reach: 2.4 | "inf", unit: "m"}`.
    pub fn to_json(&self) -> Json {
        match self {
            Value::Bool(b) => Json::Bool(*b),
            Value::Text(t) | Value::Choice(t) => Json::String(t.clone()),
            Value::Number(n) => serde_json::Number::from_f64(*n).map_or(Json::Null, Json::Number),
            Value::Lens(id) => Json::String(id.to_string()),
            Value::Filters(list) => Json::Array(list.iter().map(FilterUse::to_json).collect()),
            Value::Time(t) => Json::String(t.to_string()),
            Value::Distance(d) => serde_json::to_value(d).unwrap_or(Json::Null),
        }
    }
}

impl FilterUse {
    fn to_json(&self) -> Json {
        serde_json::json!({"filter": self.filter.to_string(), "strength": self.strength})
    }

    /// `{filter: <id>, strength: <text or null>}`; other keys (a name for show) are ignored.
    fn parse(json: &Json) -> Option<Self> {
        let filter = json.get("filter")?.as_str()?.parse().ok()?;
        let strength = match json.get("strength") {
            None | Some(Json::Null) => None,
            Some(Json::String(s)) => Some(s.clone()),
            Some(_) => return None,
        };

        Some(Self { filter, strength })
    }
}

/// The choice when it is one of the options.
fn choice_value(options: &[ChoiceOption], chosen: &str) -> Option<Value> {
    let found = options.iter().any(|o| o.value == chosen);

    found.then(|| Value::Choice(chosen.to_string()))
}

fn filter_list(items: &[Json]) -> Option<Value> {
    let list = items.iter().map(FilterUse::parse).collect::<Option<_>>();

    list.map(Value::Filters)
}

impl Field {
    /// Reads a page's JSON as a value of this field's kind. `None` clears the value (JSON
    /// null or empty text). A wrong type is `BadValue`. Whether a lens exists is the
    /// sheet's business.
    pub fn parse(&self, json: &Json) -> Result<Option<Value>, VfxError> {
        let blank = matches!(json, Json::String(s) if s.trim().is_empty());
        if json.is_null() || (blank && matches!(self.kind, Kind::Number { .. })) {
            return Ok(None);
        }

        let value = self.typed(json)?;

        Ok(Some(value).filter(Value::is_filled))
    }

    /// The JSON as a value of this field's kind.
    fn typed(&self, json: &Json) -> Result<Value, VfxError> {
        let bad = || VfxError::BadValue(self.id.0.clone());
        let value = match (&self.kind, json) {
            (Kind::Check | Kind::YesNo, Json::Bool(b)) => Value::Bool(*b),
            (Kind::Text, Json::String(s)) => Value::Text(self.text_of(s)),
            (Kind::Number { .. }, Json::Number(_) | Json::String(_)) => {
                Value::Number(number_of(json).ok_or_else(bad)?)
            }
            (Kind::Choice { options }, Json::String(s)) => {
                choice_value(options, s).ok_or_else(bad)?
            }
            (Kind::Lens, Json::String(s)) => Value::Lens(s.parse().map_err(|_| bad())?),
            (Kind::Filter, Json::Array(items)) => filter_list(items).ok_or_else(bad)?,
            (Kind::Time, Json::String(s)) => Value::Time(s.parse().map_err(|_| bad())?),
            (Kind::Distance, Json::Object(_)) => {
                Value::Distance(serde_json::from_value(json.clone()).map_err(|_| bad())?)
            }
            _ => return Err(bad()),
        };

        Ok(value)
    }
}

impl Field {
    /// Text as stored: a shutter gets its sign (`180` is `180°`), any other text stays.
    fn text_of(&self, text: &str) -> String {
        if self.id.as_str() == SHUTTER_ID {
            return shutter_text(text);
        }

        text.to_string()
    }

    /// The value is a number or a shutter: written with a point, shown with the decimal sign
    /// of the language.
    pub fn has_decimals(&self) -> bool {
        match self.kind {
            Kind::Number { .. } => true,
            Kind::Text => self.id.as_str() == SHUTTER_ID,
            _ => false,
        }
    }

    /// A list of suggestions (LF-46) as stored, for a field of `kind`: only a number or a
    /// text field offers them. Numbers are written with a point, a shutter with its sign,
    /// empty and repeated entries are dropped; a number that is none is `BadValue`.
    pub(crate) fn clean_suggestions(
        &self,
        kind: &Kind,
        list: &[String],
    ) -> Result<Vec<String>, VfxError> {
        let bad = || VfxError::BadValue(self.id.0.clone());
        let entries: Vec<&String> = list.iter().filter(|e| !e.trim().is_empty()).collect();
        if entries.is_empty() {
            return Ok(Vec::new());
        }
        if !kind.takes_suggestions() {
            return Err(bad());
        }

        let mut out: Vec<String> = Vec::new();
        for entry in entries {
            let clean = match kind {
                Kind::Number { .. } => decimal(entry).ok_or_else(bad)?.to_string(),
                Kind::Text if self.id.as_str() == SHUTTER_ID => shutter_text(entry),
                Kind::Text => entry.trim().to_string(),
                _ => return Err(bad()),
            };
            if !out.contains(&clean) {
                out.push(clean);
            }
        }

        Ok(out)
    }
}

/// The values of one entity, by field. Each is a register, so a cleared value (`None`) is a
/// change too and a merge does not bring the old one back.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Values(BTreeMap<FieldId, Reg<Option<Value>>>);

impl Values {
    pub fn new() -> Self {
        Self::default()
    }

    /// The value, `None` when cleared or never set.
    pub fn get(&self, id: &FieldId) -> Option<&Value> {
        self.0.get(id)?.v.as_ref()
    }

    pub fn contains_key(&self, id: &FieldId) -> bool {
        self.get(id).is_some()
    }

    /// Fields with a value.
    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (&FieldId, &Value)> {
        self.0
            .iter()
            .filter_map(|(id, reg)| reg.v.as_ref().map(|v| (id, v)))
    }

    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.iter().map(|(_, v)| v)
    }

    /// Sets the value of a field, or clears it with `None`.
    pub fn set(&mut self, id: FieldId, value: Option<Value>, at: Mark) {
        self.0.insert(id, Reg::new(value, at));
    }

    /// The value of `id` changed in place, its mark kept, where `change` gives a new one: a
    /// reading of the same value, not an edit.
    pub(crate) fn convert(&mut self, id: &FieldId, change: impl Fn(&Value) -> Option<Value>) {
        let Some(reg) = self.0.get_mut(id) else {
            return;
        };
        if let Some(new) = reg.v.as_ref().and_then(&change) {
            reg.v = Some(new);
        }
    }

    /// Clears every value for which `drop(field, value)` holds.
    pub(crate) fn clear_where(&mut self, at: Mark, drop: impl Fn(&FieldId, &Value) -> bool) {
        for (id, reg) in &mut self.0 {
            if reg.v.as_ref().is_some_and(|v| drop(id, v)) {
                *reg = Reg::new(None, at);
            }
        }
    }

    /// Per field the later change.
    pub(crate) fn join(&self, other: &Values) -> Values {
        let mut out = self.0.clone();
        for (id, reg) in &other.0 {
            let joined = match out.get(id) {
                Some(mine) => mine.join(reg),
                None => reg.clone(),
            };
            out.insert(id.clone(), joined);
        }

        Values(out)
    }

    /// The same values under other ids: `field` names the id a field's value goes under,
    /// `lens` the lens a lens value names, `filter` each filter a filters value names. Values landing on one id join, the later change
    /// wins.
    pub(crate) fn remap(
        &self,
        field: impl Fn(&FieldId) -> FieldId,
        lens: impl Fn(Uuid) -> Uuid,
        filter: impl Fn(Uuid) -> Uuid,
    ) -> Values {
        let mut out: BTreeMap<FieldId, Reg<Option<Value>>> = BTreeMap::new();
        for (id, reg) in &self.0 {
            let value = reg.v.as_ref().map(|v| match v {
                Value::Lens(l) => Value::Lens(lens(*l)),
                Value::Filters(list) => Value::Filters(
                    list.iter()
                        .map(|u| FilterUse {
                            filter: filter(u.filter),
                            strength: u.strength.clone(),
                        })
                        .collect(),
                ),
                other => other.clone(),
            });
            let moved = Reg::new(value, reg.at);
            let id = field(id);
            let joined = match out.get(&id) {
                Some(mine) => mine.join(&moved),
                None => moved,
            };
            out.insert(id, joined);
        }

        Values(out)
    }

    pub(crate) fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        self.0.values().map(|r| r.at)
    }
}
