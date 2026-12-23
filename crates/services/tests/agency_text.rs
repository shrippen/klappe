//! N-54: older files hold the agency as a text of the person. No agency is lost when another
//! program changes `kontakte.toml` or `personen.toml` before the first save.
#![allow(clippy::unwrap_used)]

// Only a part of the shared helpers is used here.
#[allow(dead_code)]
mod team_common;

use std::path::{Path, PathBuf};

use klappe_model::Project;
use klappe_services::{Contact, OnOutside, Saved, Session, TeamEdit};
use team_common::{dir_of, set_contact, team};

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

/// What another program, e.g. an older Klappe, does before the save.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Outer {
    /// The agency text of Ole.
    Agency,
    Function,
    /// A person with an agency text of their own.
    Person,
    /// Git conflict marks in `kontakte.toml`, beside a new function.
    Unreadable,
}

/// What the session did to `kontakte.toml` before that.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mine {
    Nothing,
    Phone,
    Removed,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    TakeOver,
    Overwrite,
    SaveUnchecked,
}

const OUTER: [Outer; 4] = [
    Outer::Agency,
    Outer::Function,
    Outer::Person,
    Outer::Unreadable,
];
const MINE: [Mine; 3] = [Mine::Nothing, Mine::Phone, Mine::Removed];
const ACTS: [Act; 3] = [Act::TakeOver, Act::Overwrite, Act::SaveUnchecked];
const NEW_PERSON: &str = "\n[[person]]\nid = \"p4\"\nname = \"Neu\"\nagency = \"Komet\"\n";

fn outer_change(dir: &Path, outer: Outer) {
    let with_function = OLD_PEOPLE.replace("name = \"Ole\"", "name = \"Ole\"\nfunction = \"Ton\"");
    let people = match outer {
        Outer::Agency => OLD_PEOPLE.replace("Funke", "Stern"),
        Outer::Person => format!("{OLD_PEOPLE}{NEW_PERSON}"),
        Outer::Function | Outer::Unreadable => with_function,
    };
    write(dir, PEOPLE, &people);
    if outer == Outer::Unreadable {
        write(dir, CONTACTS, &format!("<<<<<<< HEAD\n{OLD_CONTACTS}"));
    }
}

fn own_change(s: &mut Session, mine: Mine) {
    match mine {
        Mine::Nothing => {}
        Mine::Phone => {
            let contact = Contact {
                phone: "0170".into(),
                ..Contact::default()
            };
            set_contact(s, "p1", contact);
        }
        Mine::Removed => {
            let id = s.project().team.agency_for("p3").unwrap().id.clone();
            team(s, TeamEdit::RemoveAgency { id });
        }
    }
}

fn files(dir: &Path) -> [String; 2] {
    [PEOPLE, CONTACTS].map(|name| std::fs::read_to_string(dir.join(name)).unwrap())
}

/// What a saved folder holds: Ines' phone, Ole's agency and function, the fourth person's
/// agency.
fn held(dir: &Path) -> (String, String, String, Option<String>) {
    let s = Session::open(dir).unwrap();
    let team = &s.project().team;
    let agency = |id: &str| {
        team.agency_for(id)
            .map(|a| a.name.clone())
            .unwrap_or_default()
    };

    (
        phone(&s).to_owned(),
        agency("p3"),
        team.person("p3").unwrap().function.clone(),
        team.person("p4").map(|_| agency("p4")),
    )
}

/// What the folder holds when the save went through. A conflict was then answered with the
/// session's version of `kontakte.toml`; an unreadable file without own change is written
/// over as a whole.
fn expected(outer: Outer, mine: Mine) -> (String, String, String, Option<String>) {
    let conflict = asked(outer, mine);
    let lost = outer == Outer::Unreadable && mine == Mine::Nothing;
    let phone = if mine == Mine::Phone { "0170" } else { "0151" };
    let agency = match mine {
        Mine::Removed => "",
        _ if outer == Outer::Agency && !conflict => "Stern",
        _ => "Funke",
    };
    let function = match outer {
        Outer::Function => "Ton",
        Outer::Unreadable if !lost => "Ton",
        _ => "",
    };
    let new = (outer == Outer::Person).then(|| if conflict { "" } else { "Komet" }.to_owned());

    (phone.into(), agency.into(), function.into(), new)
}

/// Whether the outside change meets one of the session's in `kontakte.toml`.
fn asked(outer: Outer, mine: Mine) -> bool {
    outer != Outer::Function && mine != Mine::Nothing
}

fn case(outer: Outer, mine: Mine, act: Act) {
    let name = format!("agency-{outer:?}-{mine:?}-{act:?}").to_lowercase();
    let dir = old_folder(&name);
    let mut s = Session::open(&dir).unwrap();
    own_change(&mut s, mine);
    outer_change(&dir, outer);
    let outside = files(&dir);
    let unreadable = outer == Outer::Unreadable && mine == Mine::Nothing;

    if act == Act::TakeOver {
        let both = s.check().map(|found| !found.both.is_empty());
        assert_eq!(
            both.ok(),
            (!unreadable).then(|| asked(outer, mine)),
            "{name}"
        );
    }
    if act != Act::Overwrite && (unreadable || asked(outer, mine)) {
        // Asked, or refused, again and again; nothing is written.
        for _ in 0..2 {
            let saved = s.save(OnOutside::Ask).ok();
            assert_eq!(saved, (!unreadable).then_some(Saved::Conflict), "{name}");
        }
        assert_eq!(files(&dir), outside, "{name}");
        return;
    }

    let on = match act {
        Act::Overwrite => OnOutside::Overwrite,
        _ => OnOutside::Ask,
    };
    assert_eq!(s.save(on).unwrap(), Saved::Done, "{name}");
    assert_eq!(held(&dir), expected(outer, mine), "{name}");
}

/// Every outside change against every own one and every way to save: no value goes without a
/// question.
#[test]
fn no_value_is_lost_without_a_question() {
    let mut failed = Vec::new();
    for outer in OUTER {
        for mine in MINE {
            for act in ACTS {
                if std::panic::catch_unwind(|| case(outer, mine, act)).is_err() {
                    failed.push((outer, mine, act));
                }
            }
        }
    }

    assert!(failed.is_empty(), "{failed:?}");
}
