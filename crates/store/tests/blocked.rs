//! Blocked times (N-51): a person's in `kontakte.toml`, a location's in `drehorte/<id>.toml`;
//! files without any stay as they were.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_model::{Blocked, Contact, Location, Person, Project};
use klappe_store::{load, save, StoreError};

const CONTACTS: &str = "[[kontakt]]\nperson = \"p1\"\nphone = \"0151 1234\"\n";
const LOCATION: &str = "drehorte/villa.toml";

fn dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);

    dir
}

fn time(from: &str, to: &str, title: &str) -> Blocked {
    Blocked {
        from: from.into(),
        to: to.into(),
        title: title.into(),
        ..Blocked::default()
    }
}

/// Two persons, `p1` with a phone, and the location `villa`; no blocked times.
fn project() -> Project {
    let mut project = Project::new("T");
    project.team.persons = ["p1", "p2"]
        .map(|id| Person {
            id: id.into(),
            name: id.into(),
            department: None,
            function: String::new(),
            agency: String::new(),
        })
        .into();
    project.team.contacts.insert(
        "p1".into(),
        Contact {
            phone: "0151 1234".into(),
            ..Contact::default()
        },
    );
    project.locations = vec![Location {
        id: "villa".into(),
        name: "Villa".into(),
        profile: Default::default(),
        photos: Vec::new(),
        blocked: Vec::new(),
        site: None,
        set: Default::default(),
    }];

    project
}

fn blocked_project() -> Project {
    let mut project = project();
    let hours = Blocked {
        start: Some("10:00".into()),
        end: Some("12:00".into()),
        ..time("2027-03-15", "2027-03-16", "Führung")
    };
    project.locations[0].blocked = vec![hours];
    for person in ["p1", "p2"] {
        let theatre = time("2027-03-30", "2027-04-02", "Theater Hamburg");
        project.team.blocked.insert(person.into(), vec![theatre]);
    }

    project
}

/// Both owners' times come back; a person with nothing but times keeps an entry and gets no
/// contact; titles stay out of `personen.toml`.
#[test]
fn blocked_times_survive_a_save() {
    let dir = dir("blocked-roundtrip");
    let project = blocked_project();

    save(&dir, &project, None).unwrap();
    let loaded = load(&dir).unwrap().project;

    assert_eq!(loaded.team, project.team);
    assert_eq!(loaded.locations, project.locations);
    let contacts = fs::read_to_string(dir.join("kontakte.toml")).unwrap();
    assert!(contacts.contains("[[kontakt.sperrzeit]]"), "{contacts}");
    assert!(contacts.contains("Theater Hamburg"));
    let people = fs::read_to_string(dir.join("personen.toml")).unwrap();
    assert!(!people.contains("Theater"));
    let villa = fs::read_to_string(dir.join(LOCATION)).unwrap();
    assert!(villa.contains("[[sperrzeit]]"), "{villa}");
    assert!(villa.contains("start = \"10:00\""));
}

/// Without blocked times the files are what they were before there were any.
#[test]
fn old_files_stay_byte_for_byte() {
    let dir = dir("blocked-old");
    save(&dir, &project(), None).unwrap();
    assert_eq!(
        fs::read_to_string(dir.join("kontakte.toml")).unwrap(),
        CONTACTS
    );
    let villa = fs::read(dir.join(LOCATION)).unwrap();
    assert!(!String::from_utf8_lossy(&villa).contains("sperrzeit"));

    let loaded = load(&dir).unwrap().project;
    save(&dir, &loaded, None).unwrap();

    assert_eq!(
        fs::read_to_string(dir.join("kontakte.toml")).unwrap(),
        CONTACTS
    );
    assert_eq!(fs::read(dir.join(LOCATION)).unwrap(), villa);
}

/// An end before the beginning, a day that does not exist or half a time does not load.
#[test]
fn a_span_that_ends_before_it_begins_does_not_load() {
    let dir = dir("blocked-invalid");
    let bad = [
        "from = \"2027-03-15\"\nto = \"2027-03-14\"\n",
        "from = \"2027-02-30\"\nto = \"2027-03-14\"\n",
        "from = \"2027-03-15\"\nto = \"2027-03-15\"\nstart = \"10:00\"\n",
        "from = \"2027-03-15\"\nto = \"2027-03-15\"\nstart = \"12:00\"\nend = \"10:00\"\n",
    ];

    for entry in bad {
        save(&dir, &project(), None).unwrap();
        let contacts = format!("{CONTACTS}\n[[kontakt.sperrzeit]]\n{entry}");
        fs::write(dir.join("kontakte.toml"), contacts).unwrap();
        assert!(
            matches!(load(&dir), Err(StoreError::Parse { .. })),
            "{entry}"
        );

        save(&dir, &project(), None).unwrap();
        let villa = fs::read_to_string(dir.join(LOCATION)).unwrap();
        fs::write(
            dir.join(LOCATION),
            format!("{villa}\n[[sperrzeit]]\n{entry}"),
        )
        .unwrap();
        assert!(
            matches!(load(&dir), Err(StoreError::Parse { .. })),
            "{entry}"
        );
    }

    let mut wrong = project();
    let backwards = time("2027-03-15", "2027-03-14", "");
    wrong.team.blocked.insert("p1".into(), vec![backwards]);
    assert!(matches!(
        save(&dir, &wrong, None),
        Err(StoreError::Parse { .. })
    ));
}
