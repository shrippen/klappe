//! The export formats as bytes and strings; the caller writes them (ARCHITECTURE.md).

mod datenblatt;
mod device;
mod take_yaml;

use std::collections::HashSet;

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Media, MediaKind, Sheet};

pub use datenblatt::{day_json, takes_csv};
use datenblatt::{day_json_with, MediaFiles};
pub use device::{check_schema, device_yaml, read_device, DEVICE_FOLDER};
pub use klappe_unterwegs::device_file;
pub use take_yaml::{drehtag_yaml, splat_yaml, take_yaml};

/// Used when a name is empty.
const FALLBACK_NAME: &str = "x";
const FALLBACK_DAY: &str = "Drehtag";
const FALLBACK_PROJECT: &str = "Projekt";

/// One path part: letters, digits, `-`, `_`, `.` and spaces stay, the rest becomes `_`
/// (`Saal:Nacht` is `Saal_Nacht`); never empty, never starts with a dot.
fn safe_name(name: &str, fallback: &str) -> String {
    let kept: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let kept = kept.trim_start_matches('.');
    if kept.is_empty() {
        return fallback.to_string();
    }

    kept.to_string()
}

/// The day's folder in the ZIP.
pub fn day_folder(day: &Day) -> String {
    safe_name(&day.name.v, FALLBACK_DAY)
}

/// The file stem of the day's ZIP in the outbox: `<Projekt>_<Drehtag>`, so equal day names
/// in two projects do not overwrite each other.
pub fn day_zip_stem(project: &str, day: &Day) -> String {
    format!(
        "{}_{}",
        safe_name(project, FALLBACK_PROJECT),
        day_folder(day)
    )
}

const PHOTO_STEM: &str = "foto";
const VOICE_STEM: &str = "sprachnotiz";

/// The ZIP of a day and what it could not hold.
#[derive(Debug)]
pub struct DayZip {
    pub bytes: Vec<u8>,
    /// The living media the source had no bytes for, in the order of the ZIP. Each is named
    /// by `GapKind::MEDIA_MISSING` and reads `file: null` in `datenblatt.json`.
    pub missing: Vec<Uuid>,
}

type MediaSource<'a> = &'a dyn Fn(&Media) -> Option<Vec<u8>>;

/// The ZIP being built with the media put into it so far.
struct Build<'a> {
    sheet: &'a Sheet,
    source: MediaSource<'a>,
    zip: klappe_zip::Zip,
    files: MediaFiles,
    missing: Vec<Uuid>,
}

impl Build<'_> {
    /// Puts the living media of `owner` into `folder`: `foto_<n>.jpg`,
    /// `sprachnotiz_<n>.m4a`, `n` from 1 per kind in birth order. A medium without bytes is
    /// left out and listed.
    fn media(&mut self, owner: Uuid, folder: &str) -> Result<(), VfxError> {
        let (mut photos, mut voices) = (0, 0);
        for medium in self.sheet.media_of(owner) {
            let (stem, count) = match medium.kind {
                MediaKind::Photo => (PHOTO_STEM, &mut photos),
                MediaKind::Voice => (VOICE_STEM, &mut voices),
            };
            *count += 1;

            let Some(bytes) = (self.source)(medium) else {
                self.missing.push(medium.id);
                continue;
            };
            let path = format!("{folder}/{stem}_{count}.{}", medium.kind.ext());
            self.zip.add(&path, &bytes)?;
            self.files.insert(medium.id, path);
        }

        Ok(())
    }

    /// A `take.yaml` and the media of each take of the day, in `<root>/Takes/`.
    fn takes(&mut self, day_id: Uuid, root: &str) -> Result<(), VfxError> {
        let mut used = HashSet::new();
        for take in self.sheet.takes_of(day_id) {
            let slate = &take.slate.v;
            let plain = format!(
                "{}_{}_T{}",
                safe_name(&slate.picture, FALLBACK_NAME),
                safe_name(&slate.setup, FALLBACK_NAME),
                slate.take
            );
            let dir = format!("{root}/Takes/{}", unique(&mut used, &plain));
            let yaml = take_yaml(self.sheet, take.id)?;
            self.zip.add(&format!("{dir}/take.yaml"), yaml.as_bytes())?;
            self.media(take.id, &dir)?;
        }

        Ok(())
    }

    /// A `splat.yaml` and the media of each splat of the day, in `<root>/Splats/`.
    fn splats(&mut self, day_id: Uuid, root: &str) -> Result<(), VfxError> {
        let mut used = HashSet::new();
        for splat in self.sheet.splats_of(day_id) {
            let yaml = splat_yaml(self.sheet, splat.id)?;
            let folder = unique(&mut used, &format!("S{}", splat.number));
            let dir = format!("{root}/Splats/{folder}");
            self.zip
                .add(&format!("{dir}/splat.yaml"), yaml.as_bytes())?;
            self.media(splat.id, &dir)?;
        }

        Ok(())
    }
}

