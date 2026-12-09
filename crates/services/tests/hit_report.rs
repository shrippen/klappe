//! The hits of a search as a report (K-81): the rows as `services/` works them out, read back
//! from the CSV.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{Project, Scene};
use klappe_services::{Case, Language, Query, ReportFormat, Session, TextKind};

const LANGUAGE: Language = Language::German;

/// "Nacht" in a heading, an action, a dialogue and a note; scene 2 has a lowercase one.
const BOOK: &str = "INT. SAAL – NACHT #1#\n\nEs ist Nacht.\n\nANNA\nGute Nacht.\n\n[[Nacht?]]\n\n\
EXT. HOF – TAG #2#\n\nSpät in der nacht.\n";

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

fn open(name: &str, book: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.scenes = vec![Scene {
        id: "aaaa".into(),
        heading: "INT. SAAL – NACHT".into(),
        ..Scene::default()
    }];
    klappe_store::save(&dir, &project, Some(book)).unwrap();

    Session::open(&dir).unwrap()
}

fn query(find: &str, case: Case, kind: Option<TextKind>) -> Query<'_> {
    Query {
        find,
        case,
        speaker: None,
        kind,
    }
}

fn rows(s: &mut Session, name: &str, query: &Query) -> Vec<Vec<String>> {
    let path = dir_of(name).with_extension("csv");
    s.export_hits(query, ReportFormat::Csv, &path, LANGUAGE)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines()
        .map(|l| l.split(',').map(str::to_owned).collect())
        .collect()
}

fn kind(key: &str) -> String {
    LANGUAGE.text(&format!("search.kind.{key}"))
}

fn row(cells: [&str; 4]) -> Vec<String> {
    cells.iter().map(|c| (*c).to_owned()).collect()
}

fn head() -> Vec<String> {
    ["report.scene", "report.page", "report.kind", "report.line"]
        .iter()
        .map(|k| LANGUAGE.text(k))
        .collect()
}

#[test]
fn every_hit_is_a_row_with_scene_page_kind_and_line() {
    let mut s = open("hits-all", BOOK);

    let rows = rows(&mut s, "hits-all-file", &query("nacht", Case::Ignore, None));

    assert_eq!(
        rows,
        [
            head(),
            row(["1", "1", &kind("heading"), "INT. SAAL – NACHT #1#"]),
            row(["1", "1", &kind("action"), "Es ist Nacht."]),
            row(["1", "1", &kind("dialogue"), "Gute Nacht."]),
            row(["1", "1", &kind("note"), "[[Nacht?]]"]),
            row(["2", "1", &kind("action"), "Spät in der nacht."]),
        ]
    );
}

#[test]
fn a_kind_leaves_the_other_kinds_out() {
    let mut s = open("hits-kind", BOOK);
    let heading = query("nacht", Case::Ignore, Some(TextKind::Heading));

    let rows = rows(&mut s, "hits-kind-file", &heading);

    assert_eq!(
        rows,
        [
            head(),
            row(["1", "1", &kind("heading"), "INT. SAAL – NACHT #1#"])
        ]
    );
}

#[test]
fn a_kind_with_nothing_in_it_has_the_head_only() {
    let mut s = open("hits-none", BOOK);
    let lyrics = query("nacht", Case::Ignore, Some(TextKind::Lyrics));

    assert_eq!(rows(&mut s, "hits-none-file", &lyrics), [head()]);
}

#[test]
fn case_counts_as_in_the_window() {
    let mut s = open("hits-case", BOOK);
    let lower = query("nacht", Case::Match, None);

    let rows = rows(&mut s, "hits-case-file", &lower);

    assert_eq!(
        rows,
        [
            head(),
            row(["2", "1", &kind("action"), "Spät in der nacht."])
        ]
    );
}

#[test]
fn scenes_without_a_number_are_counted_and_text_before_them_has_none() {
    let book = "Vorher nacht.\n\nINT. SAAL – NACHT\n\nNacht.\n\nINT. HOF – NACHT\n";
    let mut s = open("hits-unnumbered", book);

    let rows = rows(
        &mut s,
        "hits-unnumbered-file",
        &query("nacht", Case::Ignore, None),
    );

    let scenes: Vec<&str> = rows.iter().skip(1).map(|r| r[0].as_str()).collect();
    assert_eq!(scenes, ["", "1", "1", "2"]);
}

#[test]
fn the_page_is_the_one_of_the_layout() {
    let filler = "Zeile.\n\n".repeat(60);
    let book = format!("INT. SAAL – TAG #1#\n\n{filler}EXT. HOF – NACHT #2#\n\nNacht.\n");
    let mut s = open("hits-pages", &book);

    let rows = rows(
        &mut s,
        "hits-pages-file",
        &query("nacht", Case::Ignore, None),
    );

    let pages = s.script_pages().unwrap();
    assert!(pages.scenes[1].page > 1);
    assert_eq!(rows[1][1], pages.scenes[1].page.to_string());
    assert_eq!(rows[2][1], pages.scenes[1].page.to_string());
}

#[test]
fn a_hit_on_the_title_page_has_no_page() {
    let book = "Title: Nachtwache\n\nINT. SAAL – NACHT #1#\n\nHallo.\n";
    let mut s = open("hits-title", book);

    let rows = rows(
        &mut s,
        "hits-title-file",
        &query("nacht", Case::Ignore, None),
    );

    assert_eq!(
        rows,
        [
            head(),
            row(["", "", &kind("title"), "Title: Nachtwache"]),
            row(["1", "1", &kind("heading"), "INT. SAAL – NACHT #1#"]),
        ]
    );
}
