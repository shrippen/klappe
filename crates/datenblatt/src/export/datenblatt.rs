//! `datenblatt.json` (6.3) and `takes.csv` of a day.

use std::collections::{BTreeMap, HashMap};

use jiff::civil::Date;
use jiff::Timestamp;
use klappe_unterwegs::{Entity, Stamp};
use serde::Serialize;
use serde_json::to_string_pretty;
use uuid::Uuid;

use super::take_yaml::{cell, group_unit, unit_key};
use crate::error::VfxError;
use crate::model::{MediaKind, Optics, Settings, Sheet, Slate, EXPORT_SCHEMA};
use crate::template::{Field, FieldId, Kind, Label, Level, Template, Values};
use crate::value::Value;

const CSV_FIXED: [&str; 6] = ["bild", "einstellung", "take", "shot", "uhrzeit", "splat"];

/// The values of an entity as plain field id to value; cleared ones are left out.
type Plain = BTreeMap<FieldId, Value>;

fn plain(sheet: &Sheet, level: Level, values: &Values) -> Plain {
    sheet
        .template
        .of_level(level)
        .into_iter()
        .filter_map(|f| Some((f.id.clone(), sheet.read(f, values)?.clone())))
        .collect()
}

/// A field as the pipeline needs it: no marks. `enabled` is what the export honours, so a
/// field off by a key clash reads as off.
#[derive(Serialize)]
struct PlainField<'a> {
    id: &'a FieldId,
    level: Level,
    label: &'a Label,
    kind: &'a Kind,
    order: u32,
    enabled: bool,
    carry: bool,
    required: bool,
    condition: Option<&'a FieldId>,
    export_key: &'a str,
}

#[derive(Serialize)]
struct PlainDay<'a> {
    id: Uuid,
    name: &'a str,
    date: Date,
    values: Plain,
}

#[derive(Serialize)]
struct PlainTake<'a> {
    id: Uuid,
    day_id: Uuid,
    slate: &'a Slate,
    time: Stamp,
    values: Plain,
}

#[derive(Serialize)]
struct PlainSetup<'a> {
    id: Uuid,
    day_id: Uuid,
    picture: &'a str,
    setup: &'a str,
    values: Plain,
}

#[derive(Serialize)]
struct PlainSplat<'a> {
    id: Uuid,
    day_id: Uuid,
    number: u32,
    room: &'a str,
    light: &'a str,
    time: Option<Stamp>,
    values: Plain,
}

#[derive(Serialize)]
struct PlainLens<'a> {
    id: Uuid,
    name: &'a str,
    focal_mm: Option<f64>,
    optics: Optics,
    squeeze: Option<f64>,
}

#[derive(Serialize)]
struct PlainFilter<'a> {
    id: Uuid,
    name: &'a str,
    strengths: &'a [String],
}

/// A photo or voice note of a take or splat. `file` is its path in the ZIP, none when the
/// export had no bytes for it.
#[derive(Serialize)]
struct PlainMedia<'a> {
    id: Uuid,
    owner: Uuid,
    kind: MediaKind,
    /// When it was made, UTC.
    time: Option<String>,
    file: Option<&'a str>,
}

/// The ZIP path of each medium that has a file in it, by the medium's id.
pub(super) type MediaFiles = HashMap<Uuid, String>;

/// What belongs to a day: itself, its takes, splats and answers, the lenses and filters they use, and
/// project, settings and template. Not a `Sheet`: a backup reader does not load it (6.3).
#[derive(Serialize)]
struct Datenblatt<'a> {
    schema: u32,
    project: &'a str,
    settings: &'a Settings,
    template: Vec<PlainField<'a>>,
    lenses: Vec<PlainLens<'a>>,
    filters: Vec<PlainFilter<'a>>,
    days: Vec<PlainDay<'a>>,
    takes: Vec<PlainTake<'a>>,
    splats: Vec<PlainSplat<'a>>,
    setups: Vec<PlainSetup<'a>>,
    media: Vec<PlainMedia<'a>>,
}

