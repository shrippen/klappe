//! The views of the set data: per shot, per day, and the configuration.

use std::collections::BTreeMap;

use klappe_datenblatt::{read_as_one, Label, Level, Sheet, Take, TrashKind, TrashName};

use super::problem::SetProblem;
use super::read::zero_now;
use super::suggest::{answered, HDRI_POINT};
use super::SetData;
use crate::catalog::Language;
use crate::error::ServiceError;
use crate::error_text::error_text;
use crate::views::{
    SetConfig, SetDay, SetFault, SetField, SetFilter, SetGone, SetLens, SetShot, SetView,
};

const LEVEL_PREFIX: &str = "vfx.level.";
const OPTICS_PREFIX: &str = "vfx.optics.";
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M";

/// What the files held when they were read: the data sheet and the files that could not be
/// read. Kept by the caller, so a plan edit shows the suggestions without reading again.
#[derive(Debug)]
pub struct SetKept {
    found: Result<(Option<Sheet>, Vec<SetProblem>), ServiceError>,
}

impl SetData {
    /// Reads the files: the one read behind `view_of` and `config_of`.
    pub fn read(&self) -> SetKept {
        let found = self
            .load()
            .map(|loaded| (read_as_one(&loaded.merged()), loaded.faults()));

        SetKept { found }
    }

    /// The names of the shooting days by their date (`YYYY-MM-DD`); files that cannot be read
    /// are left out. Of two days on one date the first names it.
    pub(crate) fn day_names(&self) -> BTreeMap<String, String> {
        let Ok((Some(sheet), _)) = self.read().found else {
            return BTreeMap::new();
        };

        let mut names = BTreeMap::new();
        for day in sheet.live_days() {
            names
                .entry(day.date.v.to_string())
                .or_insert_with(|| day.name.v.clone());
        }
        names
    }

    /// What the set recorded, read afresh. Never fails: a file that cannot be read is a
    /// fault in the view, the rest is shown.
    pub fn view(&self, language: Language) -> SetView {
        self.view_of(&self.read(), language)
    }

    /// The template, lenses and filters as Klappe sets them, read afresh.
    pub fn config(&self, language: Language) -> SetConfig {
        self.config_of(&self.read(), language)
    }

    /// The view of what `kept` holds, matched against the plan as it is now.
    pub fn view_of(&self, kept: &SetKept, language: Language) -> SetView {
        let (sheet, faults) = match faulted(&kept.found, language) {
            Ok(found) => found,
            Err(fault) => {
                return SetView {
                    faults: vec![fault],
                    ..SetView::default()
                }
            }
        };
        let Some(sheet) = sheet else {
            return SetView {
                faults,
                ..SetView::default()
            };
        };

        SetView {
            present: true,
            shots: shots(sheet),
            days: days(sheet),
            suggestions: self.suggested(sheet, language),
            faults,
        }
    }

    /// The template, lenses and filters as Klappe sets them. Without a data sheet the
    /// standard template shows, as a first edit would make it.
    pub fn config_of(&self, kept: &SetKept, language: Language) -> SetConfig {
        let (sheet, faults) = match faulted(&kept.found, language) {
            Ok(found) => found,
            Err(fault) => {
                return SetConfig {
                    faults: vec![fault],
                    ..SetConfig::default()
                }
            }
        };
        let present = sheet.is_some();
        let standard;
        let sheet = match sheet {
            Some(sheet) => sheet,
            None => {
                standard = Sheet::new(zero_now());
                &standard
            }
        };

        SetConfig {
            present,
            fields: fields(sheet, language),
            lenses: lenses(sheet),
            filters: sheet
                .live_filters()
                .into_iter()
                .map(|f| SetFilter {
                    id: f.id.to_string(),
                    name: f.spec.v.name.clone(),
                    strengths: f.spec.v.strengths.clone(),
                })
                .collect(),
            gone: gone(sheet),
            faults,
        }
    }
}

/// The data sheet and the files that could not be read, worded.
fn faulted(
    found: &Result<(Option<Sheet>, Vec<SetProblem>), ServiceError>,
    language: Language,
) -> Result<(Option<&Sheet>, Vec<SetFault>), SetFault> {
    let (sheet, problems) = found.as_ref().map_err(|e| SetFault {
        device: String::new(),
        text: error_text(language, e),
    })?;
    let faults = problems
        .iter()
        .map(|p| SetFault {
            device: p.device().to_string(),
            text: p.text(language),
        })
        .collect();

    Ok((sheet.as_ref(), faults))
}

/// What one shot has so far.
#[derive(Default)]
struct Acc {
    takes: Vec<Take>,
    days: Vec<uuid::Uuid>,
}