/// The ZIP of a day, the tree of LF-60:
///
/// ```text
/// <Drehtag>/Takes/<Bild>_<Einstellung>_T<Take>/take.yaml
/// <Drehtag>/Takes/<Bild>_<Einstellung>_T<Take>/foto_<n>.jpg, sprachnotiz_<n>.m4a
/// <Drehtag>/Splats/S<n>/splat.yaml
/// <Drehtag>/Splats/S<n>/foto_<n>.jpg
/// <Drehtag>/drehtag.yaml
/// <Drehtag>/datenblatt.json
/// <Drehtag>/takes.csv
/// <Drehtag>/datenblatt.pdf      (only when `pdf` is given)
/// ```
/// A take or splat folder name used before gets `_2`, `_3`, ... (LF-16, LF-30), so of
/// two equal ones the later made has the number.
///
/// `media` gives the bytes of a medium, or none when the device has not got the file (not
/// yet fetched, lost): the export still runs, the medium is in `DayZip::missing` and has no
/// file in the ZIP. The crate touches no file itself.
///
/// `project` is the project's name, which no sheet holds.
///
/// `pdf` is the finished `datenblatt.pdf` (LF-62), built by the caller, who knows the texts.
pub fn day_zip(
    project: &str,
    sheet: &Sheet,
    day_id: Uuid,
    media: MediaSource,
    pdf: Option<&[u8]>,
) -> Result<DayZip, VfxError> {
    let root = day_folder(sheet.day(day_id)?);
    let mut build = Build {
        sheet,
        source: media,
        zip: klappe_zip::Zip::default(),
        files: MediaFiles::new(),
        missing: Vec::new(),
    };
    build.takes(day_id, &root)?;
    build.splats(day_id, &root)?;

    let zip = &mut build.zip;
    zip.add(
        &format!("{root}/drehtag.yaml"),
        drehtag_yaml(sheet, day_id)?.as_bytes(),
    )?;
    zip.add(
        &format!("{root}/datenblatt.json"),
        day_json_with(project, sheet, day_id, &build.files)?.as_bytes(),
    )?;
    zip.add(
        &format!("{root}/takes.csv"),
        takes_csv(sheet, day_id)?.as_bytes(),
    )?;
    if let Some(pdf) = pdf {
        zip.add(&format!("{root}/datenblatt.pdf"), pdf)?;
    }

    Ok(DayZip {
        bytes: build.zip.finish()?,
        missing: build.missing,
    })
}

/// `name`, or `name_2`, `name_3`, ...: the first one not in `used`.
fn unique(used: &mut HashSet<String>, name: &str) -> String {
    let mut candidate = name.to_string();
    let mut counter = 1;
    while !used.insert(candidate.clone()) {
        counter += 1;
        candidate = format!("{name}_{counter}");
    }

    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lose_what_a_file_name_cannot_hold() {
        assert_eq!(safe_name("Saal:Nacht", "x"), "Saal_Nacht");
        assert_eq!(safe_name("../etc", "x"), "_etc");
        assert_eq!(safe_name("..", "x"), "x");
        assert_eq!(safe_name("  ", "x"), "x");
        assert_eq!(safe_name("DT 05", "x"), "DT 05");
    }

    #[test]
    fn a_used_folder_gets_a_counter() {
        let mut used = HashSet::new();

        assert_eq!(unique(&mut used, "12_4_T2"), "12_4_T2");
        assert_eq!(unique(&mut used, "12_4_T2"), "12_4_T2_2");
        assert_eq!(unique(&mut used, "12_4_T2"), "12_4_T2_3");
    }
}
