//! K-68: a character an action line names in capitals is suggested as a silent one.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Character, FigureColor, Project, Scene};
use klappe_services::{BreakdownEdit, OnOutside, ProjectEdit, ServiceError, Session};

/// ANNA speaks in scene 1. Its action names BERT, the alias LIESL, ANNA BERG and ANNA; CARL only
/// in a sentence, DORA only in a note and a boneyard, EMIL only in the heading and dialogue.
const BOOK: &str = "INT. EMIL HAUS – NACHT #1#\n\n\
ANNA BERG kommt herein. LIESL folgt ihr. BERTA wartet. [[DORA fehlt noch]]\n\n\
Carl sieht ANNA an, die STRAUẞ hält. /* DORA */\n\n\
ANNA\nEMIL?\n\n\
EXT. HOF – TAG #2#\n\nBERT fegt.\n\n";

fn character(id: &str, name: &str, aliases: &[&str]) -> Character {
    Character {
        id: id.into(),
        name: name.into(),
        short: name[..1].into(),
        color: FigureColor::ALL[0],
        aliases: aliases.iter().map(|a| (*a).to_owned()).collect(),
        ..Default::default()
    }
}

fn scene(id: &str, number: &str, heading: &str) -> Scene {
    Scene {
        id: id.into(),
        number: number.into(),
        heading: heading.into(),
        state: BookState::InBook,
        ..Scene::default()
    }
}

fn make(name: &str, book: &str, characters: Vec<Character>) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.characters = characters;
    project.scenes = vec![
        scene("aaaa", "1", "INT. EMIL HAUS – NACHT"),
        scene("bbbb", "2", "EXT. HOF – TAG"),
    ];
    klappe_store::save(&dir, &project, Some(book)).unwrap();

    dir
}

fn cast() -> Vec<Character> {
    vec![
        character("anna", "Anna", &[]),
        character("anna-berg", "Anna Berg", &[]),
        character("elisabeth", "Elisabeth", &["Liesl"]),
        character("bert", "Bert", &[]),
        character("carl", "Carl", &[]),
        character("dora", "Dora", &[]),
        character("emil", "Emil", &[]),
        character("strauss", "Strauß", &[]),
    ]
}

fn open(name: &str) -> Session {
    Session::open(&make(name, BOOK, cast())).unwrap()
}

fn suggested(s: &Session) -> Vec<String> {
    let sheet = s.overview().sheet.unwrap();
    sheet
        .silent_suggestions
        .iter()
        .map(|f| f.id.clone())
        .collect()
}

fn edit(s: &mut Session, edit: BreakdownEdit) -> Result<(), ServiceError> {
    s.edit_project(ProjectEdit::Breakdown(edit))
}

fn add(s: &mut Session, character: &str) {
    let scene = "aaaa".into();
    let character = character.into();
    edit(s, BreakdownEdit::AddSceneCharacter { scene, character }).unwrap();
}

fn exclude(s: &mut Session, character: &str) -> Result<(), ServiceError> {
    let scene = "aaaa".into();
    let character = character.into();
    edit(s, BreakdownEdit::ExcludeSceneCharacter { scene, character })
}

/// Names and aliases in capitals in the action, whole words, the longer name first; ANNA speaks.
/// „Carl“, „BERTA“, notes, boneyard, heading and dialogue suggest nothing.
#[test]
fn an_action_line_in_capitals_suggests_the_character() {
    let s = open("silent-suggest");

    assert_eq!(suggested(&s), ["anna-berg", "elisabeth", "strauss"]);
}

/// The longer name hides the shorter one inside it, not the shorter one elsewhere.
#[test]
fn the_shorter_name_counts_where_it_stands_alone() {
    let book = "INT. A – TAG #1#\n\nANNA BERG und ANNA.\n\nEXT. B – TAG #2#\n\nANNA BERG.\n\n";
    let dir = make("silent-longer", book, cast());
    let mut s = Session::open(&dir).unwrap();

    assert_eq!(suggested(&s), ["anna", "anna-berg"]);
    s.select_scene("bbbb").unwrap();
    assert_eq!(suggested(&s), ["anna-berg"]);
}

#[test]
fn a_suggestion_is_taken_in_one_undo_step() {
    let mut s = open("silent-take");

    add(&mut s, "elisabeth");

    assert_eq!(suggested(&s), ["anna-berg", "strauss"]);
    assert_eq!(s.undo_step(), Some("AddSceneCharacter"));
    s.undo();
    assert_eq!(suggested(&s), ["anna-berg", "elisabeth", "strauss"]);
}

#[test]
fn a_turned_down_suggestion_stays_turned_down_after_saving() {
    let dir = make("silent-exclude", BOOK, cast());
    let mut s = Session::open(&dir).unwrap();

    exclude(&mut s, "elisabeth").unwrap();
    assert_eq!(s.undo_step(), Some("ExcludeSceneCharacter"));
    s.save(OnOutside::Ask).unwrap();
    let mut s = Session::open(&dir).unwrap();

    assert_eq!(suggested(&s), ["anna-berg", "strauss"]);
    assert!(s.overview().sheet.unwrap().present.is_empty());

    // Added by hand after all: the turning down goes.
    add(&mut s, "elisabeth");
    let sheet = &s.project().scenes[0].sheet;
    assert!(sheet.excluded_characters.is_empty());
}

#[test]
fn removing_the_character_drops_its_turning_down() {
    let mut s = open("silent-gone");
    exclude(&mut s, "strauss").unwrap();

    let id = "strauss".into();
    s.edit_project(ProjectEdit::RemoveCharacter { id }).unwrap();

    assert!(s.project().scenes[0].sheet.excluded_characters.is_empty());
    s.undo();
    let sheet = &s.project().scenes[0].sheet;
    assert_eq!(sheet.excluded_characters, ["strauss"]);
}

#[test]
fn an_unknown_character_is_not_turned_down() {
    let mut s = open("silent-unknown");

    let refused = exclude(&mut s, "nobody");

    assert!(matches!(refused, Err(ServiceError::NoCharacter(_))));
}

/// Who speaks in the scene is in it: there is no suggestion to turn down.
#[test]
fn a_speaking_character_is_not_turned_down() {
    let mut s = open("silent-speaking");

    let refused = exclude(&mut s, "anna");

    assert!(refused.is_err());
    assert!(s.project().scenes[0].sheet.excluded_characters.is_empty());
}

/// „A man“ and „12 Uhr“ are no capitals on purpose: a name needs a letter and a second sign.
#[test]
fn a_letter_or_a_number_is_not_suggested() {
    let cast = vec![
        character("a", "A", &[]),
        character("zwoelf", "12", &[]),
        character("k9", "K9", &[]),
        character("jo", "Jo", &[]),
    ];
    let book = "INT. A – TAG #1#\n\nA man enters. Es ist 12 Uhr. K9 bellt. JO wartet.\n\nEXT. B – TAG #2#\n\nNichts.\n\n";
    let s = Session::open(&make("silent-short", book, cast)).unwrap();

    assert_eq!(suggested(&s), ["k9", "jo"]);
}
