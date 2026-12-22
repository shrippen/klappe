//! The colour of each page's revision as a strip at its right side (K-52).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    Language, OnOutside, RevisionStrip, Revisions, SceneNumbers, ScriptPrint, ServiceError,
    Session, SheetPage,
};

/// Kante's revision colours of the papers (`palette.json`).
const BLUE: [u8; 3] = [0x6e, 0x9d, 0xf0];
const PINK: [u8; 3] = [0xf5, 0x8f, 0xb5];
const YELLOW: [u8; 3] = [0xf2, 0xdc, 0x4a];

/// Rows of action in a scene; with the break after it, a scene is one A4 page.
const ROWS: usize = 40;

fn scene(number: usize, rows: usize) -> String {
    let lines: Vec<String> = (0..rows)
        .map(|i| format!("Scene {number} line {i}."))
        .collect();

    format!(
        "INT. ROOM {number} - DAY\n\n{}\n\n===\n\n",
        lines.join("\n")
    )
}

fn dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

fn session(name: &str, scenes: &[usize]) -> Session {
    let _ = std::fs::remove_dir_all(dir(name));
    let mut s = Session::create(&dir(name), "Nachtwache", Language::English).unwrap();
    s.set_script_text(&scenes.iter().map(|&n| scene(n, ROWS)).collect::<String>());

    s
}

fn lock(s: &mut Session, name: &str) {
    s.lock_version(name, Language::English, OnOutside::Ask)
        .unwrap();
}

fn change(s: &mut Session, from: &str, to: &str) {
    let text = s.script_text().replace(from, to);

    s.set_script_text(&text);
}

fn strip_print() -> ScriptPrint {
    ScriptPrint {
        revision_strip: RevisionStrip::On,
        ..Default::default()
    }
}

/// Per page: its first action line or notice, and the colour of its strip.
fn strips(pages: &[SheetPage]) -> Vec<(String, Option<[u8; 3]>)> {
    pages
        .iter()
        .map(|page| {
            let name = page
                .texts
                .iter()
                .find(|t| t.text.starts_with("Scene") || t.text.contains("OMITTED"))
                .map(|t| t.text.clone())
                .unwrap_or_default();

            (name, page.boxes.first().map(|b| b.color))
        })
        .collect()
}

fn colors(s: &mut Session) -> Vec<Option<[u8; 3]>> {
    strips(&s.print_pages(&strip_print()))
        .into_iter()
        .map(|(_, color)| color)
        .collect()
}

#[test]
fn without_a_locked_version_no_page_has_a_strip() {
    let mut s = session("strip-none", &[1, 2]);

    assert_eq!(colors(&mut s), [None, None]);
}

#[test]
fn each_page_has_the_colour_of_the_youngest_revision_that_changed_it() {
    let mut s = session("strip-three", &[1, 2, 3, 4, 5]);
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");
    change(&mut s, "Scene 3 line 3.", "Blue 3.");
    lock(&mut s, "Blue");
    change(&mut s, "Scene 3 line 4.", "Pink 3.");
    lock(&mut s, "Pink");
    change(&mut s, "Scene 4 line 4.", "Yellow 4.");

    assert_eq!(
        colors(&mut s),
        [None, Some(BLUE), Some(PINK), Some(YELLOW), None]
    );
}

#[test]
fn without_unlocked_changes_the_locked_colours_stay() {
    let mut s = session("strip-locked", &[1, 2]);
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");
    lock(&mut s, "Blue");

    assert_eq!(colors(&mut s), [None, Some(BLUE)]);
}

#[test]
fn a_page_added_between_two_has_the_colour_that_added_it() {
    let mut s = session("strip-a-page", &[1, 2, 3]);
    lock(&mut s, "White");
    let more = format!("Scene 1 line 39.\n{}", "More text.\n".repeat(30));
    change(&mut s, "Scene 1 line 39.\n", &more);
    lock(&mut s, "Blue");
    change(&mut s, "Scene 3 line 3.", "Pink 3.");

    let pages = s.print_pages(&strip_print());
    let added = pages
        .iter()
        .find(|p| p.texts.iter().any(|t| t.text == "1A."))
        .unwrap();

    assert_eq!(added.boxes.first().map(|b| b.color), Some(BLUE));
    assert_eq!(colors(&mut s).last(), Some(&Some(PINK)));
}

#[test]
fn a_sheet_of_struck_pages_has_the_colour_that_struck_them() {
    let mut s = session("strip-struck", &[1, 2, 3]);
    lock(&mut s, "White");
    let text = s.script_text().to_owned();
    let (from, to) = (
        text.find("INT. ROOM 2").unwrap(),
        text.find("INT. ROOM 3").unwrap(),
    );
    s.set_script_text(&format!("{}{}", &text[..from], &text[to..]));
    lock(&mut s, "Blue");
    change(&mut s, "Scene 3 line 3.", "Pink 3.");

    let got = strips(&s.print_pages(&strip_print()));

    assert_eq!(
        got,
        [
            ("Scene 1 line 0.".to_owned(), None),
            ("OMITTED".to_owned(), Some(BLUE)),
            ("Scene 3 line 0.".to_owned(), Some(PINK)),
        ]
    );
}

#[test]
fn the_strip_stays_off_unless_asked_and_off_sides_and_title_page() {
    let mut s = session("strip-off", &[1, 2]);
    s.set_script_text(&format!("Title: Nachtwache\n\n{}", s.script_text()));
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");

    let plain = s.print_pages(&ScriptPrint::default());
    let with = s.print_pages(&strip_print());

    assert!(plain.iter().all(|p| p.boxes.is_empty()));
    assert!(with[0].boxes.is_empty(), "title page");
    assert!(!with[2].boxes.is_empty());
}

#[test]
fn a_print_of_changed_pages_has_the_strip_and_marks_keep_clear_of_it() {
    let mut s = session("strip-changed", &[1, 2]);
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");
    let print = ScriptPrint {
        revisions: Revisions::ChangedPages,
        scene_numbers: SceneNumbers::Shown,
        ..strip_print()
    };

    let pages = s.print_pages(&print);

    assert_eq!(pages.len(), 1);
    let strip = &pages[0].boxes[0];
    let mark = pages[0].texts.iter().find(|t| t.text == "**").unwrap();
    assert!(mark.x_pt + 2.0 * 7.2 <= strip.x_pt || mark.x_pt > strip.x_pt + strip.width_pt);
}

#[test]
fn a_missing_text_of_an_older_version_is_an_error() {
    let mut s = session("strip-missing", &[1]);
    lock(&mut s, "White");
    lock(&mut s, "Blue");
    let id = s.versions()[0].id.clone();
    std::fs::remove_file(dir("strip-missing").join(format!("drehbuch/fassungen/{id}.fountain")))
        .unwrap();
    let out = dir("strip-missing").join("out.pdf");

    let result = s.export_script_pdf(&out, &strip_print());

    assert!(matches!(result, Err(ServiceError::Store(_))), "{result:?}");
    assert!(!out.exists());
}
