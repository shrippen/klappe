//! Grouping scanned files into recordings.
//!
//! ```text
//! files -> units (same folder, same stem)
//!            |-- GoPro chapters  GX010042 + GX020042      -> one group, Piece(1), Piece(2)
//!            |-- numbered images DSC_7839 DSC_7840 ...    -> one group per run, Frame
//!            `-- the rest                                 -> one group per unit
//!
//! A video in a folder `Proxy`, with what lies beside it, belongs to the unit of its stem one
//! folder up.
//! ```

use std::collections::{BTreeMap, HashSet};

use jiff::Timestamp;

use crate::file::{split_name, split_path, FileInfo, MediaKind};
use crate::recording::{Part, Version};

/// Seconds between two images of one series, at most.
pub const DEFAULT_SERIES_GAP_S: f64 = 10.0;

/// Extensions of camera originals. DNG is one only when the metadata says video.
const ORIGINAL_EXT: &[&str] = &["nev", "r3d", "braw", "ari", "osv", "crm"];
const PROXY_EXT: &[&str] = &["lrf", "lrv"];
/// Folder of the proxies beside their originals, as DaVinci Resolve links them.
pub(crate) const PROXY_DIR: &str = "proxy";
/// The same, as Resolve spells it.
pub(crate) const PROXY_FOLDER: &str = "Proxy";
const SIDECAR_EXT: &[&str] = &["srt", "xml", "thm", "xmp", "csv"];
/// Originals when alone, proxies beside a camera original.
pub(crate) const CONTAINER_EXT: &[&str] = &["mp4", "mov"];
const DNG_EXT: &str = "dng";

/// GoPro names: `GX` + 2 digits of chapter + 4 digits of number.
const CHAPTER_PREFIXES: &[u8] = b"xhpl";
const CHAPTER_NAME_LEN: usize = 8;
const CHAPTER_DIGITS: std::ops::Range<usize> = 2..4;

/// Tuning of the grouping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupRules {
    /// Images further apart than this (by `created`) are different series.
    pub series_gap_s: f64,
}

impl Default for GroupRules {
    fn default() -> Self {
        GroupRules {
            series_gap_s: DEFAULT_SERIES_GAP_S,
        }
    }
}

/// The files of one recording-to-be.
pub type Group = Vec<Version>;

struct Member<'a> {
    file: &'a FileInfo,
    part: Part,
}

/// All files of one folder that share a stem, e.g. `C0001.NEV` and `C0001.MP4`.
struct Unit<'a> {
    dir: &'a str,
    stem: String,
    members: Vec<Member<'a>>,
}

type UnitKey<'a> = (&'a str, String);

/// Group files into recordings. Output is ordered by the first path of each group.
pub fn group(files: &[FileInfo], rules: &GroupRules) -> Vec<Group> {
    let mut chapters: BTreeMap<UnitKey, Vec<(u32, Unit)>> = BTreeMap::new();
    let mut runs: BTreeMap<UnitKey, Vec<(u64, Unit)>> = BTreeMap::new();
    let mut groups = Vec::new();

    for unit in build_units(files) {
        if let Some((key, chapter)) = chapter_of(&unit.stem) {
            chapters
                .entry((unit.dir, key))
                .or_default()
                .push((chapter, unit));
            continue;
        }
        if let Some((prefix, number)) = series_of(&unit) {
            runs.entry((unit.dir, prefix))
                .or_default()
                .push((number, unit));
            continue;
        }
        groups.push(finish(vec![unit]));
    }

    join_gopro_proxies(&mut chapters);
    for (_, units) in chapters {
        groups.push(join_chapters(units));
    }
    for (_, mut run) in runs {
        run.sort_by_key(|(number, _)| *number);
        groups.extend(split_runs(run, rules).into_iter().map(finish));
    }

    groups.sort_by(|a, b| a[0].path.cmp(&b[0].path));
    groups
}