fn plain_template(template: &Template) -> Vec<PlainField<'_>> {
    let off = template.effective_off();

    template
        .fields
        .iter()
        .filter(|f| f.deleted.v.is_none())
        .map(|f| PlainField {
            id: &f.id,
            level: f.level,
            label: &f.label,
            kind: &f.kind,
            order: f.order,
            enabled: f.enabled && !off.contains(&f.id),
            carry: f.carry,
            required: f.required,
            condition: template.condition_of(f),
            export_key: &f.export_key,
        })
        .collect()
}

/// The values of a day's entities: the day, takes, splats and setup answers.
type ValueLists<'a> = [Vec<&'a Values>; 4];

impl Sheet {
    /// The lenses that are not deleted and that a value names.
    fn used_lenses(&self, lists: &ValueLists) -> Vec<PlainLens<'_>> {
        let used = |id: Uuid| {
            let wanted = Value::Lens(id);
            lists
                .iter()
                .flatten()
                .any(|v| v.values().any(|x| x == &wanted))
        };

        self.lenses
            .iter()
            .filter(|l| !l.is_deleted() && used(l.id))
            .map(|l| PlainLens {
                id: l.id,
                name: &l.spec.v.name,
                focal_mm: l.spec.v.focal_mm,
                optics: l.spec.v.optics,
                squeeze: l.spec.v.squeeze,
            })
            .collect()
    }

    /// The filters a value names; a deleted one too: the values keep naming it (LF-63).
    fn used_filters(&self, lists: &ValueLists) -> Vec<PlainFilter<'_>> {
        let used = |id: Uuid| {
            lists.iter().flatten().any(|v| {
                v.values()
                    .any(|x| matches!(x, Value::Filters(l) if l.iter().any(|u| u.filter == id)))
            })
        };

        self.filters
            .iter()
            .filter(|f| used(f.id))
            .map(|f| PlainFilter {
                id: f.id,
                name: &f.spec.v.name,
                strengths: &f.spec.v.strengths,
            })
            .collect()
    }

    /// The living media of the owners, in the order of the owners.
    fn plain_media<'a>(
        &'a self,
        owners: impl Iterator<Item = Uuid>,
        files: &'a MediaFiles,
    ) -> Vec<PlainMedia<'a>> {
        owners
            .flat_map(|owner| self.media_of(owner))
            .map(|m| PlainMedia {
                id: m.id,
                owner: m.owner,
                kind: m.kind,
                time: Timestamp::from_second(m.born.secs())
                    .ok()
                    .map(|t| t.to_string()),
                file: files.get(&m.id).map(String::as_str),
            })
            .collect()
    }

    fn of_day<'a>(
        &'a self,
        project: &'a str,
        day_id: Uuid,
        files: &'a MediaFiles,
    ) -> Result<Datenblatt<'a>, VfxError> {
        let day = self.day(day_id)?;
        let takes: Vec<_> = self.takes_of(day_id).collect();
        let splats: Vec<_> = self.splats_of(day_id).collect();
        let mut setups: Vec<_> = self.setups.iter().filter(|s| s.day_id == day_id).collect();
        setups.sort_by_key(|s| (s.born, s.id));

        let lists: ValueLists = [
            vec![&day.values],
            takes.iter().map(|t| &t.values).collect(),
            splats.iter().map(|s| &s.values).collect(),
            setups.iter().map(|s| &s.values).collect(),
        ];
        Ok(Datenblatt {
            schema: EXPORT_SCHEMA,
            project,
            settings: &self.settings.v,
            template: plain_template(&self.template),
            lenses: self.used_lenses(&lists),
            filters: self.used_filters(&lists),
            days: vec![PlainDay {
                id: day.id,
                name: &day.name.v,
                date: day.date.v,
                values: plain(self, Level::Day, &day.values),
            }],
            takes: takes
                .iter()
                .map(|t| PlainTake {
                    id: t.id,
                    day_id: t.day_id,
                    slate: &t.slate.v,
                    time: t.time.v,
                    values: plain(self, Level::Take, &t.values),
                })
                .collect(),
            splats: splats
                .iter()
                .map(|s| PlainSplat {
                    id: s.id,
                    day_id: s.day_id,
                    number: s.number,
                    room: &s.room.v,
                    light: &s.light.v,
                    time: s.time.v,
                    values: plain(self, Level::Splat, &s.values),
                })
                .collect(),
            setups: setups
                .iter()
                .map(|s| PlainSetup {
                    id: s.id,
                    day_id: s.day_id,
                    picture: &s.picture,
                    setup: &s.setup,
                    values: plain(self, Level::NewSetup, &s.values),
                })
                .collect(),
            media: self.plain_media(
                takes
                    .iter()
                    .map(|t| t.id)
                    .chain(splats.iter().map(|s| s.id)),
                files,
            ),
        })
    }
}

