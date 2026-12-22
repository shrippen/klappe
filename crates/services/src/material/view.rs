//! What the window shows of the material (D-68): the sources, the filters and the recordings of
//! the source in view, with the words in the surface's language and times, lengths and
//! counts as text. The surface only shows it.
//!
//! ```text
//! sources ──► one source's catalogue ──► recordings (start, role, slate, files, suggestions)
//!                                   └──► filters (all, by day, by scene, not assigned, reject,
//!                                                  suggestions), each with its recordings' ids
//! ```

use std::collections::{BTreeMap, HashMap};

use jiff::tz::{Offset, TimeZone};
use jiff::Timestamp;
use klappe_material::{Catalog, FileInfo, Part, Proposal, RoleList};
use klappe_model::Project;
use klappe_store::MoveLog;
use serde::Serialize;

use super::arrange::undo_id;
use super::arrange_view::undo_text;
use super::rows::{self, RecordingRow, SourceRow, SuggestionRow};
use super::text;
use crate::catalog::Language;

/// `2026-05-01 10:00`: the camera's own clock.
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M";
/// `2026-05-01`: a shooting day.
pub(super) const DAY_FORMAT: &str = "%Y-%m-%d";
const SECONDS_PER_MINUTE: u64 = 60;
const MINUTES_PER_HOUR: u64 = 60;
const FRAME_RATE_DECIMALS: usize = 3;
/// The id of the role that sorts a recording out.
const REJECT_ROLE: &str = "reject";
/// Between the counts of a source.
const COUNT_SEPARATOR: &str = " · ";

const KEY_ALL: &str = "all";
const KEY_UNASSIGNED: &str = "unassigned";
const KEY_REJECT: &str = "reject";
const KEY_SUGGESTIONS: &str = "suggestions";
const KEY_DAY: &str = "day:";
const KEY_SCENE: &str = "scene:";

/// A scene of the project to assign recordings to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaterialScene {
    pub id: String,
    pub number: String,
    /// Shown number and heading.
    pub label: String,
    /// The number as shown; `number` names folders.
    #[serde(skip)]
    pub(super) shown: String,
    pub shots: Vec<MaterialChoice>,
}

/// An id with its name, for a box.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaterialChoice {
    pub id: String,
    pub label: String,
}

/// A source in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialSource {
    pub id: String,
    pub name: String,
    /// The folder on this machine; `None` is "not on this machine".
    pub path: Option<String>,
    /// The counts in words, `Recordings: 12 · Missing: 2`.
    pub counts: String,
}

/// How the filters group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterGroup {
    All,
    Day,
    Scene,
    State,
}

/// A row of the filter tree and the recordings it lets through.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaterialFilter {
    pub key: String,
    pub group: FilterGroup,
    pub label: String,
    pub count: usize,
    /// The recordings in the order of the table.
    pub ids: Vec<String>,
}

/// One file of a recording, as the right-hand side lists it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialFile {
    /// Relative to the source folder; the key of "forget".
    pub path: String,
    pub name: String,
    pub part: String,
    pub camera: String,
    pub frame_rate: String,
    pub length: String,
    pub colour_profile: String,
    pub missing: bool,
}

/// What Klappe guesses, in words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaterialSuggestion {
    pub key: String,
    pub text: String,
    pub reason: String,
}

/// One recording of the table.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialRecording {
    pub id: String,
    /// The original's file name.
    pub name: String,
    /// When it was recorded, by the camera's clock; empty when unknown.
    pub start: String,
    /// The shooting day: the assigned one, else the day it was recorded; `YYYY-MM-DD`.
    pub day: Option<String>,
    pub role: Option<String>,
    pub role_name: String,
    pub scene: Option<String>,
    pub scene_number: String,
    pub shot: Option<String>,
    pub shot_number: String,
    pub take: Option<u32>,
    pub length: String,
    pub file_count: usize,
    /// A file of it is gone.
    pub missing: bool,
    /// The recording this one witnesses, and its name.
    pub witness_of: Option<String>,
    pub witness: String,
    pub files: Vec<MaterialFile>,
    pub suggestions: Vec<MaterialSuggestion>,
}

/// The material window's data for the source in view.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MaterialView {
    /// The source in view; empty when there is none.
    pub current: String,
    pub sources: Vec<MaterialSource>,
    pub filters: Vec<MaterialFilter>,
    pub recordings: Vec<MaterialRecording>,
    pub roles: Vec<MaterialChoice>,
    pub scenes: Vec<MaterialScene>,
    /// The last sorting of the source, which can be undone; empty when there is none.
    pub undo: String,
    /// Names that sorting, for `undo_sort`.
    pub undo_id: String,
}

