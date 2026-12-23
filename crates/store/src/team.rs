//! The team (DATENMODELL §3): `personen.toml` (persons, casting, whether the cast numbers are
//! locked) and `kontakte.toml` (all that is confidential: how to reach the persons, their
//! details, agencies, distribution lists and when they cannot be had; a file of its own for the
//! rights of DATENMODELL §10). Both are optional.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use klappe_model::{Agency, Blocked, Casting, Contact, MailingList, Person, PersonDetails, Team};
use serde::{Deserialize, Serialize};

use crate::files;
use crate::{OptionalFile, StoreError, CONTACTS_FILE, PEOPLE_FILE};

/// An entry of `personen.toml` or `kontakte.toml` without an id.
const NO_ID: &str = "an entry has no id";

/// `personen.toml`.
#[derive(Serialize, Deserialize)]
struct People {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    numbers_locked: bool,
    #[serde(default)]
    person: Vec<Person>,
    #[serde(default)]
    besetzung: Vec<Casting>,
}

/// `kontakte.toml`.
#[derive(Serialize, Deserialize)]
struct Contacts {
    #[serde(default)]
    kontakt: Vec<Entry>,
    #[serde(default, rename = "agentur", skip_serializing_if = "Vec::is_empty")]
    agencies: Vec<Agency>,
    #[serde(default, rename = "verteiler", skip_serializing_if = "Vec::is_empty")]
    lists: Vec<MailingList>,
}

/// One `[[kontakt]]`: the contact of a person, their agency and details and, below them, the
/// times they cannot be had.
#[derive(Serialize, Deserialize)]
struct Entry {
    person: String,
    #[serde(flatten)]
    contact: Contact,
    /// The agency's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agency: Option<String>,
    #[serde(flatten)]
    details: PersonDetails,
    #[serde(default, rename = "sperrzeit", skip_serializing_if = "Vec::is_empty")]
    blocked: Vec<Blocked>,
}

/// The agency as a text of the person in `personen.toml`, as older files have it.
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

/// The team of the folder `dir`; ids that name no person or character are left in.
pub(crate) fn load(dir: &Path) -> Result<Team, StoreError> {
    let mut team = Team::default();

    let mut texts = Vec::new();
    let path = dir.join(PEOPLE_FILE);
    if files::exists(&path)? {
        texts = files::read_toml::<TextAgencies>(&path)?.person;
        let people: People = files::read_toml(&path)?;
        check_people(&people.person, &people.besetzung)
            .map_err(|message| StoreError::Parse { path, message })?;
        team.persons = people.person;
        team.castings = people.besetzung;
        team.numbers_locked = people.numbers_locked;
    }

    let path = dir.join(CONTACTS_FILE);
    if files::exists(&path)? {
        let contacts: Contacts = files::read_toml_private(&path)?;
        let entries: Vec<&str> = contacts.kontakt.iter().map(|e| e.person.as_str()).collect();
        let checked = files::check_entry_ids(entries, NO_ID)
            .and_then(|()| check_entries(&contacts.kontakt))
            .and_then(|()| check_groups(&contacts.agencies, &contacts.lists));
        checked.map_err(|message| StoreError::Parse { path, message })?;

        team.agencies = contacts.agencies;
        team.lists = contacts.lists;
        for entry in contacts.kontakt {
            take_entry(&mut team, entry);
        }
    }
    take_text_agencies(&mut team, texts);

    Ok(team)
}

/// Sorts the parts of one `[[kontakt]]` into the team; a part that says nothing is left out.
fn take_entry(team: &mut Team, entry: Entry) {
    if !entry.blocked.is_empty() {
        team.blocked.insert(entry.person.clone(), entry.blocked);
    }
    if let Some(agency) = entry.agency {
        team.agency_of.insert(entry.person.clone(), agency);
    }
    if !entry.details.is_empty() {
        team.details.insert(entry.person.clone(), entry.details);
    }
    // A person kept only for blocked times has no contact.
    if !entry.contact.is_empty() {
        team.contacts.insert(entry.person, entry.contact);
    }
}

/// The team files of `dir` in today's form, when its `personen.toml` still holds agency texts;
/// `None` otherwise. When `kontakte.toml` does not load, only `personen.toml`, without the
/// texts: they must not bring back an agency the other side took away.
pub(crate) fn upgraded(dir: &Path) -> Option<Vec<OptionalFile>> {
    let path = dir.join(PEOPLE_FILE);
    let texts: TextAgencies = files::read_toml(&path).ok()?;
    if texts.person.iter().all(|p| p.agency.trim().is_empty()) {
        return None;
    }
    if let Ok(team) = load(dir) {
        return encode(dir, &team).ok();
    }

    let people: People = files::read_toml(&path).ok()?;
    let bytes = files::encode_toml(&path, &people).ok()?;

    Some(vec![(path, Some(bytes))])
}

