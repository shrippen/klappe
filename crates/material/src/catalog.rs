//! The catalog of one source.

use serde::{Deserialize, Serialize};

use crate::file::FileInfo;
use crate::recording::Recording;

/// The schema this crate writes and the newest it reads.
pub const SCHEMA: u32 = 1;

/// A named root folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub name: String,
}

/// Everything known about the files of one source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    pub schema: u32,
    pub source: Source,
    /// Scanned files, plus the last known state of those gone since; sorted by path.
    #[serde(default)]
    pub files: Vec<FileInfo>,
    /// Paths of recorded files the last scan did not find.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    #[serde(default)]
    pub recordings: Vec<Recording>,
}

impl Catalog {
    /// An empty catalog.
    pub fn new(source: Source) -> Self {
        Catalog {
            schema: SCHEMA,
            source,
            files: Vec::new(),
            missing: Vec::new(),
            recordings: Vec::new(),
        }
    }
}

impl Catalog {
    /// Drop a file the user gave up on: from its recording (which goes when it has no file
    /// left), from `files` and from `missing`.
    pub fn forget(&mut self, path: &str) {
        self.files.retain(|f| f.path != path);
        self.missing.retain(|p| p != path);
        for recording in &mut self.recordings {
            recording.files.retain(|v| v.path != path);
        }
        self.recordings.retain(|r| !r.files.is_empty());
    }
}
