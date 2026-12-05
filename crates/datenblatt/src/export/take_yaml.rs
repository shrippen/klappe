//! `take.yaml` (Lastenheft 6.1) and `splat.yaml` (6.2): fixed keys, then the enabled fields
//! of the template at their export keys. Numbers with a point, missing values `null`, every
//! string double-quoted.

use serde_norway::{Mapping, Number, Value};
use uuid::Uuid;

use crate::distance::{Distance, Reach};
use crate::error::VfxError;
use crate::model::{Lens, Optics, Sheet, EXPORT_SCHEMA};
use crate::template::{Field, Kind, Level, Values};
use crate::value::{FilterUse, Value as Val};

/// Maps whose first key is written by the app (`hero.datei`, `witness.datei`).
const FILE_GROUPS: [&str; 2] = ["hero", "witness"];
const FILE_KEY: &str = "datei";
const INDENT: usize = 2;
/// The CSV cell of a take with no filters.
const NO_FILTERS: &str = "-";
/// A focus at infinity, as text (LF-14).
const INFINITE_TEXT: &str = "∞";
/// Whole numbers up to here are written without a decimal point.
const MAX_WHOLE: f64 = 1e15;

fn text(s: &str) -> Value {
    Value::String(s.to_string())
}

fn map(pairs: Vec<(&str, Value)>) -> Value {
    Value::Mapping(pairs.into_iter().map(|(k, v)| (text(k), v)).collect())
}

fn whole(n: f64) -> bool {
    n.fract() == 0.0 && n.abs() < MAX_WHOLE
}

fn number(n: f64) -> Value {
    if whole(n) {
        return Value::Number(Number::from(n as i64));
    }

    Value::Number(Number::from(n))
}

/// A number as text, with a point: `75`, `2.8`.
pub(super) fn number_text(n: f64) -> String {
    if whole(n) {
        return (n as i64).to_string();
    }

    n.to_string()
}

/// Sets `a.b.c` in nested maps, creating them where the first key stands.
fn put(out: &mut Mapping, key: &str, value: Value) {
    let Some((head, rest)) = key.split_once('.') else {
        out.insert(text(key), value);
        return;
    };

    let slot = out
        .entry(text(head))
        .or_insert_with(|| Value::Mapping(Mapping::new()));
    if let Value::Mapping(inner) = slot {
        put(inner, rest, value);
    }
}

fn plain(kind: &Kind, value: Option<&Val>) -> Value {
    match (kind, value) {
        // An unticked box is false, not unknown.
        (Kind::Check, Some(Val::Bool(b))) => Value::Bool(*b),
        (Kind::Check, _) => Value::Bool(false),
        (_, Some(Val::Bool(b))) => Value::Bool(*b),
        (_, Some(Val::Text(s) | Val::Choice(s))) => text(s),
        (_, Some(Val::Number(n))) => number(*n),
        (_, Some(Val::Time(t))) => text(&t.to_string()),
        (_, Some(Val::Distance(d))) => text(&distance_text(d)),
        _ => Value::Null,
    }
}

fn put_lens(sheet: &Sheet, out: &mut Mapping, key: &str, value: Option<&Val>) {
    let lens: Option<&Lens> = match value {
        Some(Val::Lens(id)) => sheet.lens(*id).ok(),
        _ => None,
    };
    let Some(lens) = lens else {
        for part in ["name", "brennweite_mm", "anamorph", "squeeze"] {
            put(out, &format!("{key}.{part}"), Value::Null);
        }
        return;
    };

    let spec = &lens.spec.v;
    let squeeze = spec.optics.squeeze(spec.squeeze);
    let parts = [
        ("name", text(&spec.name)),
        ("brennweite_mm", spec.focal_mm.map_or(Value::Null, number)),
        ("anamorph", Value::Bool(spec.optics != Optics::Spherical)),
        ("squeeze", squeeze.map_or(Value::Null, number)),
    ];
    for (part, v) in parts {
        put(out, &format!("{key}.{part}"), v);
    }
}

/// The filters of a value with their names, in the order given. A filter the sheet does not
/// know is left out; a deleted one is still named (LF-63).
pub(super) fn named_filters<'a>(
    sheet: &'a Sheet,
    list: &'a [FilterUse],
) -> impl Iterator<Item = (&'a str, Option<&'a str>)> {
    list.iter().filter_map(|used| {
        let name = sheet.filter_any(used.filter)?.spec.v.name.as_str();

        Some((name, used.strength.as_deref()))
    })
}