/// `12 INT. SAAL - TAG`, as the box of the assignment names a scene.
pub(super) fn scene_label(number: &str, heading: &str) -> String {
    format!("{number} {heading}").trim().to_string()
}

/// The scenes of a project with their shots, for the boxes of the assignment.
pub(super) fn scenes_of(project: &Project) -> Vec<MaterialScene> {
    project
        .scenes
        .iter()
        .map(|scene| MaterialScene {
            id: scene.id.clone(),
            number: scene.number.clone(),
            label: scene_label(&scene.number, &scene.heading),
            shown: scene.number.clone(),
            shots: scene
                .plans
                .iter()
                .flat_map(|plan| &plan.shots)
                .map(|shot| MaterialChoice {
                    id: shot.id.clone(),
                    label: shot.number.clone(),
                })
                .collect(),
        })
        .collect()
}

/// What `build` needs besides the catalogue.
pub(super) struct Context<'a> {
    pub(super) language: Language,
    pub(super) roles: &'a RoleList,
    pub(super) scenes: &'a [MaterialScene],
}

/// The view of the source `current` (a catalogue) among `sources`.
pub(super) fn build(
    context: &Context,
    sources: &[SourceRow],
    current: Option<&Catalog>,
    last_sort: Option<&MoveLog>,
) -> MaterialView {
    let language = context.language;
    let recordings = match current {
        Some(catalog) => recordings(context, catalog),
        None => Vec::new(),
    };
    let filters = filters(context, &recordings);

    MaterialView {
        current: current.map(|c| c.source.id.clone()).unwrap_or_default(),
        sources: sources.iter().map(|row| source(language, row)).collect(),
        filters,
        recordings,
        roles: context
            .roles
            .roles
            .iter()
            .map(|role| MaterialChoice {
                id: role.id.clone(),
                label: text::role_name(language, role),
            })
            .collect(),
        scenes: context.scenes.to_vec(),
        undo: last_sort.map_or_else(String::new, |log| undo_text(language, log)),
        undo_id: last_sort.map_or_else(String::new, undo_id),
    }
}

fn source(language: Language, row: &SourceRow) -> MaterialSource {
    let count = |key: &str, n: usize| language.text(key).replace("{n}", &n.to_string());
    let mut counts = vec![count("material.count.recordings", row.recordings)];
    if row.missing > 0 {
        counts.push(count("material.count.missing", row.missing));
    }
    if row.suggestions > 0 {
        counts.push(count("material.count.suggestions", row.suggestions));
    }

    MaterialSource {
        id: row.id.clone(),
        name: row.name.clone(),
        path: row.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
        counts: counts.join(COUNT_SEPARATOR),
    }
}

/// The recordings by the time they were recorded, those without a time last.
fn recordings(context: &Context, catalog: &Catalog) -> Vec<MaterialRecording> {
    let rows = rows::recordings(catalog, context.roles);
    let names: HashMap<&str, String> = rows
        .iter()
        .map(|row| {
            // The original names it; a recording without one, its first file.
            let named = row
                .files
                .iter()
                .find(|file| file.part == Part::Original)
                .or(row.files.first());
            (
                row.id.as_str(),
                file_name(named.map_or("", |f| f.path.as_str())),
            )
        })
        .collect();
    let mut found: Vec<(Option<Timestamp>, MaterialRecording)> = rows
        .iter()
        .map(|row| recording(context, catalog, row, &names))
        .collect();
    found.sort_by_key(|(at, _)| (at.is_none(), *at));

    found.into_iter().map(|(_, card)| card).collect()
}

