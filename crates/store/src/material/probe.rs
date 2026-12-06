//! Metadata of a source's files through external programs (D-68, M1): `exiftool` once for the
//! whole folder, `ffprobe` once per video or audio file. A program that is not installed is no
//! error; the caller learns which one is missing and falls back to name, size and time.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use jiff::civil::DateTime;
use jiff::tz::Offset;
use jiff::Timestamp;
use serde_json::Value;

const EXIFTOOL: &str = "exiftool";
const FFPROBE: &str = "ffprobe";
const SECS_PER_HOUR: i32 = 3600;
const SECS_PER_MINUTE: i32 = 60;
/// Length of an offset written `+01:00`.
const OFFSET_TEXT_LEN: usize = 6;
/// What exiftool prints before a path that is relative to the folder it ran in.
const CURRENT_DIR_PREFIX: &str = "./";

/// Tags asked of exiftool; the first of the date tags that is present is the recording's time.
const EXIF_TAGS: &[&str] = &[
    "-CreateDate",
    "-DateTimeOriginal",
    "-MediaCreateDate",
    "-FileModifyDate",
    "-Make",
    "-Model",
    "-SerialNumber",
    "-InternalSerialNumber",
    "-ImageWidth",
    "-ImageHeight",
    "-Duration",
    "-VideoFrameRate",
    "-MIMEType",
    "-NLogInfo",
    "-ToneMode",
    "-PictureControlName",
    "-ColorProfile",
    "-GammaMode",
    "-ColorMode",
];
const DATE_TAGS: &[&str] = &["DateTimeOriginal", "CreateDate", "MediaCreateDate"];
const SERIAL_TAGS: &[&str] = &["SerialNumber", "InternalSerialNumber"];
/// A camera that names its log curve here says `N-Log`.
const NIKON_LOG_TAGS: &[&str] = &["NLogInfo", "ToneMode", "PictureControlName"];
const NIKON_LOG_WORD: &str = "n-log";
const NIKON_LOG_NAME: &str = "N-Log";
/// Other cameras' profile fields, the first non-empty one counts.
const PROFILE_TAGS: &[&str] = &["ColorProfile", "GammaMode", "ColorMode"];

/// A program the probe needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Exiftool,
    Ffprobe,
}

impl Tool {
    /// The program's name, as typed in a shell.
    pub fn program(self) -> &'static str {
        match self {
            Tool::Exiftool => EXIFTOOL,
            Tool::Ffprobe => FFPROBE,
        }
    }
}

/// What the programs found for one file; every field may be missing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileProbe {
    pub created: Option<Timestamp>,
    /// Seconds east of UTC `created` was written in.
    pub created_offset_s: Option<i32>,
    pub duration_s: Option<f64>,
    pub frame_rate: Option<f64>,
    pub frames: Option<u64>,
    pub start_timecode: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub mime: Option<String>,
    pub colour_profile: Option<String>,
}

/// The result of probing a folder.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Probe {
    /// By path relative to the folder.
    pub files: BTreeMap<String, FileProbe>,
    /// Programs that are not installed.
    pub missing: Vec<Tool>,
}

/// Probes the files below `root`. `is_av` says by path whether a file is video or audio, so
/// ffprobe looks at it (a file whose MIME type says so counts as well).
pub fn probe_folder(root: &Path, is_av: &dyn Fn(&str) -> bool) -> Probe {
    let mut probe = Probe::default();

    match run(Command::new(EXIFTOOL).current_dir(root).args(exif_args())) {
        Ok(out) => probe.files = parse_exiftool(&out),
        Err(_) => probe.missing.push(Tool::Exiftool),
    }

    // ffprobe looks at every video or audio file: those the scan finds by name, also where
    // exiftool knows no such type (DJI .LRF, .OSV), and those exiftool's MIME type names.
    let mut av: BTreeSet<String> = super::scan_folder(root)
        .map(|files| {
            files
                .into_iter()
                .map(|f| f.path)
                .filter(|p| is_av(p))
                .collect()
        })
        .unwrap_or_default();
    av.extend(
        probe
            .files
            .iter()
            .filter(|(_, f)| mime_is_av(f))
            .map(|(p, _)| p.clone()),
    );

    let mut ffprobe_found = true;
    for path in av {
        match ffprobe_file(&root.join(&path), &mut ffprobe_found) {
            Some(found) => merge(&mut probe.files, &path, found),
            None if !ffprobe_found => break,
            None => {}
        }
    }
    if !ffprobe_found {
        probe.missing.push(Tool::Ffprobe);
    }

    probe
}