/// `[{name, staerke}]`; `null` when not recorded, `[]` for no filters (6.1).
fn filters_value(sheet: &Sheet, value: Option<&Val>) -> Value {
    let Some(Val::Filters(list)) = value else {
        return Value::Null;
    };
    let items = named_filters(sheet, list).map(|(name, strength)| {
        map(vec![
            ("name", text(name)),
            ("staerke", strength.map_or(Value::Null, text)),
        ])
    });

    Value::Sequence(items.collect())
}

/// The enabled fields of a level at their keys; a hidden one (condition) is `null`.
fn write_level(sheet: &Sheet, level: Level, values: &Values, out: &mut Mapping) {
    for field in sheet.template.active(level) {
        let value = sheet
            .read(field, values)
            .filter(|_| sheet.template.shown(field, values));
        match field.kind {
            Kind::Lens => put_lens(sheet, out, &field.export_key, value),
            Kind::Filter => put(out, &field.export_key, filters_value(sheet, value)),
            _ => put(out, &field.export_key, plain(&field.kind, value)),
        }
    }
}

/// Puts `datei: null` first in `hero` and `witness`; a group no field made goes to the
/// front.
fn with_files(fields: Mapping) -> Mapping {
    let mut out = Mapping::new();
    let mut seen = [false; 2];

    for (key, value) in fields {
        let group = FILE_GROUPS.iter().position(|g| key.as_str() == Some(g));
        let (Some(at), Value::Mapping(inner)) = (group, &value) else {
            out.insert(key, value);
            continue;
        };

        seen[at] = true;
        let mut with = Mapping::new();
        with.insert(text(FILE_KEY), Value::Null);
        with.extend(inner.clone());
        out.insert(key, Value::Mapping(with));
    }

    let mut front = Mapping::new();
    for (group, seen) in FILE_GROUPS.iter().zip(seen) {
        if !seen {
            front.insert(text(group), map(vec![(FILE_KEY, Value::Null)]));
        }
    }
    front.extend(out);

    front
}

fn day_key(sheet: &Sheet, day_id: Uuid) -> Result<Value, VfxError> {
    let day = sheet.day(day_id)?;

    Ok(map(vec![
        ("name", text(&day.name.v)),
        ("datum", text(&day.date.v.to_string())),
    ]))
}

/// The `take.yaml` of one take (6.1).
pub fn take_yaml(sheet: &Sheet, take_id: Uuid) -> Result<String, VfxError> {
    let take = sheet.take(take_id)?;
    let empty = Values::new();
    let setup = sheet.answers_of(take).map_or(&empty, |s| &s.values);

    let mut fields = Mapping::new();
    write_level(sheet, Level::Take, &take.values, &mut fields);
    write_level(sheet, Level::NewSetup, setup, &mut fields);

    let slate = &take.slate.v;
    let mut root = Mapping::new();
    root.insert(text("schema"), number(f64::from(EXPORT_SCHEMA)));
    root.insert(
        text("klappe"),
        map(vec![
            ("bild", text(&slate.picture)),
            ("einstellung", text(&slate.setup)),
            ("take", number(f64::from(slate.take))),
        ]),
    );
    root.insert(text("drehtag"), day_key(sheet, take.day_id)?);
    root.insert(text("uhrzeit"), text(&take.time.v.to_string()));
    root.extend(with_files(fields));

    Ok(emit(&Value::Mapping(root)))
}

/// The `drehtag.yaml` of a day (6.2): the fields of the day level.
pub fn drehtag_yaml(sheet: &Sheet, day_id: Uuid) -> Result<String, VfxError> {
    let day = sheet.day(day_id)?;

    let mut root = Mapping::new();
    root.insert(text("schema"), number(f64::from(EXPORT_SCHEMA)));
    root.insert(text("drehtag"), day_key(sheet, day_id)?);
    write_level(sheet, Level::Day, &day.values, &mut root);

    Ok(emit(&Value::Mapping(root)))
}

/// The `splat.yaml` of one splat (6.2).
pub fn splat_yaml(sheet: &Sheet, splat_id: Uuid) -> Result<String, VfxError> {
    let splat = sheet.splat(splat_id)?;

    let mut root = Mapping::new();
    root.insert(text("schema"), number(f64::from(EXPORT_SCHEMA)));
    root.insert(text("splat"), text(&splat.label()));
    root.insert(text("drehtag"), day_key(sheet, splat.day_id)?);
    root.insert(text("raum"), text(&splat.room.v));
    root.insert(text("licht"), text(&splat.light.v));
    let time = splat.time.v.map_or(Value::Null, |t| text(&t.to_string()));
    root.insert(text("uhrzeit"), time);
    write_level(sheet, Level::Splat, &splat.values, &mut root);

    Ok(emit(&Value::Mapping(root)))
}