fn recording(
    context: &Context,
    catalog: &Catalog,
    row: &RecordingRow,
    names: &HashMap<&str, String>,
) -> (Option<Timestamp>, MaterialRecording) {
    let language = context.language;
    let metas: Vec<Option<&FileInfo>> = row
        .files
        .iter()
        .map(|file| catalog.files.iter().find(|info| info.path == file.path))
        .collect();
    let parts = row.files.iter().map(|file| file.part);
    let started = recorded_at(
        parts
            .zip(&metas)
            .filter_map(|(part, info)| Some((part, (*info)?))),
    );
    let role = row
        .role
        .as_ref()
        .and_then(|id| context.roles.roles.iter().find(|r| &r.id == id));
    let scene = row
        .assigned
        .scene
        .as_ref()
        .and_then(|id| context.scenes.iter().find(|s| &s.id == id));
    let shot = row.assigned.shot.as_ref().and_then(|id| {
        scene
            .iter()
            .flat_map(|s| &s.shots)
            .find(|shot| &shot.id == id)
    });
    let witness = row
        .witness_of
        .as_deref()
        .and_then(|id| names.get(id).cloned())
        .unwrap_or_default();

    let card = MaterialRecording {
        id: row.id.clone(),
        name: names.get(row.id.as_str()).cloned().unwrap_or_default(),
        start: started.map_or_else(String::new, |(at, offset)| clock(at, offset, TIME_FORMAT)),
        day: row
            .assigned
            .day
            .clone()
            .or_else(|| started.map(|(at, offset)| clock(at, offset, DAY_FORMAT))),
        role: row.role.clone(),
        role_name: role.map_or_else(String::new, |r| text::role_name(language, r)),
        scene: row.assigned.scene.clone(),
        scene_number: scene.map_or_else(String::new, |s| s.shown.clone()),
        shot: row.assigned.shot.clone(),
        shot_number: shot.map_or_else(String::new, |s| s.label.clone()),
        take: row.assigned.take,
        length: length_text(total_length_s(row, &metas)),
        file_count: row.files.len(),
        missing: row.files.iter().any(|f| f.missing),
        witness_of: row.witness_of.clone(),
        witness,
        files: row
            .files
            .iter()
            .zip(&metas)
            .map(|(file, info)| file_card(language, file, *info))
            .collect(),
        suggestions: row
            .suggestions
            .iter()
            .map(|s| suggestion(context, s, names))
            .collect(),
    };

    (started.map(|(at, _)| at), card)
}

/// When a recording began: the time of the first of its files that has one, with the camera's
/// offset. A proxy or sidecar is asked last: it can be made days later.
pub(super) fn recorded_at<'a>(
    files: impl Iterator<Item = (Part, &'a FileInfo)>,
) -> Option<(Timestamp, Option<i32>)> {
    let mut files: Vec<_> = files.collect();
    files.sort_by_key(|(part, _)| matches!(part, Part::Proxy | Part::Sidecar));

    files
        .iter()
        .find_map(|(_, info)| info.meta.created.map(|at| (at, info.meta.created_offset_s)))
}

fn file_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

fn file_card(language: Language, file: &rows::FileRow, info: Option<&FileInfo>) -> MaterialFile {
    let meta = info.map(|i| &i.meta);

    MaterialFile {
        path: file.path.clone(),
        name: file_name(&file.path),
        part: text::part_text(language, file.part),
        camera: meta
            .and_then(|m| m.camera.as_ref())
            .map(|c| format!("{} {}", c.make, c.model))
            .unwrap_or_default(),
        frame_rate: meta
            .and_then(|m| m.frame_rate)
            .map_or_else(String::new, |rate| frame_rate_text(language, rate)),
        length: length_text(meta.and_then(|m| m.duration_s)),
        colour_profile: meta
            .and_then(|m| m.colour_profile.clone())
            .unwrap_or_default(),
        missing: file.missing,
    }
}

fn suggestion(
    context: &Context,
    found: &SuggestionRow,
    names: &HashMap<&str, String>,
) -> MaterialSuggestion {
    let language = context.language;
    let text = match &found.proposal {
        Proposal::Role(id) => {
            let name = context
                .roles
                .roles
                .iter()
                .find(|r| &r.id == id)
                .map_or_else(|| id.clone(), |r| text::role_name(language, r));
            language
                .text("material.proposal.role")
                .replace("{role}", &name)
        }
        Proposal::Slate { scene, shot, take } => language
            .text("material.proposal.slate")
            .replace("{scene}", scene)
            .replace("{shot}", shot)
            .replace("{take}", &take.to_string()),
        Proposal::WitnessOf(id) => language
            .text("material.proposal.witness")
            .replace("{recording}", names.get(id.as_str()).unwrap_or(id)),
    };

    MaterialSuggestion {
        key: found.key.clone(),
        text,
        reason: text::reason_text(language, &found.reason),
    }
}

/// The original's length; of a recording in chapters, the chapters' together.
fn total_length_s(row: &RecordingRow, metas: &[Option<&FileInfo>]) -> Option<f64> {
    let length = |wanted: fn(Part) -> bool| -> Option<f64> {
        let found: Vec<f64> = row
            .files
            .iter()
            .zip(metas)
            .filter(|(file, _)| wanted(file.part))
            .filter_map(|(_, info)| info.and_then(|i| i.meta.duration_s))
            .collect();

        (!found.is_empty()).then(|| found.iter().sum())
    };

    length(|part| matches!(part, Part::Piece(_)))
        .or_else(|| length(|part| part == Part::Original))
        .or_else(|| length(|_| true))
}

