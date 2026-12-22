//! The team (DATENMODELL §3): `personen.toml` (persons, casting, whether the cast numbers are
//! locked) and `kontakte.toml` (how to reach the persons and when they cannot be had, a file of
//! its own for the rights of DATENMODELL §10). Both are optional.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use klappe_model::{Blocked, Casting, Contact, Person, Team};
use serde::{Deserialize, Serialize};

use crate::files;
use crate::{OptionalFile, StoreError, CONTACTS_FILE, PEOPLE_FILE};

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
}

/// One `[[kontakt]]`: the contact of a person and, below it, the times they cannot be had.
#[derive(Serialize, Deserialize)]
struct Entry {
    person: String,
    #[serde(flatten)]
    contact: Contact,
    #[serde(default, rename = "sperrzeit", skip_serializing_if = "Vec::is_empty")]
    blocked: Vec<Blocked>,
}

/// The team of the folder `dir`; ids that name no person or character are left in.
pub(crate) fn load(dir: &Path) -> Result<Team, StoreError> {
    let mut team = Team::default();

    let path = dir.join(PEOPLE_FILE);
    if files::exists(&path)? {
        let people: People = files::read_toml(&path)?;
        check_people(&people.person, &people.besetzung)
            .map_err(|message| StoreError::Parse { path, message })?;
        team.persons = people.person;
        team.castings = people.besetzung;
        team.numbers_locked = people.numbers_locked;
    }

    let path = dir.join(CONTACTS_FILE);
    if files::exists(&path)? {
        let contacts: Contacts = files::read_toml(&path)?;
        let entries: Vec<&str> = contacts.kontakt.iter().map(|e| e.person.as_str()).collect();
        let checked = check_ids(&entries).and_then(|()| check_entries(&contacts.kontakt));
        checked.map_err(|message| StoreError::Parse { path, message })?;

        for entry in contacts.kontakt {
            if !entry.blocked.is_empty() {
                team.blocked.insert(entry.person.clone(), entry.blocked);
            }
            // A person kept only for blocked times has no contact.
            if !entry.contact.is_empty() {
                team.contacts.insert(entry.person, entry.contact);
            }
        }
    }

    Ok(team)
}

/// Ids are not empty and used once; one casting per character; a stored number is above 0 and
/// belongs to one character.
fn check_people(persons: &[Person], castings: &[Casting]) -> Result<(), String> {
    let ids: Vec<&str> = persons.iter().map(|p| p.id.as_str()).collect();
    check_ids(&ids)?;

    let characters: Vec<&str> = castings.iter().map(|c| c.character.as_str()).collect();
    check_ids(&characters)?;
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

fn check_ids(ids: &[&str]) -> Result<(), String> {
    let mut seen = HashSet::new();

    for id in ids {
        if id.trim().is_empty() {
            return Err("an entry has no id".into());
        }
        if !seen.insert(*id) {
            return Err(format!("{id}: the id is used twice"));
        }
    }

    Ok(())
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
    let held = entries(team);
    let contacts = match held.is_empty() {
        true => None,
        false => {
            check_entries(&held).map_err(|message| StoreError::Parse {
                path: contacts_path.clone(),
                message,
            })?;
            Some(files::encode_toml(
                &contacts_path,
                &Contacts { kontakt: held },
            )?)
        }
    };

    Ok(vec![(path, people), (contacts_path, contacts)])
}

/// The entries of `kontakte.toml`, by person id: everyone with a contact or a blocked time.
fn entries(team: &Team) -> Vec<Entry> {
    let reachable = team.contacts.iter().filter(|(_, c)| !c.is_empty());
    let away = team.blocked.iter().filter(|(_, b)| !b.is_empty());
    let persons: BTreeSet<&String> = reachable
        .map(|(p, _)| p)
        .chain(away.map(|(p, _)| p))
        .collect();

    persons
        .into_iter()
        .map(|person| Entry {
            person: person.clone(),
            contact: team.contacts.get(person).cloned().unwrap_or_default(),
            blocked: team.blocked.get(person).cloned().unwrap_or_default(),
        })
        .collect()
}