fn mime_is_av(file: &FileProbe) -> bool {
    file.mime
        .as_deref()
        .is_some_and(|m| m.starts_with("video/") || m.starts_with("audio/"))
}

fn exif_args() -> Vec<&'static str> {
    // QuickTime stores its times in UTC (MP4, MOV); `QuickTimeUTC` makes exiftool give them
    // in local time with the zone, as it gives EXIF times, instead of UTC without a zone.
    let mut args = vec!["-json", "-n", "-r", "-api", "QuickTimeUTC"];
    args.extend(EXIF_TAGS);
    args.push(".");

    args
}

/// Runs a program and returns its standard output; `Err` only when it could not be started.
/// A non-zero exit is no error: exiftool says 2 when one file of many was unreadable.
fn run(command: &mut Command) -> io::Result<String> {
    let output = command
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()?;

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// ffprobe on one file; `None` when it knows nothing of it. Not being installed sets `found`.
fn ffprobe_file(path: &Path, found: &mut bool) -> Option<FileProbe> {
    let mut command = Command::new(FFPROBE);
    command.args([
        "-v",
        "quiet",
        "-print_format",
        "json",
        "-show_format",
        "-show_streams",
    ]);
    command.arg(path);

    match run(&mut command) {
        Ok(out) => parse_ffprobe(&out),
        Err(e) => {
            if e.kind() == io::ErrorKind::NotFound {
                *found = false;
            }
            None
        }
    }
}

/// What ffprobe knows beats what exiftool guessed for the timing; the rest only fills gaps.
fn merge(files: &mut BTreeMap<String, FileProbe>, path: &str, av: FileProbe) {
    let into = files.entry(path.to_string()).or_default();

    into.duration_s = av.duration_s.or(into.duration_s);
    into.frame_rate = av.frame_rate.or(into.frame_rate);
    into.frames = av.frames.or(into.frames);
    into.start_timecode = av.start_timecode.or(into.start_timecode.take());
    if into.created.is_none() {
        into.created = av.created;
        into.created_offset_s = av.created_offset_s;
    }
    into.width = into.width.or(av.width);
    into.height = into.height.or(av.height);
}

/// The array `exiftool -json` prints, by path relative to the folder it ran in.
fn parse_exiftool(text: &str) -> BTreeMap<String, FileProbe> {
    let Ok(Value::Array(records)) = serde_json::from_str::<Value>(text) else {
        return BTreeMap::new();
    };

    records
        .iter()
        .filter_map(|record| {
            let source = record.get("SourceFile")?.as_str()?;
            let path = source.strip_prefix(CURRENT_DIR_PREFIX).unwrap_or(source);
            Some((path.to_string(), exif_record(record)))
        })
        .collect()
}

fn exif_record(record: &Value) -> FileProbe {
    // A date without a zone is the machine's local time; its offset is the one the file's
    // modification date carries, which exiftool writes in the local zone.
    let local = record
        .get("FileModifyDate")
        .and_then(Value::as_str)
        .and_then(|t| split_zone(t).1);
    let date = DATE_TAGS
        .iter()
        .filter_map(|tag| record.get(*tag).and_then(Value::as_str))
        .find_map(|text| exif_time(text, local.unwrap_or(0)));

    FileProbe {
        created: date.map(|d| d.0),
        created_offset_s: date.map(|d| d.1),
        duration_s: record.get("Duration").and_then(Value::as_f64),
        frame_rate: record.get("VideoFrameRate").and_then(Value::as_f64),
        make: text_of(record, "Make"),
        model: text_of(record, "Model"),
        serial: SERIAL_TAGS.iter().find_map(|tag| text_of(record, tag)),
        width: record
            .get("ImageWidth")
            .and_then(Value::as_u64)
            .map(clamp_u32),
        height: record
            .get("ImageHeight")
            .and_then(Value::as_u64)
            .map(clamp_u32),
        mime: text_of(record, "MIMEType"),
        colour_profile: colour_profile(record),
        ..FileProbe::default()
    }
}

fn clamp_u32(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A field as non-empty text; numbers are written out (a serial may be one).
fn text_of(record: &Value, tag: &str) -> Option<String> {
    let text = match record.get(tag)? {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };

    (!text.is_empty()).then_some(text)
}

/// The curve or profile the camera names: Nikon's N-Log from any of its fields, else the first
/// non-empty profile field. A bare number is a code exiftool did not translate (`-n`), no name.
fn colour_profile(record: &Value) -> Option<String> {
    let nikon = NIKON_LOG_TAGS
        .iter()
        .filter_map(|tag| text_of(record, tag))
        .any(|t| t.to_lowercase().contains(NIKON_LOG_WORD));
    if nikon {
        return Some(NIKON_LOG_NAME.to_string());
    }

    PROFILE_TAGS
        .iter()
        .filter_map(|tag| text_of(record, tag))
        .find(|t| t.parse::<f64>().is_err())
}

/// `2026:12:03 10:00:00.5+01:00` as an instant and its offset in seconds. Without a zone the
/// time is read in `local_s`.
fn exif_time(text: &str, local_s: i32) -> Option<(Timestamp, i32)> {
    let (clock, zone) = split_zone(text.trim());
    let (date, time) = clock.split_once(' ')?;
    let iso = format!("{}T{}", date.replace(':', "-"), time);
    let civil: DateTime = iso.parse().ok()?;

    let seconds = zone.unwrap_or(local_s);
    let at = Offset::from_seconds(seconds)
        .ok()?
        .to_timestamp(civil)
        .ok()?;

    Some((at, seconds))
}

/// Cuts a trailing `Z` or `+hh:mm` off a time; returns the rest and the offset in seconds.
fn split_zone(text: &str) -> (&str, Option<i32>) {
    if let Some(rest) = text.strip_suffix('Z') {
        return (rest, Some(0));
    }
    let Some(at) = text.len().checked_sub(OFFSET_TEXT_LEN) else {
        return (text, None);
    };
    if !text.is_char_boundary(at) {
        return (text, None);
    }

    let (rest, zone) = text.split_at(at);
    let sign = match zone.as_bytes() {
        [b'+', ..] => 1,
        [b'-', ..] => -1,
        _ => return (text, None),
    };
    let Some((hours, minutes)) = zone[1..].split_once(':') else {
        return (text, None);
    };
    let (Ok(h), Ok(m)) = (hours.parse::<i32>(), minutes.parse::<i32>()) else {
        return (text, None);
    };

    (rest, Some(sign * (h * SECS_PER_HOUR + m * SECS_PER_MINUTE)))
}

/// What `ffprobe -print_format json -show_format -show_streams` prints.
fn parse_ffprobe(text: &str) -> Option<FileProbe> {
    let root: Value = serde_json::from_str(text).ok()?;
    let format = root.get("format");
    let streams = root.get("streams").and_then(Value::as_array)?;
    let video = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(Value::as_str) == Some("video"));

    let tag = |value: Option<&Value>, name: &str| -> Option<String> {
        let text = value?.get("tags")?.get(name)?.as_str()?.trim();
        (!text.is_empty()).then(|| text.to_string())
    };
    let timecode = streams
        .iter()
        .find_map(|s| tag(Some(s), "timecode"))
        .or_else(|| tag(format, "timecode"));
    let created = tag(format, "creation_time")
        .or_else(|| tag(video, "creation_time"))
        .and_then(|t| t.parse::<Timestamp>().ok());

    Some(FileProbe {
        created,
        created_offset_s: created.map(|_| 0),
        duration_s: number(format.and_then(|f| f.get("duration")))
            .or_else(|| number(video.and_then(|v| v.get("duration")))),
        frame_rate: video
            .and_then(|v| v.get("r_frame_rate"))
            .and_then(Value::as_str)
            .and_then(ratio),
        frames: number(video.and_then(|v| v.get("nb_frames"))).map(|n| n as u64),
        start_timecode: timecode,
        width: video
            .and_then(|v| v.get("width"))
            .and_then(Value::as_u64)
            .map(clamp_u32),
        height: video
            .and_then(|v| v.get("height"))
            .and_then(Value::as_u64)
            .map(clamp_u32),
        ..FileProbe::default()
    })
}

/// A JSON number, or a number written as text (ffprobe does both).
fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

/// `30000/1001` as a number; `0/0` is none.
fn ratio(text: &str) -> Option<f64> {
    let (n, d) = text.split_once('/')?;
    let (n, d): (f64, f64) = (n.parse().ok()?, d.parse().ok()?);

    (d != 0.0).then_some(n / d)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Invented values, shaped like exiftool's `-json -n -r` output.
    const EXIF: &str = r#"[
      {"SourceFile": "./DT1/Main/C0001.MP4", "FileModifyDate": "2026:12:03 12:00:00+01:00",
       "CreateDate": "2026:12:03 10:15:30", "Make": "Acme", "Model": "Z9",
       "SerialNumber": 1234567, "ImageWidth": 3840, "ImageHeight": 2160,
       "Duration": 12.5, "VideoFrameRate": 25, "MIMEType": "video/mp4",
       "ToneMode": "N-Log"},
      {"SourceFile": "./DT1/Drone/DJI_0001.MP4", "CreateDate": "2026:12:03 09:00:00Z",
       "InternalSerialNumber": "SN-9", "ColorMode": "D-Log M", "MIMEType": "video/mp4"},
      {"SourceFile": "./notes.txt", "ColorMode": 0}
    ]"#;

    #[test]
    fn exiftool_json_is_read_by_path() {
        let files = parse_exiftool(EXIF);
        let main = &files["DT1/Main/C0001.MP4"];

        assert_eq!(main.make.as_deref(), Some("Acme"));
        assert_eq!(main.serial.as_deref(), Some("1234567"));
        assert_eq!((main.width, main.height), (Some(3840), Some(2160)));
        assert_eq!(main.duration_s, Some(12.5));
        assert_eq!(main.frame_rate, Some(25.0));
        assert_eq!(main.mime.as_deref(), Some("video/mp4"));
        assert_eq!(files.len(), 3);
    }

    #[test]
    fn a_time_without_zone_is_local_by_the_modification_date() {
        let main = &parse_exiftool(EXIF)["DT1/Main/C0001.MP4"];

        // 10:15:30 at +01:00 is 09:15:30 UTC.
        assert_eq!(main.created, "2026-12-03T09:15:30Z".parse().ok());
        assert_eq!(main.created_offset_s, Some(3600));
    }

    #[test]
    fn a_time_with_a_zone_keeps_it() {
        let drone = &parse_exiftool(EXIF)["DT1/Drone/DJI_0001.MP4"];

        assert_eq!(drone.created, "2026-12-03T09:00:00Z".parse().ok());
        assert_eq!(drone.created_offset_s, Some(0));
        assert_eq!(drone.serial.as_deref(), Some("SN-9"));
        assert_eq!(
            exif_time("2026:12:03 10:00:00-05:30", 0).map(|t| t.1),
            Some(-(5 * 3600 + 30 * 60))
        );
    }

    #[test]
    fn the_colour_profile_is_the_first_name_the_camera_gives() {
        let files = parse_exiftool(EXIF);

        assert_eq!(
            files["DT1/Main/C0001.MP4"].colour_profile.as_deref(),
            Some("N-Log")
        );
        assert_eq!(
            files["DT1/Drone/DJI_0001.MP4"].colour_profile.as_deref(),
            Some("D-Log M")
        );
        // A bare code is no name.
        assert_eq!(files["notes.txt"].colour_profile, None);

        let record: Value =
            serde_json::json!({"ColorProfile": " ", "GammaMode": "HLG", "ColorMode": "Std"});
        assert_eq!(colour_profile(&record).as_deref(), Some("HLG"));
    }

    #[test]
    fn broken_exiftool_output_is_no_files() {
        assert!(parse_exiftool("").is_empty());
        assert!(parse_exiftool("{}").is_empty());
    }

    /// Invented values, shaped like ffprobe's output.
    const FFPROBE_JSON: &str = r#"{
      "streams": [
        {"codec_type": "video", "width": 1920, "height": 1080, "r_frame_rate": "30000/1001",
         "nb_frames": "300", "tags": {"timecode": "10:00:00:00"}},
        {"codec_type": "audio"}
      ],
      "format": {"duration": "10.010000",
                 "tags": {"creation_time": "2026-12-03T09:00:00.000000Z"}}
    }"#;

    #[test]
    fn ffprobe_json_gives_timing() {
        let probe = parse_ffprobe(FFPROBE_JSON).unwrap();

        assert_eq!(probe.duration_s, Some(10.01));
        assert!((probe.frame_rate.unwrap() - 29.97).abs() < 0.001);
        assert_eq!(probe.frames, Some(300));
        assert_eq!(probe.start_timecode.as_deref(), Some("10:00:00:00"));
        assert_eq!(probe.created, "2026-12-03T09:00:00Z".parse().ok());
        assert_eq!((probe.width, probe.height), (Some(1920), Some(1080)));
        assert_eq!(parse_ffprobe("not json"), None);
        assert_eq!(ratio("0/0"), None);
    }

    #[test]
    fn ffprobe_beats_exiftool_for_timing_but_not_for_the_time() {
        let mut files = parse_exiftool(EXIF);
        merge(
            &mut files,
            "DT1/Main/C0001.MP4",
            parse_ffprobe(FFPROBE_JSON).unwrap(),
        );
        let main = &files["DT1/Main/C0001.MP4"];

        assert_eq!(main.duration_s, Some(10.01));
        assert_eq!(main.created_offset_s, Some(3600));
        assert_eq!(main.make.as_deref(), Some("Acme"));
    }
}
