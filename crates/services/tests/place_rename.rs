//! A scripted location renamed in the book too (K-30): every heading it is called by, one undo
//! step for the list and the text.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{Place, Project};
use klappe_services::{Language, OnOutside, PlaceEdit, SceneStatus, Session};

const BOOK: &str = "INT. SÄNGERSAAL – TAG [[Hell]] #1#\n\nAnna.\n\n\
EXT. HOF – NACHT #2#\n\nEin Hund.\n\n\
INNEN SAENGERSAAL - NACHT #3#\n\nStille.\n\n\
INT./EXT. sängersaal #4#\n\nText.\n\n";

const RENAMED: &str = "INT. FESTSAAL – TAG [[Hell]] #1#\n\nAnna.\n\n\
EXT. HOF – NACHT #2#\n\nEin Hund.\n\n\
INNEN FESTSAAL - NACHT #3#\n\nStille.\n\n\
INT./EXT. FESTSAAL #4#\n\nText.\n\n";

fn place(id: &str, name: &str, variants: &[&str]) -> Place {
    Place {
        id: id.into(),
        name: name.into(),
        variants: variants.iter().map(|v| (*v).into()).collect(),
        location: None,
        group: None,
    }
}

fn open(name: &str) -> Session {
    let dir: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    klappe_store::save(&dir, &Project::new("Test"), Some(BOOK)).unwrap();
    let places = [
        place("saal", "SÄNGERSAAL", &["SAENGERSAAL"]),
        place("hof", "HOF", &[]),
    ];
    klappe_store::save_places(&dir, &places).unwrap();

    Session::open(&dir).unwrap()
}

fn edit(name: &str) -> PlaceEdit {
    PlaceEdit {
        name: name.into(),
        variants: vec!["ignored".into()],
        location: None,
        group: None,
    }
}

#[test]
fn every_spelling_becomes_the_new_name_and_the_rest_of_the_head_stays() {
    let mut s = open("rename-book");
    assert_eq!(s.overview().places[0].headings, 3);

    let count = s.edit_place_in_book("saal", &edit("FESTSAAL")).unwrap();

    assert_eq!(count, 3);
    assert_eq!(s.script_text(), RENAMED);
    assert_eq!(s.places()[0], place("saal", "FESTSAAL", &[]));
    assert_eq!(s.places()[1], place("hof", "HOF", &[]));
    // The register follows the text, and nothing is asked.
    assert!(s.pending_places().is_empty());
    let headings: Vec<&str> = s
        .project()
        .scenes
        .iter()
        .map(|c| c.heading.as_str())
        .collect();
    assert!(
        headings.iter().all(|h| !h.contains("SÄNGERSAAL")),
        "{headings:?}"
    );
    assert!(
        headings.contains(&"INT. FESTSAAL – TAG [[Hell]]"),
        "{headings:?}"
    );
    assert_eq!(s.overview().places[0].headings, 3);
}

#[test]
fn one_undo_takes_back_the_list_and_the_book() {
    let mut s = open("rename-undo");
    s.edit_place_in_book("saal", &edit("FESTSAAL")).unwrap();

    s.undo();
    s.save_answer_step().unwrap();

    assert_eq!(s.script_text(), BOOK);
    assert_eq!(s.places()[0], place("saal", "SÄNGERSAAL", &["SAENGERSAAL"]));
    let disk = klappe_store::load_places(
        Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("rename-undo")
            .as_path(),
    )
    .unwrap();
    assert_eq!(disk[0], place("saal", "SÄNGERSAAL", &["SAENGERSAAL"]));
    assert!(!s.can_undo());

    s.redo();
    s.save_answer_step().unwrap();

    assert_eq!(s.script_text(), RENAMED);
    assert_eq!(s.places()[0], place("saal", "FESTSAAL", &[]));
}

#[test]
fn without_the_tick_the_book_stays_as_it_is() {
    let mut s = open("rename-list");

    s.edit_place("saal", &edit_list("FESTSAAL")).unwrap();

    assert_eq!(s.script_text(), BOOK);
    // The old name stays as a spelling, as it always did.
    assert_eq!(s.places()[0].name, "FESTSAAL");
    assert!(s.places()[0].variants.contains(&"SÄNGERSAAL".to_owned()));
}

fn edit_list(name: &str) -> PlaceEdit {
    PlaceEdit {
        name: name.into(),
        variants: vec!["SÄNGERSAAL".into(), "SAENGERSAAL".into()],
        location: None,
        group: None,
    }
}

#[test]
fn a_name_of_another_place_is_refused_and_nothing_changes() {
    let mut s = open("rename-taken");

    assert!(s.edit_place_in_book("saal", &edit("hof")).is_err());

    assert_eq!(s.script_text(), BOOK);
    assert!(!s.can_undo());
}

#[test]
fn the_changed_heads_are_a_revision_after_a_lock() {
    let mut s = open("rename-revision");
    s.lock_version("Drehfassung", Language::English, OnOutside::Ask)
        .unwrap();

    s.edit_place_in_book("saal", &edit("FESTSAAL")).unwrap();

    let kinds: Vec<SceneStatus> = s
        .revision()
        .unwrap()
        .scenes
        .iter()
        .map(|d| d.status)
        .collect();
    assert_eq!(
        kinds,
        [
            SceneStatus::Changed,
            SceneStatus::Same,
            SceneStatus::Changed,
            SceneStatus::Changed
        ]
    );
}

#[test]
fn renaming_in_the_book_keeps_a_group_set_by_hand() {
    let mut s = open("rename-book-group");
    let edit = PlaceEdit {
        group: Some("BURG".into()),
        ..edit("FESTSAAL")
    };

    s.edit_place_in_book("saal", &edit).unwrap();

    assert_eq!(s.places()[0].group.as_deref(), Some("BURG"));
}