/// All entities of a day with ids, timestamps and values, plus the template, without
/// change marks and the list of the deleted (6.3). `media` lists the living media of its
/// takes and splats; `files` has the ZIP path of each one whose file is in the ZIP, the
/// others read `file: null`.
pub(super) fn day_json_with(
    project: &str,
    sheet: &Sheet,
    day_id: Uuid,
    files: &MediaFiles,
) -> Result<String, VfxError> {
    Ok(to_string_pretty(&sheet.of_day(project, day_id, files)?)?)
}

/// `day_json_with` for a day whose media have no files.
pub fn day_json(project: &str, sheet: &Sheet, day_id: Uuid) -> Result<String, VfxError> {
    day_json_with(project, sheet, day_id, &MediaFiles::new())
}

/// One take per row after a header line: the slate, shot, time and splat, then one column
/// per enabled take field, one per unit of a group of distances (`fokus.einheit`), and one
/// per enabled new-setup field (from the take's setup answers), headed by its export key.
/// Takes in sheet order.
pub fn takes_csv(sheet: &Sheet, day_id: Uuid) -> Result<String, VfxError> {
    sheet.day(day_id)?;
    let (fields, setup_fields) = (
        sheet.template.active(Level::Take),
        sheet.template.active(Level::NewSetup),
    );
    // The first distance of each group stands for its unit.
    let mut grouped: Vec<&Field> = Vec::new();
    for f in fields.iter().filter(|f| f.kind == Kind::Distance) {
        if !grouped.iter().any(|g| unit_key(g) == unit_key(f)) {
            grouped.push(f);
        }
    }

    let mut header: Vec<String> = CSV_FIXED.iter().map(|h| h.to_string()).collect();
    header.extend(fields.iter().map(|f| f.export_key.clone()));
    header.extend(grouped.iter().map(|f| unit_key(f)));
    header.extend(setup_fields.iter().map(|f| f.export_key.clone()));
    let mut out = header.join(",");
    out.push('\n');

    for take in sheet.takes_of(day_id) {
        let empty = Values::new();
        let setup = sheet.answers_of(take);
        let answers = setup.map_or(&empty, |s| &s.values);
        let shot = setup
            .and_then(|s| s.shot.v.as_ref())
            .map(|s| s.number.clone());
        let splat = sheet.take_splat(take).map(|s| s.label());
        let mut row = vec![
            take.slate.v.picture.clone(),
            take.slate.v.setup.clone(),
            take.slate.v.take.to_string(),
            shot.unwrap_or_default(),
            take.time.v.to_string(),
            splat.unwrap_or_default(),
        ];
        row.extend(fields.iter().map(|f| cell(sheet, f, &take.values)));
        let units = grouped.iter().map(|f| group_unit(sheet, f, &take.values));
        row.extend(units.map(|u| u.name().to_string()));
        row.extend(setup_fields.iter().map(|f| cell(sheet, f, answers)));
        let cells: Vec<String> = row.iter().map(|c| quote(c)).collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }

    Ok(out)
}

/// RFC 4180: a cell with a comma, quote or line break is quoted, quotes doubled.
fn quote(cell: &str) -> String {
    if !cell.contains([',', '"', '\n', '\r']) {
        return cell.to_string();
    }

    format!("\"{}\"", cell.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_follows_rfc_4180() {
        assert_eq!(quote("plain"), "plain");
        assert_eq!(quote("a,b"), "\"a,b\"");
        assert_eq!(quote("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(quote("two\nlines"), "\"two\nlines\"");
    }
}