/// What a CSV cell shows for a field value.
pub(super) fn cell(sheet: &Sheet, field: &Field, values: &Values) -> String {
    let value = sheet
        .read(field, values)
        .filter(|_| sheet.template.shown(field, values));
    let Some(value) = value else {
        return String::new();
    };

    match value {
        Val::Bool(b) => b.to_string(),
        Val::Text(s) | Val::Choice(s) => s.clone(),
        Val::Number(n) => number_text(*n),
        Val::Time(t) => t.to_string(),
        Val::Lens(id) => sheet
            .lens(*id)
            .map(|l| l.spec.v.name.clone())
            .unwrap_or_default(),
        Val::Filters(list) => filters_cell(sheet, list),
        Val::Distance(d) => distance_text(d),
    }
}

/// A distance as text until `take.yaml` schema 3 writes it as a number: `2.4 m`, `∞`.
fn distance_text(distance: &Distance) -> String {
    match distance.reach {
        Reach::Finite(n) => format!("{} {}", number_text(n), distance.unit.name()),
        Reach::Infinite => INFINITE_TEXT.to_string(),
    }
}

/// `ND=0.6|Pol`; `-` for no filters (6.1).
fn filters_cell(sheet: &Sheet, list: &[FilterUse]) -> String {
    if list.is_empty() {
        return NO_FILTERS.to_string();
    }

    let parts: Vec<String> = named_filters(sheet, list)
        .map(|(name, strength)| match strength {
            Some(strength) => format!("{name}={strength}"),
            None => name.to_string(),
        })
        .collect();

    parts.join("|")
}

/// Block-style YAML of a value tree: every string double-quoted (JSON escaping is valid
/// YAML), so no loader reads free text as a date, bool or number.
fn emit(value: &Value) -> String {
    let mut out = String::new();
    if let Value::Mapping(map) = value {
        emit_map(map, 0, &mut out);
    }

    out
}

fn emit_map(map: &Mapping, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    for (key, value) in map {
        out.push_str(&pad);
        out.push_str(&key_text(key.as_str().unwrap_or_default()));
        out.push(':');

        match value {
            Value::Mapping(m) if !m.is_empty() => {
                out.push('\n');
                emit_map(m, indent + INDENT, out);
            }
            Value::Sequence(items) if !items.is_empty() => {
                out.push('\n');
                for item in items {
                    out.push_str(&format!("{pad}{}- {}\n", " ".repeat(INDENT), flow(item)));
                }
            }
            Value::Sequence(_) => out.push_str(" []\n"),
            other => {
                out.push(' ');
                out.push_str(&scalar(other));
                out.push('\n');
            }
        }
    }
}

/// A list item: a map on one line, `{name: "ND", staerke: null}`.
fn flow(value: &Value) -> String {
    let Value::Mapping(map) = value else {
        return scalar(value);
    };
    let pairs: Vec<String> = map
        .iter()
        .map(|(k, v)| {
            format!(
                "{}: {}",
                key_text(k.as_str().unwrap_or_default()),
                scalar(v)
            )
        })
        .collect();

    format!("{{{}}}", pairs.join(", "))
}

fn scalar(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => quote(s),
        // Nothing else is built.
        _ => "null".to_string(),
    }
}

/// A double-quoted scalar. JSON leaves the YAML line breaks U+0085, U+2028, U+2029 raw.
fn quote(text: &str) -> String {
    let json = serde_json::to_string(text).unwrap_or_default();

    json.replace('\u{85}', "\\u0085")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// Plain words YAML 1.1 loaders read as bool or null.
const YAML_WORDS: [&str; 10] = [
    "y", "n", "yes", "no", "on", "off", "true", "false", "null", "~",
];

/// A key as written: plain when it is a lower-case word a loader reads as text, else
/// double-quoted (`no` would load as `false`).
fn key_text(key: &str) -> String {
    let word = key
        .chars()
        .enumerate()
        .all(|(n, c)| c == '_' || c.is_ascii_lowercase() || (n > 0 && c.is_ascii_digit()));
    if word && !YAML_WORDS.contains(&key) {
        return key.to_string();
    }

    quote(key)
}
