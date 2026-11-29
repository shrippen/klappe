//! A new name of the book is taken without a question unless it could be mixed up with
//! another (DATENMODELL principle 6): it becomes a character or a scripted location. Settled
//! at import, save and take-over, never while typing, as one undo step.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_model::{Character, FigureColor, Place, Project};
use klappe_services::{Language, OnOutside, ProjectEdit, Session};

/// Clear: ANNA, BERT, GAST 1, GAST 2 (neither contains the other), HOF, KELLER.
/// Similar: MAX and MAX JUNIOR, SAAL and SAAL NEBEN.
const BOOK: &str = "INT. SAAL - TAG\n\nANNA\nHallo.\n\nBERT\nHi.\n\nMAX\nJa.\n\n\
MAX JUNIOR\nNein.\n\nGAST 1\nEins.\n\nGAST 2\nZwei.\n\nEXT. HOF - NACHT\n\nEin Hund.\n\n\
INT. SAAL NEBEN - TAG\n\nStille.\n\nINT. KELLER - NACHT\n\nDunkel.\n";

const SIMILAR_FIGURES: [&str; 2] = ["MAX", "MAX JUNIOR"];
const SIMILAR_PLACES: [&str; 2] = ["SAAL", "SAAL NEBEN"];

/// An empty project and the file with the book.
fn empty(name: &str) -> (Session, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let file = base.join("buch.fountain");
    fs::write(&file, BOOK).unwrap();
    let session = Session::create(&base.join("projekt"), "Film", Language::German).unwrap();

    (session, file)
}

fn imported(name: &str) -> Session {
    let (mut s, file) = empty(name);
    s.import_script(&file).unwrap();

    s
}

fn figure_names(s: &Session) -> Vec<String> {
    s.project()
        .characters
        .iter()
        .map(|c| c.name.clone())
        .collect()
}

fn place_names(s: &Session) -> Vec<String> {
    s.places().iter().map(|p| p.name.clone()).collect()
}

fn asked_figures(s: &Session) -> Vec<String> {
    s.pending_figures().iter().map(|p| p.name.clone()).collect()
}

fn asked_places(s: &Session) -> Vec<String> {
    s.pending_places().iter().map(|p| p.name.clone()).collect()
}

fn character(id: &str, name: &str, aliases: &[&str]) -> Character {
    Character {
        id: id.into(),
        name: name.into(),
        short: id.to_uppercase(),
        color: FigureColor::Red,
        group: None,
        size_m: None,
        aliases: aliases.iter().map(|a| (*a).into()).collect(),
    }
}

/// A saved project with these characters and places and the book.
fn make(name: &str, characters: Vec<Character>, places: Vec<Place>) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.characters = characters;
    klappe_store::save(&dir, &project, Some(BOOK)).unwrap();
    klappe_store::save_places(&dir, &places).unwrap();

    Session::open(&dir).unwrap()
}

#[test]
fn an_empty_project_takes_the_clear_names_and_asks_the_similar_ones() {
    let s = imported("settle-import");

    assert_eq!(figure_names(&s), ["Anna", "Bert", "Gast 1", "Gast 2"]);
    assert_eq!(asked_figures(&s), SIMILAR_FIGURES);
    assert_eq!(place_names(&s), ["HOF", "KELLER"]);
    assert_eq!(asked_places(&s), SIMILAR_PLACES);
}

#[test]
fn the_names_are_in_the_files_at_once() {
    let s = imported("settle-files");

    let saved = klappe_store::load(s.dir()).unwrap().project;
    assert_eq!(saved.characters.len(), 4);
    assert_eq!(klappe_store::load_places(s.dir()).unwrap().len(), 2);
}

#[test]
fn a_cue_similar_to_a_character_of_the_project_is_asked() {
    let mut s = make(
        "settle-known",
        vec![
            character("anna", "Anna", &[]),
            character("bert", "Bert", &[]),
            character("junior", "Junior", &["MAX JUNIOR"]),
        ],
        Vec::new(),
    );

    s.save(OnOutside::Overwrite).unwrap();

    // MAX lies inside the alias MAX JUNIOR; everyone is cued, so nothing is unused.
    assert_eq!(asked_figures(&s), ["MAX"]);
    assert_eq!(
        figure_names(&s),
        ["Anna", "Bert", "Junior", "Gast 1", "Gast 2"]
    );
}

#[test]
fn an_unused_character_keeps_every_question() {
    let mut s = make(
        "settle-unused-figure",
        vec![character("dora", "Dora", &[])],
        Vec::new(),
    );

    s.save(OnOutside::Overwrite).unwrap();

    assert_eq!(figure_names(&s), ["Dora"]);
    assert_eq!(asked_figures(&s).len(), 6);
    // The places are not held back by it.
    assert_eq!(place_names(&s), ["HOF", "KELLER"]);
}

