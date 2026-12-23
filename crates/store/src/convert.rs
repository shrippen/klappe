//! Format 5 to 6 (N-54): the agency was a text of the person in `personen.toml`, now it is an
//! `[[agentur]]` of `kontakte.toml`. A folder is converted once, when it is opened; `load`
//! reads format 6 alone.
//!
//! ```text
//! kontakte.toml ──► personen.toml ──► projekt.toml (format_version = 6)
//!        cut off anywhere: still format 5, the next opening goes on
//! ```

use std::path::Path;

use klappe_model::{Agency, Team, FORMAT_VERSION};
use serde::Deserialize;

use crate::{
    files, read_header, team, StoreError, Version, BACKUP_DIR, BACKUP_DONE_FILE, BACKUP_NEW_DIR,
    PEOPLE_FILE, PROJECT_FILE,
};

/// The format whose agencies are texts of the persons.
const TEXT_AGENCY_VERSION: u32 = 5;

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

/// Brings the project folder `dir` and its backup from format 5 to the current one; any other
/// version stays as it is, for `load` to read or refuse.
pub fn convert_older(dir: &Path) -> Result<(), StoreError> {
    // The backup first. One that cannot be converted keeps its files and is reported as
    // unreadable, which is no reason to refuse the project.
    for name in [BACKUP_NEW_DIR, BACKUP_DIR] {
        let backup = dir.join(name);
        if files::exists(&backup.join(BACKUP_DONE_FILE))? {
            let _ = convert(&backup);
        }
    }

    convert(dir)
}

fn convert(dir: &Path) -> Result<(), StoreError> {
    let path = dir.join(PROJECT_FILE);
    let version: Version = files::read_toml(&path)?;
    if version.format_version != TEXT_AGENCY_VERSION {
        return Ok(());
    }

    // Read before the first write: a broken `projekt.toml` changes nothing.
    let mut header = read_header(dir)?;
    move_agencies(dir)?;

    // Last: only this says the folder is converted.
    header.format_version = FORMAT_VERSION;
    let bytes = files::encode_toml(&path, &header)?;
    files::write_atomic(&path, &bytes)
}

/// Writes the agency texts as agencies; nothing without a text.
fn move_agencies(dir: &Path) -> Result<(), StoreError> {
    let path = dir.join(PEOPLE_FILE);
    if !files::exists(&path)? {
        return Ok(());
    }
    let texts = files::read_toml::<TextAgencies>(&path)?.person;
    if texts.iter().all(|p| p.agency.trim().is_empty()) {
        return Ok(());
    }

    let mut team = team::load(dir)?;
    take_text_agencies(&mut team, texts);
    // `kontakte.toml` comes first: the texts go only once the agencies are written.
    for (path, bytes) in team::encode(dir, &team)? {
        if let Some(bytes) = bytes {
            files::write_atomic(&path, &bytes)?;
        }
    }

    Ok(())
}

/// Makes agencies of the texts: texts equal but for case become one agency, spelled as the
/// first. A person who already has an agency keeps it, so a second run adds none.
///
/// `agency = "Nordlicht"` at p1 and p2 ──► `[[agentur]] id = "a1"`, both `agency = "a1"`
fn take_text_agencies(team: &mut Team, texts: Vec<TextAgency>) {
    for text in texts {
        let name = text.agency.trim();
        if name.is_empty() || team.agency_of.contains_key(&text.id) {
            continue;
        }

        let folded = name.to_lowercase();
        let known = team
            .agencies
            .iter()
            .find(|a| a.name.to_lowercase() == folded);
        let id = match known {
            Some(agency) => agency.id.clone(),
            None => {
                let id = free_agency_id(&team.agencies);
                team.agencies.push(Agency {
                    id: id.clone(),
                    name: name.to_owned(),
                    ..Agency::default()
                });
                id
            }
        };
        team.agency_of.insert(text.id, id);
    }
}

/// The first of `a1`, `a2`, … no agency has.
fn free_agency_id(agencies: &[Agency]) -> String {
    let mut number = 1;
    loop {
        let id = format!("a{number}");
        if agencies.iter().all(|a| a.id != id) {
            return id;
        }
        number += 1;
    }
}