/// `1:05` or `1:02:03`; empty when unknown.
fn length_text(seconds: Option<f64>) -> String {
    let Some(seconds) = seconds.filter(|s| s.is_finite() && *s >= 0.0) else {
        return String::new();
    };
    let whole = seconds.round() as u64;
    let (minutes, secs) = (whole / SECONDS_PER_MINUTE, whole % SECONDS_PER_MINUTE);
    let (hours, minutes) = (minutes / MINUTES_PER_HOUR, minutes % MINUTES_PER_HOUR);

    match hours {
        0 => format!("{minutes}:{secs:02}"),
        _ => format!("{hours}:{minutes:02}:{secs:02}"),
    }
}

/// `25` or `23,976`, in the language's decimal separator, with the unit.
fn frame_rate_text(language: Language, rate: f64) -> String {
    let number = format!("{rate:.FRAME_RATE_DECIMALS$}");
    let number = number.trim_end_matches('0').trim_end_matches('.');

    language.text("material.frameRate").replace(
        "{rate}",
        &number.replace('.', &language.text("unit.decimal")),
    )
}

/// `at` as the camera's clock showed it (UTC when it gave no offset).
pub(super) fn clock(at: Timestamp, offset_s: Option<i32>, format: &str) -> String {
    let zone = Offset::from_seconds(offset_s.unwrap_or(0)).map_or(TimeZone::UTC, TimeZone::fixed);

    at.to_zoned(zone).strftime(format).to_string()
}

/// What a filter of the states lets through.
type Keep = fn(&MaterialRecording) -> bool;

/// The filter tree: all, the days and the scenes with material, then the states.
fn filters(context: &Context, recordings: &[MaterialRecording]) -> Vec<MaterialFilter> {
    let language = context.language;
    let ids = |keep: &dyn Fn(&MaterialRecording) -> bool| -> Vec<String> {
        recordings
            .iter()
            .filter(|r| keep(r))
            .map(|r| r.id.clone())
            .collect()
    };
    let entry = |key: String, group: FilterGroup, label: String, ids: Vec<String>| MaterialFilter {
        key,
        group,
        label,
        count: ids.len(),
        ids,
    };
    let mut found = vec![entry(
        KEY_ALL.to_string(),
        FilterGroup::All,
        language.text("material.filter.all"),
        ids(&|_| true),
    )];

    let mut days: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for card in recordings {
        if let Some(day) = &card.day {
            days.entry(day.clone()).or_default().push(card.id.clone());
        }
    }
    for (day, ids) in days {
        found.push(entry(format!("{KEY_DAY}{day}"), FilterGroup::Day, day, ids));
    }

    for scene in context.scenes {
        let of_scene = ids(&|r| r.scene.as_deref() == Some(scene.id.as_str()));
        if of_scene.is_empty() {
            continue;
        }
        found.push(entry(
            format!("{KEY_SCENE}{}", scene.id),
            FilterGroup::Scene,
            scene.label.clone(),
            of_scene,
        ));
    }

    let states: [(&str, &str, Keep); 3] = [
        (KEY_UNASSIGNED, "material.filter.unassigned", |r| {
            r.scene.is_none() && r.role.as_deref() != Some(REJECT_ROLE)
        }),
        (KEY_REJECT, "material.filter.reject", |r| {
            r.role.as_deref() == Some(REJECT_ROLE)
        }),
        (KEY_SUGGESTIONS, "material.filter.suggestions", |r| {
            !r.suggestions.is_empty()
        }),
    ];
    for (key, label, keep) in states {
        found.push(entry(
            key.to_string(),
            FilterGroup::State,
            language.text(label),
            ids(&keep),
        ));
    }

    found
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn a_length_is_minutes_and_seconds_and_hours_when_long() {
        assert_eq!(length_text(Some(65.2)), "1:05");
        assert_eq!(length_text(Some(3723.0)), "1:02:03");
        assert_eq!(length_text(None), "");
        assert_eq!(length_text(Some(f64::NAN)), "");
    }

    #[test]
    fn a_frame_rate_drops_trailing_zeros() {
        assert_eq!(frame_rate_text(Language::English, 25.0), "25 fps");
        assert_eq!(frame_rate_text(Language::German, 23.976), "23,976 fps");
    }

    #[test]
    fn the_clock_is_the_cameras() {
        let at: Timestamp = "2026-05-01T08:00:00Z".parse().unwrap();

        assert_eq!(clock(at, Some(7200), TIME_FORMAT), "2026-05-01 10:00");
        assert_eq!(clock(at, None, TIME_FORMAT), "2026-05-01 08:00");
        assert_eq!(clock(at, None, DAY_FORMAT), "2026-05-01");
    }
}