#[test]
fn an_unused_place_keeps_every_question() {
    let place = Place {
        id: "alt".into(),
        name: "BURGHOF".into(),
        variants: Vec::new(),
        location: None,
    };
    let mut s = make("settle-unused-place", Vec::new(), vec![place]);

    s.save(OnOutside::Overwrite).unwrap();

    assert_eq!(place_names(&s), ["BURGHOF"]);
    assert_eq!(asked_places(&s).len(), 4);
    assert_eq!(figure_names(&s), ["Anna", "Bert", "Gast 1", "Gast 2"]);
}

#[test]
fn typing_makes_nothing() {
    let (mut s, _) = empty("settle-typing");

    s.set_script_text(BOOK);

    assert!(s.project().characters.is_empty());
    assert!(s.places().is_empty());
    assert_eq!(asked_figures(&s).len(), 6);
    assert_eq!(asked_places(&s).len(), 4);
}

#[test]
fn a_save_settles_what_typing_left_open() {
    let (mut s, _) = empty("settle-save");
    s.set_script_text(BOOK);

    s.save(OnOutside::Overwrite).unwrap();

    assert_eq!(figure_names(&s), ["Anna", "Bert", "Gast 1", "Gast 2"]);
    assert_eq!(place_names(&s), ["HOF", "KELLER"]);
    let again = Session::open(s.dir()).unwrap();
    assert_eq!(asked_figures(&again), SIMILAR_FIGURES);
}

#[test]
fn a_book_saved_by_itself_settles_too() {
    let (mut s, _) = empty("settle-save-script");
    s.set_script_text(BOOK);

    s.save_script(OnOutside::Overwrite).unwrap();

    assert_eq!(figure_names(&s).len(), 4);
    assert_eq!(place_names(&s).len(), 2);
}

#[test]
fn a_book_changed_outside_is_settled_when_taken() {
    let (mut s, _) = empty("settle-outside");
    s.save(OnOutside::Overwrite).unwrap();
    fs::write(s.dir().join("drehbuch.fountain"), BOOK).unwrap();

    s.check().unwrap();

    assert_eq!(figure_names(&s).len(), 4);
    assert_eq!(place_names(&s).len(), 2);
}

#[test]
fn one_undo_takes_the_whole_batch_back_and_the_questions_return() {
    let mut s = imported("settle-undo");
    assert!(s.undo_is_answer());

    s.undo();
    s.save_answer_step().unwrap();

    assert!(s.project().characters.is_empty());
    assert!(s.places().is_empty());
    assert_eq!(asked_figures(&s).len(), 6);
    assert_eq!(asked_places(&s).len(), 4);
    assert!(klappe_store::load(s.dir())
        .unwrap()
        .project
        .characters
        .is_empty());
    assert!(klappe_store::load_places(s.dir()).unwrap().is_empty());

    s.redo();
    s.save_answer_step().unwrap();

    assert_eq!(figure_names(&s).len(), 4);
    assert_eq!(klappe_store::load_places(s.dir()).unwrap().len(), 2);
}

#[test]
fn a_removed_character_the_book_cues_does_not_come_back() {
    let mut s = imported("settle-removed");
    s.edit_project(ProjectEdit::RemoveCharacter { id: "anna".into() })
        .unwrap();

    s.save(OnOutside::Overwrite).unwrap();

    assert_eq!(figure_names(&s), ["Bert", "Gast 1", "Gast 2"]);
    assert_eq!(s.project().not_figures, ["ANNA"]);
    let again = Session::open(s.dir()).unwrap();
    assert_eq!(figure_names(&again), ["Bert", "Gast 1", "Gast 2"]);
}

#[test]
fn a_removed_character_takes_its_aliases_the_book_cues_along() {
    let mut s = make(
        "settle-removed-alias",
        vec![
            character("anna", "Anna", &["MAX"]),
            character("bert", "Bert", &[]),
        ],
        Vec::new(),
    );
    s.edit_project(ProjectEdit::RemoveCharacter { id: "anna".into() })
        .unwrap();

    assert_eq!(s.project().not_figures, ["ANNA", "MAX"]);
}

#[test]
fn removing_a_character_the_book_does_not_cue_records_nothing() {
    let mut s = make(
        "settle-removed-free",
        vec![character("dora", "Dora", &[])],
        Vec::new(),
    );

    s.edit_project(ProjectEdit::RemoveCharacter { id: "dora".into() })
        .unwrap();

    assert!(s.project().not_figures.is_empty());
}
