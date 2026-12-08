//! The notes and synopses report (K-80): the rows as `services/` works them out, read back
//! from the CSV.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{Project, Scene};
use klappe_services::{Language, Report, ReportFormat, ServiceError, Session};

/// A synopsis and a note before the first scene; scene 1 with a note inside a line, a note
/// on a line of its own and a synopsis; a section with a synopsis; scene 2 with a note in the
/// boneyard (no row). The title page's note is none either.
const BOOK: &str = "Title: Test\nNote: [[Titel]]\n\n= Vorspann\n\n[[Vor allem]]\n\n\
INT. SAAL – TAG #1#\n\n= Anna kommt an.\n\nSie sieht [[Licht?]] auf.\n\n[[Eigene Zeile]]\n\n\
ANNA\nHallo [[Ton]] du.\n\n# Akt 2\n\n= Zeit vergeht.\n\n\
EXT. HOF – NACHT #2#\n\n/* [[Weg]] */\n\nWeiter.\n";

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

fn open(name: &str, book: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.scenes = vec![
        Scene {
            id: "aaaa".into(),
            number: "1".into(),
            heading: "INT. SAAL – TAG".into(),
            ..Scene::default()
        },
        Scene {
            id: "bbbb".into(),
            number: "2".into(),
            heading: "EXT. HOF – NACHT".into(),
            ..Scene::default()
        },
    ];
    klappe_store::save(&dir, &project, Some(book)).unwrap();

    Session::open(&dir).unwrap()
}

fn rows(s: &mut Session, name: &str) -> Vec<Vec<String>> {
    let path = dir_of(name).with_extension("csv");
    s.export_report(Report::Notes, ReportFormat::Csv, &path, Language::German)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines()
        .map(|l| l.split(',').map(str::to_owned).collect())
        .collect()
}

fn row(cells: [&str; 5]) -> Vec<String> {
    cells.iter().map(|c| (*c).to_owned()).collect()
}

#[test]
fn notes_and_synopses_come_in_book_order_with_scene_and_page() {
    let mut s = open("notes-rows", BOOK);

    let rows = rows(&mut s, "notes-rows-file");

    // The layout the export made: scene 1 starts on the first page.
    let first = s.script_pages().unwrap().scenes[0].page.to_string();
    let second = s.script_pages().unwrap().scenes[1].page.to_string();
    assert_eq!(first, "1");
    let head = "INT. SAAL – TAG";
    assert_eq!(
        rows,
        [
            row(["Szene", "Kopf", "Seite", "Art", "Text"]),
            row(["", "", &first, "Synopse", "Vorspann"]),
            row(["", "", &first, "Notiz", "Vor allem"]),
            row(["1", head, &first, "Synopse", "Anna kommt an."]),
            row(["1", head, &first, "Notiz", "Licht?"]),
            row(["1", head, &first, "Notiz", "Eigene Zeile"]),
            row(["1", head, &first, "Notiz", "Ton"]),
            row(["", "", &second, "Synopse", "Zeit vergeht."]),
        ]
    );
}

#[test]
fn a_page_of_its_own_is_the_scene_page() {
    let filler = "Zeile.\n\n".repeat(60);
    let book = format!("INT. SAAL – TAG #1#\n\n{filler}EXT. HOF – NACHT #2#\n\n= Spät.\n");
    let mut s = open("notes-pages", &book);

    let rows = rows(&mut s, "notes-pages-file");

    let pages = s.script_pages().unwrap();
    assert!(pages.scenes[1].page > 1);
    assert_eq!(rows[1][0], "2");
    assert_eq!(rows[1][2], pages.scenes[1].page.to_string());
}

#[test]
fn a_book_without_notes_has_the_head_only() {
    let mut s = open("notes-none", "INT. SAAL – TAG #1#\n\nHallo.\n");

    let rows = rows(&mut s, "notes-none-file");

    assert_eq!(rows, [row(["Szene", "Kopf", "Seite", "Art", "Text"])]);
}

#[test]
fn a_book_without_scenes_has_no_notes_report() {
    let dir = dir_of("notes-empty");
    klappe_store::save(&dir, &Project::new("Test"), Some("= Allein\n")).unwrap();
    let mut s = Session::open(&dir).unwrap();
    let path = dir_of("notes-empty-file").with_extension("csv");

    let result = s.export_report(Report::Notes, ReportFormat::Csv, &path, Language::German);

    assert!(matches!(result, Err(ServiceError::NoBookScenes)));
}

#[test]
fn a_note_in_the_heading_is_a_row_and_not_in_the_head_column() {
    let mut s = open(
        "notes-head",
        "INT. SAAL [[Licht prüfen]] – TAG #1#\n\nHallo.\n",
    );

    let rows = rows(&mut s, "notes-head-file");

    let page = s.script_pages().unwrap().scenes[0].page.to_string();
    assert_eq!(
        rows[1..],
        [row([
            "1",
            "INT. SAAL – TAG",
            &page,
            "Notiz",
            "Licht prüfen"
        ])]
    );
}

#[test]
fn a_note_in_a_synopsis_is_a_row_after_it() {
    let mut s = open(
        "notes-syn",
        "INT. SAAL – TAG #1#\n\n= Syn [[x]]\n\nHallo.\n",
    );

    let rows = rows(&mut s, "notes-syn-file");

    let head = "INT. SAAL – TAG";
    let page = s.script_pages().unwrap().scenes[0].page.to_string();
    assert_eq!(
        rows[1..],
        [
            row(["1", head, &page, "Synopse", "Syn"]),
            row(["1", head, &page, "Notiz", "x"]),
        ]
    );
}

#[test]
fn a_synopsis_of_a_note_only_has_no_empty_row() {
    let mut s = open(
        "notes-syn-only",
        "INT. SAAL – TAG #1#\n\n= [[nur Notiz]]\n\nHallo.\n",
    );

    let rows = rows(&mut s, "notes-syn-only-file");

    let page = s.script_pages().unwrap().scenes[0].page.to_string();
    assert_eq!(
        rows[1..],
        [row(["1", "INT. SAAL – TAG", &page, "Notiz", "nur Notiz"])]
    );
}

/// A book without numbers in the text: the scene of a note is its place in the book, as the
/// PDF prints it.
#[test]
fn an_unnumbered_scene_is_named_by_its_place() {
    let book = "INT. SAAL – TAG\n\n[[Eins]]\n\nEXT. HOF – NACHT\n\n[[Zwei]]\n";
    let dir = dir_of("notes-place");
    klappe_store::save(&dir, &Project::new("Test"), Some(book)).unwrap();
    let mut s = Session::open(&dir).unwrap();

    let rows = rows(&mut s, "notes-place-file");

    assert_eq!(rows[1][0], "1");
    assert_eq!(rows[2][0], "2");
}
