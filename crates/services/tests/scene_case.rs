//! The case of a scene number is style: the register, the Sperrstand and the alignment treat
//! "12a" and "12A" as one number.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, FloorPlan, Kind, Project, Scene, SceneNumbering, ScriptLanguage};
use klappe_services::{OnOutside, Session};

const SAAL: &str = "INT. SAAL – TAG";
const HOF: &str = "INT. HOF – NACHT";

fn saal(number: &str) -> String {
    format!("{SAAL} #{number}#\n\nAnna betritt den Saal.\n\nANNA\nGuten Tag, ist hier jemand?\n\n")
}

fn hof(number: &str) -> String {
    format!("{HOF} #{number}#\n\nEin Hund bellt im Hof.\n\nBERT\nSei still, du Köter.\n\n")
}

fn entry(id: &str, number: &str, heading: &str) -> Scene {
    Scene {
        id: id.into(),
        kind: Kind::Scene,
        number: number.into(),
        heading: heading.into(),
        plans: vec![FloorPlan::new("plan-a", "Plan A")],
        ..Scene::default()
    }
}

/// A locked project with these entries (no prints yet) and this book.
fn make(name: &str, entries: Vec<Scene>, book: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.script.scene_numbering = SceneNumbering::Locked;
    project.script.language = Some(ScriptLanguage::De);
    project.scenes = entries;
    klappe_store::save(&dir, &project, Some(book)).unwrap();

    dir
}

fn scene<'a>(s: &'a Session, id: &str) -> &'a Scene {
    s.project().scenes.iter().find(|x| x.id == id).unwrap()
}

/// First run: the entry "2A" and the heading of the book's "2a" agree, so they are matched.
#[test]
fn a_first_run_matches_numbers_of_another_case() {
    let entries = vec![entry("aaaa", "1", SAAL), entry("bbbb", "2A", HOF)];
    let dir = make("case-first", entries, &(saal("1") + &hof("2a")));

    let s = Session::open(&dir).unwrap();

    assert!(s.pending_scenes().is_empty());
    assert!(!scene(&s, "bbbb").prints.is_empty());
    assert_eq!(scene(&s, "bbbb").state, BookState::InBook);
}

/// The register carries "2a" and "2A" for the same heading: neither takes the book's scene
/// on the number alone, as with any two entries of one number.
#[test]
fn entries_of_one_number_in_two_cases_are_twins() {
    let entries = vec![
        entry("aaaa", "1", SAAL),
        entry("bbbb", "2a", HOF),
        entry("cccc", "2A", HOF),
    ];
    let dir = make("case-twins", entries, &(saal("1") + &hof("2a")));

    let s = Session::open(&dir).unwrap();

    assert!(scene(&s, "bbbb").prints.is_empty());
    assert!(scene(&s, "cccc").prints.is_empty());
}

/// The Sperrstand knows "2A"; the book now has the scene and a copy, both as "2a". The
/// scene of the register keeps its number, the copy is inserted.
#[test]
fn the_lock_finds_its_holder_in_another_case() {
    let entries = vec![entry("aaaa", "1", SAAL), entry("bbbb", "2A", HOF)];
    let dir = make("case-lock", entries, &(saal("1") + &hof("2A")));
    Session::open(&dir)
        .unwrap()
        .save(OnOutside::Overwrite)
        .unwrap();

    let copy = hof("2a").replace("Hund bellt", "Pferd wiehert");
    let mut s = Session::open(&dir).unwrap();
    s.set_script_text(&(saal("1") + &hof("2a") + &copy));
    s.answer_book("bbbb", 0).unwrap();
    s.save_script(OnOutside::Overwrite).unwrap();

    let text = std::fs::read_to_string(dir.join("drehbuch.fountain")).unwrap();
    assert_eq!(text.to_lowercase().matches("#2a#").count(), 1, "{text}");
}