/// Key letter of a GoPro proxy (GL010042.LRV).
const GOPRO_PROXY_KEY: &str = "gl";

/// A GoPro proxy joins the clip of its number in the same folder, whatever the clip's codec
/// letter: GL010042.LRV belongs to GX010042.MP4 or GH010042.MP4.
fn join_gopro_proxies<'a>(chapters: &mut BTreeMap<UnitKey<'a>, Vec<(u32, Unit<'a>)>>) {
    let proxies: Vec<UnitKey> = chapters
        .keys()
        .filter(|(_, key)| key.starts_with(GOPRO_PROXY_KEY))
        .cloned()
        .collect();
    for proxy in proxies {
        let clip = chapters
            .keys()
            .find(|(dir, key)| {
                *dir == proxy.0 && !key.starts_with(GOPRO_PROXY_KEY) && key[2..] == proxy.1[2..]
            })
            .cloned();
        let Some(clip) = clip else {
            continue;
        };
        let units = chapters.remove(&proxy).unwrap_or_default();
        chapters.entry(clip).or_default().extend(units);
    }
}

fn build_units(files: &[FileInfo]) -> Vec<Unit<'_>> {
    let videos: HashSet<UnitKey> = files
        .iter()
        .filter(|f| f.meta.kind == MediaKind::Video)
        .map(key_of)
        .collect();
    let mut stems: BTreeMap<UnitKey, Vec<&FileInfo>> = BTreeMap::new();
    for file in files {
        let key = clip_of_proxy(file, &videos).unwrap_or_else(|| key_of(file));
        stems.entry(key).or_default().push(file);
    }

    stems
        .into_iter()
        .map(|((dir, stem), files)| Unit {
            dir,
            stem,
            members: classify(dir, &files),
        })
        .collect()
}

fn key_of(file: &FileInfo) -> UnitKey<'_> {
    let (dir, name) = split_path(&file.path);

    (dir, split_name(name).0.to_lowercase())
}

/// The unit a file in a proxy folder belongs to: `a/Proxy/C1.mov` goes with `a/C1.NEV`, and
/// `a/Proxy/C1.xml` with it. `None` outside such a folder, when no video of that stem lies one
/// folder up and for a file without a proxy beside it.
fn clip_of_proxy<'a>(file: &'a FileInfo, videos: &HashSet<UnitKey<'a>>) -> Option<UnitKey<'a>> {
    let own = key_of(file);
    let (parent, folder) = split_path(own.0);
    if !folder.eq_ignore_ascii_case(PROXY_DIR) || !videos.contains(&own) {
        return None;
    }
    let clip = (parent, own.1);

    videos.contains(&clip).then_some(clip)
}

fn is_original(file: &FileInfo) -> bool {
    let ext = file.ext();
    if ORIGINAL_EXT.contains(&ext.as_str()) {
        return true;
    }
    ext == DNG_EXT && file.meta.kind == MediaKind::Video
}

/// Decide the part of each file of one stem; an MP4 is a proxy only beside a camera original,
/// a still beside a video is its thumbnail (C0001.MP4 + C0001.JPG), never a frame of a series.
/// A video from another folder than the unit's `dir` came from its proxy folder.
fn classify<'a>(dir: &str, files: &[&'a FileInfo]) -> Vec<Member<'a>> {
    let in_proxy_dir =
        |f: &FileInfo| f.meta.kind == MediaKind::Video && split_path(&f.path).0 != dir;
    let has_original = files.iter().any(|f| is_original(f) && !in_proxy_dir(f));
    let has_video = files.iter().any(|f| f.meta.kind == MediaKind::Video);

    files
        .iter()
        .map(|&file| {
            let ext = file.ext();
            let ext = ext.as_str();
            let part = if in_proxy_dir(file) {
                Part::Proxy
            } else if is_original(file) {
                Part::Original
            } else if PROXY_EXT.contains(&ext) || (CONTAINER_EXT.contains(&ext) && has_original) {
                Part::Proxy
            } else if SIDECAR_EXT.contains(&ext)
                || (has_video && file.meta.kind == MediaKind::Image)
            {
                Part::Sidecar
            } else {
                Part::Original
            };
            Member { file, part }
        })
        .collect()
}

