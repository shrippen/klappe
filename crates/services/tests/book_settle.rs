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
        aliases: aliases.iter().map(|a| (*a).into()).collect(),
        ..Default::default()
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
        group: None,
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

/// An empty project with `book` imported.
fn imported_book(name: &str, book: &str) -> Session {
    let (mut s, file) = empty(name);
    fs::write(&file, book).unwrap();
    s.import_script(&file).unwrap();

    s
}

const LOOKALIKES: &str = "INT. SAAL - TAG\n\nANNA\nHallo.\n\nLUDWIG IV\nEins.\n\n\
LUDWIG IV.\nZwei.\n\nMARIE-LUISE\nDrei.\n\nMARIE LUISE\nVier.\n\nDR. MÜLLER\nFünf.\n\n\
DR MÜLLER\nSechs.\n\nINT. HOF - TAG\n\nEin Hund.\n\nINT. WARTBURG/SAAL - TAG\n\nStille.\n";

#[test]
fn names_that_differ_only_in_punctuation_are_asked() {
    let s = imported_book("settle-lookalikes", LOOKALIKES);

    assert_eq!(figure_names(&s), ["Anna"]);
    assert_eq!(
        asked_figures(&s),
        [
            "LUDWIG IV",
            "LUDWIG IV.",
            "MARIE-LUISE",
            "MARIE LUISE",
            "DR. MÜLLER",
            "DR MÜLLER"
        ]
    );
    assert_eq!(place_names(&s), ["HOF"]);
    assert_eq!(asked_places(&s), ["SAAL", "WARTBURG/SAAL"]);
}

#[test]
fn a_cue_similar_to_a_not_figure_is_asked() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("settle-not-figure");
    let _ = fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.not_figures = vec!["STIMME".into()];
    let book = "INT. SAAL - TAG\n\nANNA\nHallo.\n\nSTIMME AUS DEM OFF\nHm.\n";
    klappe_store::save(&dir, &project, Some(book)).unwrap();
    let mut s = Session::open(&dir).unwrap();

    s.save(OnOutside::Overwrite).unwrap();

    assert_eq!(figure_names(&s), ["Anna"]);
    assert_eq!(asked_figures(&s), ["STIMME AUS DEM OFF"]);
}

fn add_anna() -> ProjectEdit {
    ProjectEdit::AddCharacter {
        name: "Anna".into(),
        short: "AN".into(),
        color: FigureColor::Cyan,
        group: None,
        size_m: None,
    }
}

#[test]
fn adding_a_character_takes_its_name_out_of_the_not_figures_in_one_step() {
    let mut s = imported("settle-add-back");
    s.edit_project(ProjectEdit::RemoveCharacter { id: "anna".into() })
        .unwrap();
    assert_eq!(s.project().not_figures, ["ANNA"]);

    s.edit_project(add_anna()).unwrap();

    assert!(s.project().not_figures.is_empty());
    assert_eq!(figure_names(&s), ["Bert", "Gast 1", "Gast 2", "Anna"]);
    s.undo();
    assert_eq!(s.project().not_figures, ["ANNA"]);
    assert_eq!(figure_names(&s), ["Bert", "Gast 1", "Gast 2"]);
}

#[test]
fn an_alias_takes_its_name_out_of_the_not_figures() {
    let mut s = imported("settle-alias-back");
    s.edit_project(ProjectEdit::RemoveCharacter { id: "anna".into() })
        .unwrap();

    s.edit_project(ProjectEdit::EditCharacter {
        id: "bert".into(),
        name: "Bert".into(),
        short: "B".into(),
        color: FigureColor::Blue,
        group: None,
        size_m: None,
        aliases: Some(vec!["ANNA".into()]),
    })
    .unwrap();

    assert!(s.project().not_figures.is_empty());
    assert_eq!(s.project().character("bert").unwrap().aliases, ["ANNA"]);
}

#[test]
fn an_unreadable_figures_file_does_not_stop_a_save() {
    let (mut s, _) = empty("settle-garbage-figures");
    s.set_script_text(BOOK);
    fs::write(s.dir().join("figuren.toml"), "not = [toml").unwrap();

    s.save(OnOutside::Overwrite).unwrap();

    assert!(s.project().characters.is_empty());
    assert_eq!(asked_figures(&s).len(), 6, "the names stay questions");
    assert_eq!(place_names(&s), ["HOF", "KELLER"]);
}

#[test]
fn an_unreadable_places_file_does_not_stop_a_save() {
    let (mut s, _) = empty("settle-garbage-places");
    s.set_script_text(BOOK);
    fs::write(s.dir().join("orte.toml"), "not = [toml").unwrap();

    s.save(OnOutside::Overwrite).unwrap();
    s.save_script(OnOutside::Overwrite).unwrap();

    assert_eq!(figure_names(&s).len(), 4);
    assert!(s.places().is_empty());
}

#[test]
fn redo_writes_the_whole_batch_again() {
    let mut s = imported("settle-redo");
    s.undo();
    s.save_answer_step().unwrap();

    s.redo();
    s.save_answer_step().unwrap();

    assert_eq!(figure_names(&s).len(), 4);
    assert_eq!(
        klappe_store::load(s.dir())
            .unwrap()
            .project
            .characters
            .len(),
        4
    );
    assert_eq!(klappe_store::load_places(s.dir()).unwrap().len(), 2);
}

#[test]
fn a_book_taken_while_the_figures_file_is_in_conflict_is_settled() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("settle-held");
    let _ = fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.characters = vec![character("anna", "Anna", &[])];
    klappe_store::save(&dir, &project, Some("INT. SAAL - TAG\n\nANNA\nHallo.\n")).unwrap();
    let mut s = Session::open(&dir).unwrap();
    // The session and the file both change Anna, differently: a conflict, not an answer.
    s.edit_project(ProjectEdit::EditCharacter {
        id: "anna".into(),
        name: "Anna".into(),
        short: "A".into(),
        color: FigureColor::Blue,
        group: None,
        size_m: None,
        aliases: None,
    })
    .unwrap();
    let mut outside = project.clone();
    outside.characters[0].color = FigureColor::Green;
    klappe_store::save_characters(&dir, &outside).unwrap();
    fs::write(
        dir.join("drehbuch.fountain"),
        "INT. SAAL - TAG\n\nANNA\nHallo.\n\nBERT\nJa.\n",
    )
    .unwrap();

    s.check().unwrap();

    assert_eq!(figure_names(&s), ["Anna", "Bert"]);
    assert_eq!(s.outside().len(), 1, "the conflict is still held");
    assert!(klappe_store::load(&dir)
        .unwrap()
        .project
        .characters
        .iter()
        .any(|c| c.name == "Bert"));
}

/// The undo of an answer is still written by the next try when the first one is refused.
#[test]
fn a_refused_write_keeps_the_answer_to_take_back() {
    let mut s = imported("settle-answer-refused");
    let dir = s.dir().to_path_buf();
    s.answer_figure("MAX", 0).unwrap();
    s.save_register().unwrap();
    s.undo();
    let register = fs::read_to_string(dir.join("szenen.toml")).unwrap();
    fs::write(
        dir.join("szenen.toml"),
        format!("{register}\n# von draussen\n"),
    )
    .unwrap();
    fs::write(dir.join("kontakte.toml"), "[[kaputt").unwrap();

    assert!(s.save_answer().is_err());
    fs::remove_file(dir.join("kontakte.toml")).unwrap();
    s.save_answer().unwrap();

    let figures = fs::read_to_string(dir.join("figuren.toml")).unwrap();
    assert!(!figures.contains("\"Max\""), "{figures}");
}
