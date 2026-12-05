//! The export formats as bytes and strings; the caller writes them (ARCHITECTURE.md).

mod backup;
mod datenblatt;
mod take_yaml;

use std::collections::HashSet;

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Sheet};

pub use backup::{
    backup_json, check_schema, device_file, device_yaml, read_device, restore, DEVICE_FOLDER,
};
pub use datenblatt::{day_json, takes_csv};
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

/// The ZIP of a day, the tree of LF-60:
///
/// ```text
/// <Drehtag>/Takes/<Bild>_<Einstellung>_T<Take>/take.yaml
/// <Drehtag>/Splats/S<n>/splat.yaml
/// <Drehtag>/drehtag.yaml
/// <Drehtag>/datenblatt.json
/// <Drehtag>/takes.csv
/// ```
/// A take or splat folder name used before gets `_2`, `_3`, ... (LF-16, LF-30), so of
/// two equal ones the later made has the number.
pub fn day_zip(sheet: &Sheet, day_id: Uuid) -> Result<Vec<u8>, VfxError> {
    let root = day_folder(sheet.day(day_id)?);
    let mut zip = klappe_zip::Zip::default();

    let mut used = HashSet::new();
    for take in sheet.takes_of(day_id) {
        let slate = &take.slate.v;
        let plain = format!(
            "{}_{}_T{}",
            safe_name(&slate.picture, FALLBACK_NAME),
            safe_name(&slate.setup, FALLBACK_NAME),
            slate.take
        );
        let folder = unique(&mut used, &plain);
        let yaml = take_yaml(sheet, take.id)?;
        zip.add(&format!("{root}/Takes/{folder}/take.yaml"), yaml.as_bytes())?;
    }

    let mut used = HashSet::new();
    for splat in sheet.splats_of(day_id) {
        let yaml = splat_yaml(sheet, splat.id)?;
        let folder = unique(&mut used, &format!("S{}", splat.number));
        zip.add(
            &format!("{root}/Splats/{folder}/splat.yaml"),
            yaml.as_bytes(),
        )?;
    }

    zip.add(
        &format!("{root}/drehtag.yaml"),
        drehtag_yaml(sheet, day_id)?.as_bytes(),
    )?;
    zip.add(
        &format!("{root}/datenblatt.json"),
        day_json(sheet, day_id)?.as_bytes(),
    )?;
    zip.add(
        &format!("{root}/takes.csv"),
        takes_csv(sheet, day_id)?.as_bytes(),
    )?;

    Ok(zip.finish()?)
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
