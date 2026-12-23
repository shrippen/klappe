//! Format 5 to 6 (N-54): the agency was a text of the person in `personen.toml`, now it is an
//! `[[agentur]]` of `kontakte.toml`. A folder is converted once, when it is opened; `load`
//! reads format 6 alone. A `personen.toml` in the old form may come back on its own (sync,
//! Git), so its texts make a folder of format 6 one to convert, too (`unconverted`).
//!
//! ```text
//! kontakte.toml ──► personen.toml ──► projekt.toml (format_version = 6)
//!        cut off anywhere: still to be converted, the next opening goes on
//! ```

use std::path::{Path, PathBuf};

use klappe_model::{Agency, Team, FORMAT_VERSION};
use serde::Deserialize;

use crate::{
    files, read_header, team, LoadNote, StoreError, Version, BACKUP_DIR, BACKUP_DONE_FILE,
    BACKUP_NEW_DIR, PEOPLE_FILE, PROJECT_FILE,
};

/// The format whose agencies are texts of the persons.
pub const TEXT_AGENCY_VERSION: u32 = 5;

/// The agency as a text of the person in `personen.toml`.
#[derive(Deserialize)]
struct TextAgencies {
    #[serde(default)]
    person: Vec<TextAgency>,
}

#[derive(Deserialize)]
struct TextAgency {
    id: String,
    #[serde(default)]
    agency: String,
}

/// Brings the project folder `dir` and its backup into the current form; any other version
/// stays as it is, for `load` to read or refuse. Returns the agency texts that name another
/// agency than the person has.
pub fn convert_older(dir: &Path) -> Result<Vec<LoadNote>, StoreError> {
    // The backup first. One that cannot be converted keeps its files and is reported as
    // unreadable, which is no reason to refuse the project.
    let mut left_out = Vec::new();
    for name in [BACKUP_NEW_DIR, BACKUP_DIR] {
        let backup = dir.join(name);
        if files::exists(&backup.join(BACKUP_DONE_FILE))? {
            left_out.extend(convert(&backup).unwrap_or_default());
        }
    }

    let mut notes = convert(dir)?;
    // The backup mostly names the same: each is told once.
    for note in left_out {
        if !notes.contains(&note) {
            notes.push(note);
        }
    }

    Ok(notes)
}

/// Brings a `personen.toml` that came back in the old form, beside a `projekt.toml` of today's
/// format, into the current one; any other folder stays as it is. For an open project: what
/// this writes is then a change from outside like any other. Returns what `convert_older` does.
pub fn convert_people(dir: &Path) -> Result<Vec<LoadNote>, StoreError> {
    match files::read_toml::<Version>(&dir.join(PROJECT_FILE)) {
        Ok(version) if version.format_version == FORMAT_VERSION => convert(dir),
        // Another version is `check_format`'s, an unreadable file whoever reads it.
        _ => Ok(Vec::new()),
    }
}

/// The one test for "still to be converted": `dir`, whose `projekt.toml` says `version`, is of
/// format 5, or of today's and holds agency texts again. Returns the file that says so.
pub(crate) fn unconverted(dir: &Path, version: u32) -> Option<PathBuf> {
    match version {
        TEXT_AGENCY_VERSION => Some(dir.join(PROJECT_FILE)),
        // A `personen.toml` that cannot be read passes: whoever loads it says what is wrong.
        FORMAT_VERSION if text_agencies(dir).is_ok_and(|texts| !texts.is_empty()) => {
            Some(dir.join(PEOPLE_FILE))
        }
        _ => None,
    }
}

fn convert(dir: &Path) -> Result<Vec<LoadNote>, StoreError> {
    let path = dir.join(PROJECT_FILE);
    let version: Version = files::read_toml(&path)?;
    if unconverted(dir, version.format_version).is_none() {
        return Ok(Vec::new());
    }

    // Read before the first write: a broken `projekt.toml` changes nothing.
    let mut header = read_header(dir)?;
    let notes = move_agencies(dir)?;

    // Last: only this says a folder of format 5 is converted.
    if version.format_version == TEXT_AGENCY_VERSION {
        header.format_version = FORMAT_VERSION;
        let bytes = files::encode_toml(&path, &header)?;
        files::write_atomic(&path, &bytes)?;
    }

    Ok(notes)
}

/// The persons of `personen.toml` with an agency text; none without the file.
fn text_agencies(dir: &Path) -> Result<Vec<TextAgency>, StoreError> {
    let path = dir.join(PEOPLE_FILE);
    if !files::exists(&path)? {
        return Ok(Vec::new());
    }
    let mut texts = files::read_toml::<TextAgencies>(&path)?.person;
    texts.retain(|p| !p.agency.trim().is_empty());

    Ok(texts)
}

/// Writes the agency texts as agencies; nothing without a text.
fn move_agencies(dir: &Path) -> Result<Vec<LoadNote>, StoreError> {
    let texts = text_agencies(dir)?;
    if texts.is_empty() {
        return Ok(Vec::new());
    }

    let mut team = team::load(dir)?;
    let notes = take_text_agencies(&mut team, texts);
    // `kontakte.toml` comes first: the texts go only once the agencies are written.
    for (path, bytes) in team::encode(dir, &team)? {
        if let Some(bytes) = bytes {
            files::write_atomic(&path, &bytes)?;
        }
    }

    Ok(notes)
}

/// Makes agencies of the texts: texts equal but for case become one agency, spelled as the
/// first. A person who already has an agency keeps it; one the text names instead still joins
/// the list, so its name is in the file whatever happens to the note about it.
///
/// `agency = "Nordlicht"` at p1 and p2 ──► `[[agentur]] id = "a1"`, both `agency = "a1"`
fn take_text_agencies(team: &mut Team, texts: Vec<TextAgency>) -> Vec<LoadNote> {
    let mut notes = Vec::new();

    for text in texts {
        let name = text.agency.trim();
        let held = team.agency_for(&text.id).map(|a| a.name.clone());
        let Some(kept) = held else {
            let id = agency_named(team, name);
            team.agency_of.insert(text.id, id);
            continue;
        };
        if same_name(&kept, name) {
            continue;
        }

        agency_named(team, name);
        let person = team.persons.iter().find(|p| p.id == text.id);
        notes.push(LoadNote::AgencyText {
            person: person.map_or_else(|| text.id.clone(), |p| p.name.clone()),
            text: name.to_owned(),
            kept,
        });
    }

    notes
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The id of the agency `name`, which joins the list if it is not there.
fn agency_named(team: &mut Team, name: &str) -> String {
    if let Some(agency) = team.agencies.iter().find(|a| same_name(&a.name, name)) {
        return agency.id.clone();
    }

    let id = free_agency_id(team);
    team.agencies.push(Agency {
        id: id.clone(),
        name: name.to_owned(),
        ..Agency::default()
    });

    id
}

/// The first of `a1`, `a2`, … no agency has and no person or list still points at.
fn free_agency_id(team: &Team) -> String {
    let taken = |id: &String| {
        team.agencies.iter().any(|a| a.id == *id)
            || team.agency_of.values().any(|a| a == id)
            || team.lists.iter().any(|l| l.agencies.contains(id))
    };
    let mut number = 1;
    loop {
        let id = format!("a{number}");
        if !taken(&id) {
            return id;
        }
        number += 1;
    }
}