/// The shots the set data links to (LF-73), by the plan's shot id.
fn shots(sheet: &Sheet) -> Vec<SetShot> {
    let mut by_shot: BTreeMap<String, Acc> = BTreeMap::new();
    for day in sheet.live_days() {
        for take in sheet.takes_of(day.id) {
            let Some(shot) = sheet.answers_of(take).and_then(|a| a.shot.v.as_ref()) else {
                continue;
            };
            let Some(id) = &shot.id else {
                continue;
            };
            let acc = by_shot.entry(id.clone()).or_default();
            acc.takes.push(take.clone());
            if !acc.days.contains(&day.id) {
                acc.days.push(day.id);
            }
        }
    }

    // A setup answered for a shot that has no take yet still says `hdri`.
    let live: Vec<_> = sheet.live_days().iter().map(|d| d.id).collect();
    for setup in sheet.setups.iter().filter(|s| live.contains(&s.day_id)) {
        if let Some(id) = setup.shot.v.as_ref().and_then(|r| r.id.clone()) {
            by_shot.entry(id).or_default();
        }
    }

    by_shot
        .into_iter()
        .map(|(id, acc)| one_shot(sheet, id, &acc))
        .collect()
}

fn one_shot(sheet: &Sheet, id: String, acc: &Acc) -> SetShot {
    let newest = acc
        .takes
        .iter()
        .max_by_key(|t| (t.time.v.timestamp(), t.born, t.id));
    let mut splats: Vec<_> = acc
        .takes
        .iter()
        .filter_map(|t| sheet.take_splat(t))
        .map(|s| (s.number, s.label()))
        .collect();
    splats.sort();
    splats.dedup();

    SetShot {
        hdri: answered(sheet, &id, HDRI_POINT),
        takes: acc.takes.len(),
        days: acc.days.len(),
        last_slate: newest.map(|t| slate(&t.slate.v)).unwrap_or_default(),
        last_time: newest.map(|t| stamp(&t.time.v)).unwrap_or_default(),
        splats: splats.into_iter().map(|(_, label)| label).collect(),
        shot_id: id,
    }
}

fn slate(slate: &klappe_datenblatt::Slate) -> String {
    format!("{}/{} T{}", slate.picture, slate.setup, slate.take)
}

fn stamp(stamp: &klappe_datenblatt::Stamp) -> String {
    stamp.local().strftime(TIME_FORMAT).to_string()
}

fn days(sheet: &Sheet) -> Vec<SetDay> {
    sheet
        .live_days()
        .into_iter()
        .map(|day| SetDay {
            id: day.id.to_string(),
            name: day.name.v.clone(),
            date: day.date.v.to_string(),
            takes: sheet.takes_of(day.id).count(),
            splats: sheet.splats_of(day.id).count(),
            open_points: sheet.open(day.id).map_or(0, |open| open.len()),
        })
        .collect()
}

fn label(language: Language, label: &Label) -> String {
    match label {
        Label::Key(key) => language.text(key),
        Label::Text(text) => text.clone(),
    }
}

fn fields(sheet: &Sheet, language: Language) -> Vec<SetField> {
    Level::ALL
        .iter()
        .flat_map(|level| sheet.template.of_level(*level))
        .map(|f| SetField {
            id: f.id.0.clone(),
            level: f.level.key().trim_start_matches(LEVEL_PREFIX).to_string(),
            label: label(language, &f.label),
            kind: f.kind.name().to_string(),
            kind_text: language.text(f.kind.key()),
            enabled: f.enabled,
            required: f.required,
            carry: f.carry,
            export_key: f.export_key.clone(),
            suggestions: f.suggestions.clone(),
            own: f.id.is_user(),
        })
        .collect()
}

fn lenses(sheet: &Sheet) -> Vec<SetLens> {
    sheet
        .live_lenses()
        .into_iter()
        .map(|l| SetLens {
            id: l.id.to_string(),
            name: l.spec.v.name.clone(),
            focal_mm: l.spec.v.focal_mm,
            optics: l
                .spec
                .v
                .optics
                .key()
                .trim_start_matches(OPTICS_PREFIX)
                .to_string(),
            squeeze: l.spec.v.squeeze,
        })
        .collect()
}

/// The deleted fields, lenses and filters, which can come back.
fn gone(sheet: &Sheet) -> Vec<SetGone> {
    sheet
        .trash()
        .into_iter()
        .filter_map(|entry| {
            let kind = match entry.kind {
                TrashKind::Field => "field",
                TrashKind::Lens => "lens",
                TrashKind::Filter => "filter",
                _ => return None,
            };
            let TrashName::Text(name) = entry.label else {
                return None;
            };

            Some(SetGone {
                kind: kind.to_string(),
                key: entry.key,
                name,
            })
        })
        .collect()
}
