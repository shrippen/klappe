//! Suggestions: what Klappe guesses about a recording. Nothing counts until the user accepts.

use std::collections::{BTreeMap, HashMap};

use crate::catalog::Catalog;
use crate::error::MaterialError;
use crate::file::{split_name, split_path, FileInfo, MediaKind};
use crate::recording::{Part, Recording};
use crate::roles::RoleList;

/// Seconds to add to a camera's clock, by `Camera::key`; a missing camera counts as 0.
pub type ClockOffsets = BTreeMap<String, f64>;

const ROLE_MAIN: &str = "main";
const ROLE_SOUND: &str = "sound";

/// Folder words per role, in the order they are tried. A word matches whole tokens of a folder
/// name, so `04_Drohne` matches `drohne` and `a-cam` matches `A-Cam`.
const ROLE_WORDS: &[(&str, &[&str])] = &[
    ("reject", &["trash", "false take", "ausschuss", "reject"]),
    ("witness", &["witness"]),
    ("sound", &["ton", "sound", "audio"]),
    ("drone", &["drohne", "drone", "dji"]),
    ("scan", &["splat", "splats", "scan", "scans"]),
    ("hdri", &["hdri"]),
    ("training", &["lora", "loras", "training"]),
    ("reference", &["referenz", "reference", "ref"]),
    ("main", &["main", "hauptshot", "a-cam"]),
];

const SLATE_TAKE_SEP: char = '_';
const SLATE_SHOT_SEP: char = '-';

/// What is proposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proposal {
    /// A role id.
    Role(String),
    /// Scene and shot as written on the slate; the caller resolves them to ids.
    Slate {
        scene: String,
        shot: String,
        take: u32,
    },
    /// The id of the main recording this one covers from another angle.
    WitnessOf(String),
}

/// Why it is proposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// The folder name that matched.
    FolderName(String),
    SoundFileName,
    /// Same kind of media as the role expects, e.g. audio only means sound.
    SameKind,
    TimeOverlap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    /// Id of the recording it is about.
    pub recording: String,
    /// Stable across runs, e.g. `role:reject`, `slate:4-4-1`, `witness:<id>`.
    pub key: String,
    pub proposal: Proposal,
    pub reason: Reason,
}

/// Seconds on the shoot's clock.
struct Span {
    start_s: f64,
    end_s: f64,
}

struct Ctx<'a> {
    files: HashMap<&'a str, &'a FileInfo>,
    roles: &'a RoleList,
    offsets: &'a ClockOffsets,
}

/// Suggestions for all recordings, minus what is set and what the user turned down.
pub fn suggest(catalog: &Catalog, roles: &RoleList, offsets: &ClockOffsets) -> Vec<Suggestion> {
    let ctx = Ctx {
        files: catalog.files.iter().map(|f| (f.path.as_str(), f)).collect(),
        roles,
        offsets,
    };
    let mains: Vec<(&str, Span)> = catalog
        .recordings
        .iter()
        .filter(|r| r.role.as_deref() == Some(ROLE_MAIN))
        .filter_map(|r| Some((r.id.as_str(), ctx.span(ctx.primary(r)?)?)))
        .collect();

    let mut out = Vec::new();
    for recording in &catalog.recordings {
        let Some(primary) = ctx.primary(recording) else {
            continue;
        };
        let found = [
            ctx.role(recording, primary),
            ctx.slate(recording, primary),
            ctx.witness(recording, primary, &mains),
        ];
        out.extend(
            found
                .into_iter()
                .flatten()
                .filter(|s| !recording.rejected.contains(&s.key)),
        );
    }
    out
}

/// Apply a suggestion. Only roles can be applied here; the rest needs ids the caller resolves.
pub fn accept(catalog: &mut Catalog, suggestion: &Suggestion) -> Result<(), MaterialError> {
    let recording = find(catalog, &suggestion.recording)?;
    match &suggestion.proposal {
        Proposal::Role(role) => {
            recording.role = Some(role.clone());
            Ok(())
        }
        Proposal::Slate { .. } | Proposal::WitnessOf(_) => Err(MaterialError::NeedsResolve),
    }
}

/// Remember that the user does not want this suggestion; it will not come back.
pub fn reject(catalog: &mut Catalog, recording: &str, key: &str) -> Result<(), MaterialError> {
    let recording = find(catalog, recording)?;
    if !recording.rejected.iter().any(|k| k == key) {
        recording.rejected.push(key.to_string());
    }
    Ok(())
}

fn find<'a>(catalog: &'a mut Catalog, id: &str) -> Result<&'a mut Recording, MaterialError> {
    catalog
        .recordings
        .iter_mut()
        .find(|r| r.id == id)
        .ok_or_else(|| MaterialError::NoRecording(id.to_string()))
}

