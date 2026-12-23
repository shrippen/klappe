//! N-54: older files hold the agency as a text of the person. No agency is lost when another
//! program changes `kontakte.toml` or `personen.toml` before the first save.
#![allow(clippy::unwrap_used)]

// Only a part of the shared helpers is used here.
#[allow(dead_code)]
mod team_common;

use std::path::{Path, PathBuf};

use klappe_model::Project;
use klappe_services::{OnOutside, Saved, Session, TeamEdit};
use team_common::{dir_of, team};

const PEOPLE: &str = "personen.toml";
const CONTACTS: &str = "kontakte.toml";
const OLD_PEOPLE: &str = "[[person]]\nid = \"p1\"\nname = \"Ines\"\nagency = \"Nordlicht\"\n\n\
    [[person]]\nid = \"p2\"\nname = \"Jo\"\nagency = \"Nordlicht\"\n\n\
    [[person]]\nid = \"p3\"\nname = \"Ole\"\nagency = \"Funke\"\n";
const OLD_CONTACTS: &str = "[[kontakt]]\nperson = \"p1\"\nphone = \"0151\"\n";

/// Whether the session changed the persons before the change outside.
#[derive(Clone, Copy, PartialEq)]
enum Own {
    None,
    NewPerson,
}

/// What another program, e.g. an older Klappe, changes.
#[derive(Clone, Copy, PartialEq)]
enum Change {
    Phone,
    Function,
    Both,
}

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).unwrap();
}

fn old_folder(name: &str) -> PathBuf {
    let dir = dir_of(name);
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, CONTACTS, OLD_CONTACTS);

    dir
}

fn change_outside(dir: &Path, change: Change) {
    if change != Change::Function {
        write(dir, CONTACTS, &OLD_CONTACTS.replace("0151", "0170"));
    }
    if change != Change::Phone {
        let people = OLD_PEOPLE.replace("name = \"Ole\"", "name = \"Ole\"\nfunction = \"Ton\"");
        write(dir, PEOPLE, &people);
    }
}

fn agencies(s: &Session) -> Vec<String> {
    ["p1", "p2", "p3"]
        .map(|id| {
            let agency = s.project().team.agency_for(id);
            agency.map(|a| a.name.clone()).unwrap_or_default()
        })
        .into()
}

/// Opens the old folder, lets another program change it and saves: every agency, the change
/// and the assignment are in the files afterwards.
fn take_over(name: &str, own: Own, change: Change, on: OnOutside) -> Session {
    let dir = old_folder(name);
    let mut s = Session::open(&dir).unwrap();
    if own == Own::NewPerson {
        s.add_person("Neu", None).unwrap();
    }

    change_outside(&dir, change);
    s.check().unwrap();
    assert_eq!(agencies(&s), ["Nordlicht", "Nordlicht", "Funke"], "{name}");
    assert!(!s.can_undo() || change == Change::Function && own == Own::NewPerson);
    assert_eq!(s.save(on).unwrap(), Saved::Done, "{name}");

    let again = Session::open(&dir).unwrap();
    assert_eq!(
        agencies(&again),
        ["Nordlicht", "Nordlicht", "Funke"],
        "{name}"
    );
    let persons = if own == Own::NewPerson { 4 } else { 3 };
    assert_eq!(again.project().team.persons.len(), persons, "{name}");

    again
}

fn phone(s: &Session) -> &str {
    &s.project().team.contacts["p1"].phone
}

#[test]
fn contacts_changed_outside_keep_the_agencies() {
    for (name, own) in [
        ("agency-phone", Own::None),
        ("agency-phone-own", Own::NewPerson),
    ] {
        let again = take_over(name, own, Change::Phone, OnOutside::Ask);

        assert_eq!(phone(&again), "0170");
    }
}

#[test]
fn persons_changed_outside_keep_the_agencies() {
    let again = take_over(
        "agency-function",
        Own::None,
        Change::Function,
        OnOutside::Ask,
    );
    assert_eq!(again.project().team.person("p3").unwrap().function, "Ton");

    // Both sides changed `personen.toml`: asked, and the session's version wins.
    take_over(
        "agency-function-own",
        Own::NewPerson,
        Change::Function,
        OnOutside::Overwrite,
    );
}

#[test]
fn both_files_changed_outside_keep_the_agencies() {
    let again = take_over("agency-both", Own::None, Change::Both, OnOutside::Ask);
    assert_eq!(phone(&again), "0170");
    assert_eq!(again.project().team.person("p3").unwrap().function, "Ton");

    let again = take_over(
        "agency-both-own",
        Own::NewPerson,
        Change::Both,
        OnOutside::Overwrite,
    );
    assert_eq!(phone(&again), "0170");
}

/// An agency the session took away does not come back from the old text.
#[test]
fn a_removed_agency_stays_removed_after_a_take_over() {
    let dir = old_folder("agency-removed");
    let mut s = Session::open(&dir).unwrap();
    let funke = s.project().team.agency_for("p3").unwrap().id.clone();
    team(&mut s, TeamEdit::RemoveAgency { id: funke });

    change_outside(&dir, Change::Function);
    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Done);

    let again = Session::open(&dir).unwrap();
    assert_eq!(agencies(&again), ["Nordlicht", "Nordlicht", ""]);
    assert_eq!(again.project().team.person("p3").unwrap().function, "Ton");
}
