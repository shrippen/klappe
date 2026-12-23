//! A scene over a page break is marked (K-40): on by default, and as locked in locked pages
//! (DB-34).
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{
    Language, OnOutside, RevisionStrip, Revisions, SceneContinued, SceneNumbers, ScriptPrint,
    ScriptSetup, Session,
};

const PRINT: ScriptPrint = ScriptPrint {
    scene_numbers: SceneNumbers::Shown,
    language: Language::German,
    revisions: Revisions::Off,
    watermark: None,
    highlight: Vec::new(),
    revision_strip: RevisionStrip::Off,
};

/// Five scenes of 40 rows: every page break falls within a scene.
fn book() -> String {
    (1..=5)
        .map(|n| {
            let lines: Vec<String> = (0..40).map(|i| format!("Zeile {n}.{i}.")).collect();

            format!("INT. RAUM {n} - TAG #{n}#\n\n{}\n\n", lines.join("\n\n"))
        })
        .collect()
}

fn session(name: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut session = Session::create(&dir, "Nachtwache", Language::German).unwrap();
    session.set_script_text(&book());

    session
}

fn set(s: &mut Session, scene_continued: SceneContinued) {
    s.set_script_setup(ScriptSetup {
        scene_continued,
        ..s.project().script
    });
}

fn lock(s: &mut Session, name: &str) {
    s.lock_version(name, Language::German, OnOutside::Ask)
        .unwrap();
}

/// The texts of every printed page.
fn printed(s: &mut Session) -> Vec<Vec<String>> {
    s.print_pages(&PRINT)
        .into_iter()
        .map(|p| p.texts.into_iter().map(|t| t.text).collect())
        .collect()
}

fn marked(pages: &[Vec<String>]) -> bool {
    pages.iter().flatten().any(|t| t == "FORTSETZUNG:")
}

#[test]
fn a_new_project_marks_scenes_with_their_number() {
    let mut s = session("continued-new");

    let pages = printed(&mut s);

    assert!(pages[0].contains(&"(FORTS.)".to_owned()), "{pages:?}");
    let at = pages[1].iter().position(|t| t == "FORTSETZUNG:").unwrap();
    // The number stands at both sides, as at a heading.
    assert_eq!(pages[1][at + 1..at + 3], ["1", "1"]);
}

#[test]
fn a_continuation_is_no_scene_and_no_bookmark() {
    let mut s = session("continued-lists");
    let path = s.dir().join("buch.pdf");

    s.export_script_pdf(&path, &PRINT).unwrap();

    assert_eq!(s.script_pages().unwrap().scenes.len(), 5);
    let pdf = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
    assert!(!pdf.contains("/Title (1 FORTSETZUNG"), "{pdf}");
    assert!(!pdf.contains("FORTSETZUNG:) /Parent"), "{pdf}");
}

#[test]
fn a_book_locked_before_keeps_its_pages() {
    let mut s = session("continued-old-lock");
    set(&mut s, SceneContinued::Off);
    lock(&mut s, "Drehfassung");
    let list = std::fs::read_to_string(s.dir().join("drehbuch/fassungen.toml")).unwrap();
    // As a version locked before this existed: no key.
    assert!(!list.contains("fortsetzung"), "{list}");
    let before = printed(&mut s);

    set(&mut s, SceneContinued::On);
    s.save(OnOutside::Ask).unwrap();
    let mut again = Session::open(s.dir()).unwrap();

    assert_eq!(printed(&mut again), before);
}

#[test]
fn locked_marks_stay_when_switched_off() {
    let mut s = session("continued-lock");
    let free = printed(&mut s);
    lock(&mut s, "Drehfassung");
    let list = std::fs::read_to_string(s.dir().join("drehbuch/fassungen.toml")).unwrap();
    assert!(list.contains("fortsetzung = true"), "{list}");

    set(&mut s, SceneContinued::Off);
    let pages = printed(&mut s);

    assert!(marked(&pages));
    assert_eq!(pages, free);
}

/// The page labels of the layout just printed, the first page included.
fn labels(s: &Session) -> Vec<String> {
    let breaks = &s.script_pages().unwrap().breaks;
    let mut labels = vec!["1".to_owned()];
    labels.extend(breaks.iter().map(|b| b.label.clone()));

    labels
}

#[test]
fn locking_again_keeps_the_pages_of_the_locked_book() {
    let mut s = session("continued-relock");
    set(&mut s, SceneContinued::Off);
    lock(&mut s, "Eins");
    let before = printed(&mut s);
    let names = labels(&s);

    set(&mut s, SceneContinued::On);
    lock(&mut s, "Zwei");

    assert_eq!(printed(&mut s), before);
    assert_eq!(labels(&s), names);
    assert_eq!(s.versions()[1].continued, SceneContinued::Off);
}

#[test]
fn a_locked_book_keeps_its_marks_in_the_next_version() {
    let mut s = session("continued-next");
    lock(&mut s, "Eins");
    set(&mut s, SceneContinued::Off);

    lock(&mut s, "Zwei");

    assert_eq!(s.versions()[1].continued, SceneContinued::On);
    assert!(marked(&printed(&mut s)));
}

#[test]
fn only_off_is_written_to_the_project() {
    let mut s = session("continued-written");
    let file = s.dir().join("projekt.toml");
    s.save(OnOutside::Ask).unwrap();
    assert!(!std::fs::read_to_string(&file)
        .unwrap()
        .contains("scene_continued"));

    s.keep_continued(SceneContinued::Off).unwrap();

    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("scene_continued = \"off\""), "{text}");
    let again = Session::open(s.dir()).unwrap();
    assert_eq!(again.project().script.scene_continued, SceneContinued::Off);
}