impl<'a> Ctx<'a> {
    /// The file that stands for the recording: original first, then pieces, frames, the rest.
    fn primary(&self, recording: &Recording) -> Option<&'a FileInfo> {
        let rank = |part: Part| match part {
            Part::Original => 0,
            Part::Piece(_) => 1,
            Part::Frame => 2,
            Part::Proxy => 3,
            Part::Sidecar => 4,
        };
        recording
            .files
            .iter()
            .filter(|v| self.files.contains_key(v.path.as_str()))
            .min_by_key(|v| rank(v.part))
            .and_then(|v| self.files.get(v.path.as_str()).copied())
    }

    /// Every file that is not a sidecar is audio.
    fn audio_only(&self, recording: &Recording) -> bool {
        let mut kinds = recording
            .files
            .iter()
            .filter(|v| v.part != Part::Sidecar)
            .filter_map(|v| self.files.get(v.path.as_str()))
            .map(|f| f.meta.kind)
            .peekable();
        kinds.peek().is_some() && kinds.all(|k| k == MediaKind::Audio)
    }

    fn role(&self, recording: &Recording, primary: &FileInfo) -> Option<Suggestion> {
        // A role the user set is the answer; no folder name argues with it.
        if recording.role.is_some() {
            return None;
        }
        let (role, reason) = match folder_role(&primary.path) {
            Some((role, folder)) => (role, Reason::FolderName(folder)),
            None if self.audio_only(recording) => (ROLE_SOUND, Reason::SameKind),
            None => return None,
        };
        if !self.roles.has_role(role) {
            return None;
        }

        Some(Suggestion {
            recording: recording.id.clone(),
            key: format!("role:{role}"),
            proposal: Proposal::Role(role.to_string()),
            reason,
        })
    }

    fn slate(&self, recording: &Recording, primary: &FileInfo) -> Option<Suggestion> {
        if primary.meta.kind != MediaKind::Audio {
            return None;
        }
        // Ids, not slate text, are stored; a full assignment counts as set.
        let set = &recording.assigned;
        if set.scene.is_some() && set.shot.is_some() && set.take.is_some() {
            return None;
        }

        let (scene, shot, take) = slate_of(split_path(&primary.path).1)?;
        Some(Suggestion {
            recording: recording.id.clone(),
            key: format!("slate:{scene}-{shot}-{take}"),
            proposal: Proposal::Slate { scene, shot, take },
            reason: Reason::SoundFileName,
        })
    }

    /// A video that ran at the same time as a main recording covers the same scene.
    fn witness(
        &self,
        recording: &Recording,
        primary: &FileInfo,
        mains: &[(&str, Span)],
    ) -> Option<Suggestion> {
        let assigned = recording.role.as_deref();
        if primary.meta.kind != MediaKind::Video || assigned == Some(ROLE_MAIN) {
            return None;
        }
        if assigned == Some("reject") || recording.witness_of.is_some() {
            return None;
        }

        let span = self.span(primary)?;
        let (main, _) = mains
            .iter()
            .filter(|(id, _)| *id != recording.id)
            .map(|(id, other)| (*id, overlap_s(&span, other)))
            .filter(|(_, overlap)| *overlap >= 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))?;

        Some(Suggestion {
            recording: recording.id.clone(),
            key: format!("witness:{main}"),
            proposal: Proposal::WitnessOf(main.to_string()),
            reason: Reason::TimeOverlap,
        })
    }

    /// Start from `created`, else the modification time less the length (a camera closes the
    /// file at the end of the take), shifted by the camera's clock offset.
    fn span(&self, file: &FileInfo) -> Option<Span> {
        let length_s = file.meta.duration_s.unwrap_or(0.0);
        let (time, back_s) = match file.meta.created {
            Some(created) => (created, 0.0),
            None => (file.modified?, length_s),
        };
        let offset_s = file
            .meta
            .camera
            .as_ref()
            .and_then(|c| self.offsets.get(&c.key()))
            .copied()
            .unwrap_or(0.0);

        let start_s = time.as_millisecond() as f64 / 1000.0 + offset_s - back_s;
        let end_s = start_s + length_s;
        Some(Span { start_s, end_s })
    }
}

/// Seconds both spans cover; negative when apart, zero when they touch.
fn overlap_s(a: &Span, b: &Span) -> f64 {
    a.end_s.min(b.end_s) - a.start_s.max(b.start_s)
}

/// The innermost folder of `path` that names a role, and that folder's name.
fn folder_role(path: &str) -> Option<(&'static str, String)> {
    let (dir, _) = split_path(path);
    dir.rsplit('/').find_map(|folder| {
        let have = tokens(folder);
        let role = ROLE_WORDS
            .iter()
            .find(|(_, words)| words.iter().any(|w| has_run(&have, &tokens(w))))?
            .0;
        Some((role, folder.to_string()))
    })
}

/// Lowercase words of a name: `A-Cam_2` becomes `a`, `cam`, `2`.
fn tokens(name: &str) -> Vec<String> {
    name.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

/// `needle` appears in `hay` as a contiguous run.
fn has_run(hay: &[String], needle: &[String]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// `04-004_001.WAV` becomes (`4`, `4`, 1); `4A-12_3.wav` becomes (`4A`, `12`, 3).
fn slate_of(name: &str) -> Option<(String, String, u32)> {
    let (stem, _) = split_name(name);
    let (scene_shot, take) = stem.rsplit_once(SLATE_TAKE_SEP)?;
    let (scene, shot) = scene_shot.split_once(SLATE_SHOT_SEP)?;

    let take = take.parse().ok()?;
    if !scene.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    Some((plain_id(scene)?, plain_id(shot)?, take))
}

/// Letters and digits only, leading zeros dropped (`004` becomes `4`, `000` becomes `0`).
fn plain_id(text: &str) -> Option<String> {
    if text.is_empty() || !text.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let trimmed = text.trim_start_matches('0');
    let starts_digit = trimmed.starts_with(|c: char| c.is_ascii_digit());
    if trimmed.is_empty() || (!starts_digit && trimmed.len() < text.len()) {
        // All zeros, or zeros before letters (`0A`): keep one zero.
        return Some(format!("0{trimmed}"));
    }
    Some(trimmed.to_string())
}
