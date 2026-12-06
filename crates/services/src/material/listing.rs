//! The material as one YAML document for other programs (`klappe-cli material`, read by
//! Klecks): every source with its recordings, the project's characters. Read-only; keys are
//! absent rather than null when unknown.

use std::collections::HashMap;
use std::path::PathBuf;

use jiff::tz::Offset;
use jiff::Timestamp;
use klappe_material::{Catalog, FileInfo, MaterialError, Part, Recording, RoleList};
use klappe_model::Project;
use serde::Serialize;

use super::CatalogueFault;
use crate::error::ServiceError;

/// The schema of the listing.
const LISTING_SCHEMA: u32 = 1;
/// `2026-12-06T01:23:45Z`: the time of the listing, in UTC, to the second.
const GENERATED_FORMAT: &str = "%Y-%m-%dT%H:%M:%SZ";

/// The numbers of scenes and shots and the characters of a project: what the listing words
/// in the project's terms.
#[derive(Debug)]
pub(super) struct Names {
    scenes: HashMap<String, String>,
    shots: HashMap<String, String>,
    figures: Vec<Figure>,
}

impl Names {
    pub(super) fn of(project: &Project) -> Self {
        let mut scenes = HashMap::new();
        let mut shots = HashMap::new();
        for scene in &project.scenes {
            scenes.insert(scene.id.clone(), scene.number.clone());
            for shot in scene.plans.iter().flat_map(|plan| &plan.shots) {
                shots.insert(shot.id.clone(), shot.number.clone());
            }
        }

        // The actor is the person fixed in the casting; proposals do not count.
        let figures = project
            .characters
            .iter()
            .map(|character| Figure {
                id: character.id.clone(),
                name: character.name.clone(),
                actor: project
                    .team
                    .casting(&character.id)
                    .and_then(|casting| casting.fixed.as_deref())
                    .and_then(|id| project.team.person(id))
                    .map(|person| person.name.clone()),
            })
            .collect();

        Names {
            scenes,
            shots,
            figures,
        }
    }
}

/// A scene or shot id with its number, when the project still has it.
fn numbered(id: &Option<String>, numbers: &HashMap<String, String>) -> Option<Numbered> {
    let id = id.clone()?;
    let number = numbers.get(&id).cloned();

    Some(Numbered { id, number })
}

/// A source's catalogue with the folder it has on this machine.
pub(super) struct Loaded {
    pub(super) catalog: Catalog,
    pub(super) folder: Option<PathBuf>,
    /// Why the catalogue could not be read; it is then empty and named by its id.
    pub(super) fault: Option<CatalogueFault>,
}

/// The listing: what `klappe-cli material` prints.
#[derive(Debug, Serialize)]
struct Listing {
    schema: u32,
    generated: String,
    sources: Vec<Source>,
    recordings: Vec<Rec>,
    figures: Vec<Figure>,
}

#[derive(Debug, Serialize)]
struct Source {
    id: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<PathBuf>,
    /// `newer` (a newer Klappe wrote it) or `broken`; its recordings are not listed.
    #[serde(skip_serializing_if = "Option::is_none")]
    unreadable: Option<&'static str>,
}

/// A scene or shot as the project shows it.
#[derive(Debug, Serialize)]
struct Numbered {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    number: Option<String>,
}

#[derive(Debug, Serialize)]
struct Rec {
    id: String,
    source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    witness_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    day: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scene: Option<Numbered>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shot: Option<Numbered>,
    #[serde(skip_serializing_if = "Option::is_none")]
    take: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    splat: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tasks: Vec<String>,
    files: Vec<File>,
}

#[derive(Debug, Serialize)]
struct File {
    path: String,
    part: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    piece: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recorded_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duration_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frame_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frames: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    start_timecode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    camera: Option<Camera>,
    #[serde(skip_serializing_if = "Option::is_none")]
    colour_profile: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    missing: bool,
}

