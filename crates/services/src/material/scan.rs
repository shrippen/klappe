//! A scanned file and what the programs found, as the material crate's `FileInfo`.

use klappe_material::{Camera, FileInfo, MediaKind, Meta};
use klappe_store::{FileProbe, Scanned};

const MIME_VIDEO: &str = "video/";
const MIME_AUDIO: &str = "audio/";
const MIME_IMAGE: &str = "image/";

/// Whether ffprobe is to look at the file: video or audio by its extension.
pub(super) fn is_av(path: &str) -> bool {
    matches!(
        FileInfo::new(path, 0).meta.kind,
        MediaKind::Video | MediaKind::Audio
    )
}

/// Name, size and time of the scan, and the metadata when a program found some.
pub(super) fn file_info(scanned: &Scanned, probe: Option<&FileProbe>) -> FileInfo {
    let mut info = FileInfo::new(&scanned.path, scanned.size);
    info.modified = scanned.modified;
    let Some(probe) = probe else {
        return info;
    };

    // The extension is the better guess; the MIME type decides for the unknown ones.
    if info.meta.kind == MediaKind::Other {
        info.meta.kind = kind_of_mime(probe.mime.as_deref());
    }
    info.meta = Meta {
        kind: info.meta.kind,
        created: probe.created,
        created_offset_s: probe.created_offset_s,
        duration_s: probe.duration_s,
        frame_rate: probe.frame_rate,
        frames: probe.frames,
        start_timecode: probe.start_timecode.clone(),
        camera: camera(probe),
        width: probe.width,
        height: probe.height,
        colour_profile: probe.colour_profile.clone(),
    };

    info
}

fn kind_of_mime(mime: Option<&str>) -> MediaKind {
    let Some(mime) = mime else {
        return MediaKind::Other;
    };
    if mime.starts_with(MIME_VIDEO) {
        return MediaKind::Video;
    }
    if mime.starts_with(MIME_AUDIO) {
        return MediaKind::Audio;
    }
    if mime.starts_with(MIME_IMAGE) {
        return MediaKind::Image;
    }

    MediaKind::Other
}

/// A camera is known by its make or its model; the one that is missing stays empty.
fn camera(probe: &FileProbe) -> Option<Camera> {
    if probe.make.is_none() && probe.model.is_none() {
        return None;
    }

    Some(Camera {
        make: probe.make.clone().unwrap_or_default(),
        model: probe.model.clone().unwrap_or_default(),
        serial: probe.serial.clone(),
    })
}
