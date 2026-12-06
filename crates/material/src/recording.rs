//! A recording: what was shot once, in one or several files.

use serde::{Deserialize, Serialize};

/// What a file is within its recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Original,
    Proxy,
    Sidecar,
    /// Chapter n of one recording, e.g. GoPro GX02xxxx is `Piece(2)`.
    Piece(u32),
    /// One image of a series, or one version (NEF, JPG) of such an image.
    Frame,
}

/// One file of a recording.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub path: String,
    pub part: Part,
}

/// Where a recording belongs in the project; ids, resolved by the caller.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assignment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

/// What was recorded once.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recording {
    pub id: String,
    pub files: Vec<Version>,
    /// Role id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default)]
    pub assigned: Assignment,
    /// Id of the main recording this one witnesses; set by the caller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness_of: Option<String>,
    /// Keys of suggestions the user turned down.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejected: Vec<String>,
}

impl Recording {
    pub(crate) fn new(id: String, files: Vec<Version>) -> Self {
        Recording {
            id,
            files,
            role: None,
            assigned: Assignment::default(),
            witness_of: None,
            rejected: Vec::new(),
        }
    }
}