/// `gx010042` becomes (`gx0042`, 1): the key shared by all chapters, and the chapter.
fn chapter_of(stem: &str) -> Option<(String, u32)> {
    let bytes = stem.as_bytes();
    if bytes.len() != CHAPTER_NAME_LEN || bytes[0] != b'g' || !CHAPTER_PREFIXES.contains(&bytes[1])
    {
        return None;
    }
    if !bytes[2..].iter().all(u8::is_ascii_digit) {
        return None;
    }

    let chapter: u32 = stem[CHAPTER_DIGITS].parse().ok()?;
    if chapter == 0 {
        return None;
    }
    Some((format!("{}{}", &stem[..2], &stem[4..]), chapter))
}

fn is_still(member: &Member) -> bool {
    member.part == Part::Original && member.file.meta.kind == MediaKind::Image
}

fn created(unit: &Unit) -> Option<Timestamp> {
    unit.members
        .iter()
        .filter(|m| is_still(m))
        .find_map(|m| m.file.meta.created)
}

/// `dsc_7839` becomes (`dsc_`, 7839); only units that hold a still image qualify.
fn series_of(unit: &Unit) -> Option<(String, u64)> {
    if !unit.members.iter().any(is_still) {
        return None;
    }

    let digits = unit
        .stem
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .count();
    if digits == 0 {
        return None;
    }
    let (prefix, number) = unit.stem.split_at(unit.stem.len() - digits);
    Some((prefix.to_string(), number.parse().ok()?))
}

/// Cut a run of numbered units where a number is missing or `created` jumps.
fn split_runs<'a>(run: Vec<(u64, Unit<'a>)>, rules: &GroupRules) -> Vec<Vec<Unit<'a>>> {
    let mut out: Vec<Vec<Unit>> = Vec::new();
    let mut last: Option<(u64, Option<Timestamp>)> = None;

    for (number, unit) in run {
        let time = created(&unit);
        let continues = match last {
            Some((prev, prev_time)) => {
                prev + 1 == number && !jumps(prev_time, time, rules.series_gap_s)
            }
            None => false,
        };

        match out.last_mut() {
            Some(current) if continues => current.push(unit),
            _ => out.push(vec![unit]),
        }
        last = Some((number, time));
    }
    out
}

/// Without both times only the numbers count.
fn jumps(a: Option<Timestamp>, b: Option<Timestamp>, gap_s: f64) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    let diff_ms = (b.as_millisecond() - a.as_millisecond()).abs();
    diff_ms as f64 / 1000.0 > gap_s
}

/// Make one group; images of a series, or two versions of one image, become frames.
fn finish(units: Vec<Unit>) -> Group {
    let series = units.len() > 1;
    let mut group = Vec::new();

    for unit in units {
        let stills = unit.members.iter().filter(|m| is_still(m)).count();
        let framed = series || stills > 1;
        for member in unit.members {
            let part = if framed && is_still(&member) {
                Part::Frame
            } else {
                member.part
            };
            group.push(Version {
                path: member.file.path.clone(),
                part,
            });
        }
    }

    group.sort_by(|a, b| a.path.cmp(&b.path));
    group
}

/// The originals of the chapters become pieces; proxies and sidecars stay.
fn join_chapters(mut units: Vec<(u32, Unit)>) -> Group {
    units.sort_by_key(|(chapter, _)| *chapter);
    let mut group = Vec::new();

    for (chapter, unit) in units {
        for member in unit.members {
            let part = match member.part {
                Part::Original => Part::Piece(chapter),
                other => other,
            };
            group.push(Version {
                path: member.file.path.clone(),
                part,
            });
        }
    }
    group
}
