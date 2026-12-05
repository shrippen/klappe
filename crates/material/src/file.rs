//! Files as a scan reports them.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

const VIDEO_EXT: &[&str] = &[
    "mp4", "mov", "m4v", "mxf", "mkv", "avi", "nev", "r3d", "braw", "ari", "osv", "crm", "lrf",
    "lrv", "insv",
];
const AUDIO_EXT: &[&str] = &[
    "wav", "bwf", "mp3", "flac", "aac", "m4a", "aif", "aiff", "ogg",
];
/// DNG counts as an image here; a scanner that finds a DNG video says `Video` in the metadata.
const IMAGE_EXT: &[&str] = &[
    "nef", "cr2", "cr3", "arw", "dng", "raf", "orf", "rw2", "jpg", "jpeg", "tif", "tiff", "png",
    "heic", "webp",
];

/// The sort of media a file holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Video,
    Audio,
    Image,
    #[default]
    Other,
}

impl MediaKind {
    /// Guess from the extension, for files without metadata.
    pub fn of_extension(ext: &str) -> Self {
        let ext = ext.trim_start_matches('.').to_lowercase();
        let ext = ext.as_str();
        if VIDEO_EXT.contains(&ext) {
            return MediaKind::Video;
        }
        if AUDIO_EXT.contains(&ext) {
            return MediaKind::Audio;
        }
        if IMAGE_EXT.contains(&ext) {
            return MediaKind::Image;
        }
        MediaKind::Other
    }
}

/// The camera that wrote a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Camera {
    pub make: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
}

impl Camera {
    /// Key of a clock offset: `make model serial`.
    pub fn key(&self) -> String {
        let mut key = format!("{} {}", self.make, self.model);
        if let Some(serial) = &self.serial {
            key.push(' ');
            key.push_str(serial);
        }
        key
    }
}

/// What ffprobe or exiftool found; every field but the kind may be missing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    pub kind: MediaKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<Timestamp>,
    /// Seconds east of UTC the camera's clock ran in, so `created` can be told as local time
    /// (ISO 8601 with offset); `None` when unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_offset_s: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_rate: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frames: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timecode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<Camera>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The colour profile or log curve the camera names, e.g. `N-Log`, `D-Log M`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour_profile: Option<String>,
}

/// One file below a source root.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileInfo {
    /// Relative to the source root, `/`-separated.
    pub path: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<Timestamp>,
    pub meta: Meta,
}

impl FileInfo {
    /// A file with no metadata but the kind its extension suggests.
    pub fn new(path: &str, size: u64) -> Self {
        let kind = MediaKind::of_extension(split_name(split_path(path).1).1);
        FileInfo {
            path: path.to_string(),
            size,
            modified: None,
            meta: Meta {
                kind,
                ..Meta::default()
            },
        }
    }

    pub(crate) fn ext(&self) -> String {
        split_name(split_path(&self.path).1).1.to_lowercase()
    }
}

/// `a/b/c.mp4` becomes (`a/b`, `c.mp4`).
pub(crate) fn split_path(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// `c.mp4` becomes (`c`, `mp4`).
pub(crate) fn split_name(name: &str) -> (&str, &str) {
    name.rsplit_once('.').unwrap_or((name, ""))
}