#[derive(Debug, Serialize)]
struct Camera {
    make: String,
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    serial: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct Figure {
    id: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    actor: Option<String>,
}

/// The YAML of the listing at `now`; `sources` in the order given.
pub(super) fn yaml(
    sources: Vec<Loaded>,
    roles: &RoleList,
    names: &Names,
    now: Timestamp,
) -> Result<String, ServiceError> {
    let mut listing = Listing {
        schema: LISTING_SCHEMA,
        generated: now.strftime(GENERATED_FORMAT).to_string(),
        sources: Vec::new(),
        recordings: Vec::new(),
        figures: names.figures.clone(),
    };
    for loaded in &sources {
        let catalog = &loaded.catalog;
        listing.sources.push(Source {
            id: catalog.source.id.clone(),
            name: catalog.source.name.clone(),
            path: loaded.folder.clone(),
            unreadable: loaded.fault.map(|fault| match fault {
                CatalogueFault::Newer => "newer",
                CatalogueFault::Broken => "broken",
            }),
        });
        for recording in &catalog.recordings {
            listing
                .recordings
                .push(rec(loaded, recording, roles, names));
        }
    }

    serde_norway::to_string(&listing).map_err(|e| MaterialError::from(e).into())
}

fn rec(loaded: &Loaded, recording: &Recording, roles: &RoleList, names: &Names) -> Rec {
    let assigned = &recording.assigned;
    let tasks = roles
        .roles
        .iter()
        .find(|role| Some(&role.id) == recording.role.as_ref())
        .map(|role| role.tasks.clone())
        .unwrap_or_default();

    Rec {
        id: recording.id.clone(),
        source: loaded.catalog.source.id.clone(),
        role: recording.role.clone(),
        witness_of: recording.witness_of.clone(),
        day: assigned.day.clone(),
        scene: numbered(&assigned.scene, &names.scenes),
        shot: numbered(&assigned.shot, &names.shots),
        take: assigned.take,
        splat: assigned.splat.clone(),
        location: assigned.location.clone(),
        tasks,
        files: recording
            .files
            .iter()
            .map(|version| file(loaded, &version.path, version.part))
            .collect(),
    }
}

/// The time the camera wrote, with the offset it wrote in (UTC when it gave none).
fn recorded_at(created: Option<Timestamp>, offset_s: Option<i32>) -> Option<String> {
    let offset = Offset::from_seconds(offset_s.unwrap_or(0)).ok()?;

    Some(created?.display_with_offset(offset).to_string())
}

fn file(loaded: &Loaded, path: &str, part: Part) -> File {
    let catalog = &loaded.catalog;
    let info: Option<&FileInfo> = catalog.files.iter().find(|f| f.path == path);
    let meta = info.map(|f| &f.meta);
    let (part, piece) = match part {
        Part::Original => ("original", None),
        Part::Proxy => ("proxy", None),
        Part::Sidecar => ("sidecar", None),
        Part::Frame => ("frame", None),
        Part::Piece(n) => ("piece", Some(n)),
    };
    // Absolute when the source is here, else as the catalogue has it.
    let shown = match &loaded.folder {
        Some(folder) => folder.join(path).to_string_lossy().into_owned(),
        None => path.to_string(),
    };

    File {
        path: shown,
        part,
        piece,
        recorded_at: meta.and_then(|m| recorded_at(m.created, m.created_offset_s)),
        duration_s: meta.and_then(|m| m.duration_s),
        frame_rate: meta.and_then(|m| m.frame_rate),
        frames: meta.and_then(|m| m.frames),
        start_timecode: meta.and_then(|m| m.start_timecode.clone()),
        camera: meta.and_then(|m| m.camera.as_ref()).map(|c| Camera {
            make: c.make.clone(),
            model: c.model.clone(),
            serial: c.serial.clone(),
        }),
        colour_profile: meta.and_then(|m| m.colour_profile.clone()),
        missing: catalog.missing.iter().any(|p| p == path),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn the_time_keeps_the_cameras_offset() {
        let created: Timestamp = "2026-05-01T08:00:00Z".parse().unwrap();

        assert_eq!(
            recorded_at(Some(created), Some(7200)).as_deref(),
            Some("2026-05-01T10:00:00+02:00")
        );
        assert_eq!(recorded_at(None, Some(7200)), None);
    }

    /// A source of another machine: no folder, paths as the catalogue has them; a vanished
    /// file says so, and a chapter its number.
    #[test]
    fn another_machine_keeps_relative_paths_missing_and_pieces() {
        let mut catalog = Catalog::new(klappe_material::Source {
            id: "src".into(),
            name: "Karte".into(),
        });
        let files = ["g/GX010001.MP4", "g/GX020001.MP4"]
            .map(|p| FileInfo::new(p, 1))
            .to_vec();
        let mut n = 0;
        catalog = klappe_material::refresh(&catalog, files, &mut || {
            n += 1;
            format!("r{n}")
        });
        catalog.missing.push("g/GX020001.MP4".into());
        let names = Names {
            scenes: HashMap::new(),
            shots: HashMap::new(),
            figures: Vec::new(),
        };
        let loaded = vec![Loaded {
            catalog,
            folder: None,
            fault: None,
        }];

        let text = yaml(loaded, &RoleList::standard(), &names, Timestamp::UNIX_EPOCH).unwrap();
        let value: serde_norway::Value = serde_norway::from_str(&text).unwrap();

        assert!(value["sources"][0].get("path").is_none());
        let files = &value["recordings"][0]["files"];
        assert_eq!(files[0]["path"], "g/GX010001.MP4");
        assert_eq!(files[1]["part"], "piece");
        assert_eq!(files[1]["piece"], 2);
        assert_eq!(files[1]["missing"], true);
        assert!(files[0].get("missing").is_none());
    }

    /// An unreadable catalogue is a source with its fault and no recordings.
    #[test]
    fn an_unreadable_catalogue_is_listed_with_its_fault() {
        let names = Names {
            scenes: HashMap::new(),
            shots: HashMap::new(),
            figures: Vec::new(),
        };
        let loaded = vec![Loaded {
            catalog: super::super::empty_catalog("kaputt"),
            folder: None,
            fault: Some(CatalogueFault::Broken),
        }];

        let text = yaml(loaded, &RoleList::standard(), &names, Timestamp::UNIX_EPOCH).unwrap();
        let value: serde_norway::Value = serde_norway::from_str(&text).unwrap();

        assert_eq!(value["sources"][0]["id"], "kaputt");
        assert_eq!(value["sources"][0]["unreadable"], "broken");
        assert_eq!(value["recordings"].as_sequence().unwrap().len(), 0);
    }
}
