//! What the window shows of the material: plain data, no catalogue types to handle.

use std::collections::HashMap;
use std::path::PathBuf;

use klappe_material::{
    suggest, Assignment, Catalog, ClockOffsets, Part, Proposal, Reason, Recording, RoleList,
    Suggestion,
};

/// One source in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRow {
    pub id: String,
    pub name: String,
    /// The folder on this machine; `None` is "not on this machine".
    pub path: Option<PathBuf>,
    pub recordings: usize,
    /// Files the last scan did not find.
    pub missing: usize,
    pub suggestions: usize,
    /// Why the catalogue could not be read; the source is then listed by its file name only.
    pub unreadable: Option<CatalogueFault>,
}

/// Why a source's catalogue could not be read: a newer Klappe wrote it (an update helps), or
/// the file is broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueFault {
    Newer,
    Broken,
}

/// One file of a recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    /// Relative to the source folder, `/`-separated.
    pub path: String,
    pub part: Part,
    pub size: u64,
    pub missing: bool,
}

/// What Klappe guesses about a recording; it counts only once the user takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestionRow {
    pub key: String,
    pub proposal: Proposal,
    pub reason: Reason,
}

/// One recording of a source.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordingRow {
    pub id: String,
    pub role: Option<String>,
    pub assigned: Assignment,
    pub witness_of: Option<String>,
    pub files: Vec<FileRow>,
    pub suggestions: Vec<SuggestionRow>,
}

impl SourceRow {
    pub(super) fn of(catalog: &Catalog, path: Option<&PathBuf>) -> Self {
        SourceRow {
            id: catalog.source.id.clone(),
            name: catalog.source.name.clone(),
            path: path.cloned(),
            recordings: catalog.recordings.len(),
            missing: catalog.missing.len(),
            suggestions: suggest(catalog, &RoleList::standard(), &ClockOffsets::new()).len(),
            unreadable: None,
        }
    }

    /// A source whose catalogue `id.yaml` could not be read.
    pub(super) fn unreadable(id: &str, path: Option<&PathBuf>, fault: CatalogueFault) -> Self {
        SourceRow {
            id: id.to_string(),
            name: id.to_string(),
            path: path.cloned(),
            recordings: 0,
            missing: 0,
            suggestions: 0,
            unreadable: Some(fault),
        }
    }
}

/// The recordings of a catalogue in order, each with its suggestions.
pub(super) fn recordings(catalog: &Catalog, roles: &RoleList) -> Vec<RecordingRow> {
    let mut by_recording: HashMap<String, Vec<Suggestion>> = HashMap::new();
    for found in suggest(catalog, roles, &ClockOffsets::new()) {
        by_recording
            .entry(found.recording.clone())
            .or_default()
            .push(found);
    }

    catalog
        .recordings
        .iter()
        .map(|recording| {
            let found = by_recording.remove(&recording.id).unwrap_or_default();
            row(catalog, recording, found)
        })
        .collect()
}

fn row(catalog: &Catalog, recording: &Recording, found: Vec<Suggestion>) -> RecordingRow {
    let files = recording
        .files
        .iter()
        .map(|version| FileRow {
            path: version.path.clone(),
            part: version.part,
            size: catalog
                .files
                .iter()
                .find(|f| f.path == version.path)
                .map_or(0, |f| f.size),
            missing: catalog.missing.contains(&version.path),
        })
        .collect();

    RecordingRow {
        id: recording.id.clone(),
        role: recording.role.clone(),
        assigned: recording.assigned.clone(),
        witness_of: recording.witness_of.clone(),
        files,
        suggestions: found
            .into_iter()
            .map(|s| SuggestionRow {
                key: s.key,
                proposal: s.proposal,
                reason: s.reason,
            })
            .collect(),
    }
}