/// Makes agencies of the texts of older files: texts equal but for case become one agency,
/// spelled as the first. A person who
/// already has an agency keeps it. The ids follow from the files alone, so loading them twice
/// gives the same team.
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

/// Ids of agencies and lists are not empty and used once.
fn check_groups(agencies: &[Agency], lists: &[MailingList]) -> Result<(), String> {
    files::check_entry_ids(agencies.iter().map(|a| a.id.as_str()), NO_ID)?;
    files::check_entry_ids(lists.iter().map(|l| l.id.as_str()), NO_ID)
}

/// Ids are not empty and used once; one casting per character; a stored number is above 0 and
/// belongs to one character.
fn check_people(persons: &[Person], castings: &[Casting]) -> Result<(), String> {
    let ids = persons.iter().map(|p| p.id.as_str());
    files::check_entry_ids(ids, NO_ID)?;

    let characters = castings.iter().map(|c| c.character.as_str());
    files::check_entry_ids(characters, NO_ID)?;
    if castings.iter().any(|c| c.cast_number == Some(0)) {
        return Err("a cast number is 1 or more".into());
    }

    let mut numbers = HashSet::new();
    for number in castings.iter().filter_map(|c| c.cast_number) {
        if !numbers.insert(number) {
            return Err(format!("{number}: the cast number is used twice"));
        }
    }

    Ok(())
}

/// Every blocked time of an entry has days and hours in order.
fn check_entries(entries: &[Entry]) -> Result<(), String> {
    for entry in entries {
        check_blocked(&entry.person, &entry.blocked)?;
    }

    Ok(())
}

/// Refuses a blocked time of `owner` that ends before it begins.
pub(crate) fn check_blocked(owner: &str, blocked: &[Blocked]) -> Result<(), String> {
    match blocked.iter().find(|b| !b.is_valid()) {
        Some(bad) => Err(format!(
            "{owner}: the blocked time from {} to {} is no span of days and hours",
            bad.from, bad.to
        )),
        None => Ok(()),
    }
}

/// `personen.toml` and `kontakte.toml`, each `None` when there is nothing for it.
pub(crate) fn encode(dir: &Path, team: &Team) -> Result<Vec<OptionalFile>, StoreError> {
    let path = dir.join(PEOPLE_FILE);
    let empty = team.persons.is_empty() && team.castings.is_empty() && !team.numbers_locked;
    let people = match empty {
        true => None,
        false => {
            check_people(&team.persons, &team.castings).map_err(|message| StoreError::Parse {
                path: path.clone(),
                message,
            })?;
            let file = People {
                numbers_locked: team.numbers_locked,
                person: team.persons.clone(),
                besetzung: team.castings.clone(),
            };
            Some(files::encode_toml(&path, &file)?)
        }
    };

    let contacts_path = dir.join(CONTACTS_FILE);
    let contacts = encode_contacts(&contacts_path, team)?;

    // The contacts first: a crash in between never loses the agency an older file held.
    Ok(vec![(contacts_path, contacts), (path, people)])
}

/// `kontakte.toml`; `None` when there is nothing for it.
fn encode_contacts(path: &Path, team: &Team) -> Result<Option<Vec<u8>>, StoreError> {
    let held = entries(team);
    if held.is_empty() && team.agencies.is_empty() && team.lists.is_empty() {
        return Ok(None);
    }

    check_entries(&held)
        .and_then(|()| check_groups(&team.agencies, &team.lists))
        .map_err(|message| StoreError::Parse {
            path: path.to_owned(),
            message,
        })?;
    let file = Contacts {
        kontakt: held,
        agencies: team.agencies.clone(),
        lists: team.lists.clone(),
    };

    files::encode_toml(path, &file).map(Some)
}

/// The entries of `kontakte.toml`, by person id: everyone with a contact, an agency, details or
/// a blocked time.
fn entries(team: &Team) -> Vec<Entry> {
    let reachable = team.contacts.iter().filter(|(_, c)| !c.is_empty());
    let described = team.details.iter().filter(|(_, d)| !d.is_empty());
    let away = team.blocked.iter().filter(|(_, b)| !b.is_empty());
    let persons: BTreeSet<&String> = reachable
        .map(|(p, _)| p)
        .chain(described.map(|(p, _)| p))
        .chain(away.map(|(p, _)| p))
        .chain(team.agency_of.keys())
        .collect();

    persons
        .into_iter()
        .map(|person| Entry {
            person: person.clone(),
            contact: team.contacts.get(person).cloned().unwrap_or_default(),
            agency: team.agency_of.get(person).cloned(),
            details: team.details.get(person).cloned().unwrap_or_default(),
            blocked: team.blocked.get(person).cloned().unwrap_or_default(),
        })
        .collect()
}
