//! A scene without a number is shown with its place among the headings, the struck ones
//! counted, in every view: the number the PDF prints. The forms and file names keep what is
//! stored.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::path::Path;

use klappe_model::{ElementCategory, SceneNumbering, Venue};
use klappe_services::{
    BreakdownEdit, Draft, ExportFormat, Goto, Language, OnOutside, ProjectEdit, ScriptPaper,
    Session,
};

const LANGUAGE: Language = Language::English;

/// Three headings without a number, the second struck.
const UNNUMBERED: &str =
    "INT. SAAL - TAG\n\n= Los.\n\nBERT\nHi.\n\n.OMITTED\n\nEXT. HOF - NACHT\n\n\
ANNA\nHallo.\n";

/// Only the first heading is numbered.
const PARTLY: &str = "INT. SAAL - TAG #7#\n\n= Los.\n\nEins.\n\nEXT. HOF - NACHT\n\nZwei.\n";

/// The place of "EXT. HOF" among the headings of `UNNUMBERED`.
const SHOWN: &str = "3";

fn imported(name: &str, text: &str) -> Session {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let mut s = Session::create(&base.join("projekt"), "Film", LANGUAGE).unwrap();
    let file = base.join("buch.fountain");
    fs::write(&file, text).unwrap();
    s.import_script(&file).unwrap();

    s
}

fn id_of(s: &Session, heading: &str) -> String {
    let scenes = &s.project().scenes;

    scenes
        .iter()
        .find(|e| e.heading == heading)
        .unwrap()
        .id
        .clone()
}

fn line_of(text: &str, heading: &str) -> usize {
    text.lines().position(|l| l.starts_with(heading)).unwrap()
}

fn went_to(s: &Session, input: &str) -> (usize, String) {
    match s.goto(input, LANGUAGE) {
        Goto::Found(spot) => (spot.line, spot.text),
        other => panic!("not found: {other:?}"),
    }
}

#[test]
fn every_view_shows_the_printed_number() {
    let mut s = imported("shown-views", UNNUMBERED);
    let hof = id_of(&s, "EXT. HOF - NACHT");

    // A set for the scene, a plan on it and an element of its sheet.
    let set = s
        .add_location("Hof", Venue::Outdoor, (8.0, 6.0), 3.0, None)
        .unwrap();
    s.edit_project(ProjectEdit::EditScene {
        id: hof.clone(),
        number: String::new(),
        heading: "EXT. HOF - NACHT".into(),
        location: Some(set.clone()),
        sun: None,
    })
    .unwrap();
    s.select_scene(&hof).unwrap();
    s.add_plan("").unwrap();
    let element = s.add_element(ElementCategory::Prop, "Lampe").unwrap();
    s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::AddSceneElement {
        scene: hof.clone(),
        element,
    }))
    .unwrap();

    let view = s.overview();
    let row = view.scenes.iter().find(|r| r.id == hof).unwrap();
    assert_eq!((row.number.as_str(), row.own_number.as_str()), (SHOWN, ""));
    assert_eq!(view.elements[0].scenes[0].number, SHOWN);
    assert!(
        view.places.iter().any(|p| p.scenes == [SHOWN.to_owned()]),
        "{:?}",
        view.places
    );

    let anna = s.project().characters.iter().find(|c| c.is_called("ANNA"));
    assert_eq!(s.character_uses(&anna.unwrap().id)[0].number, SHOWN);
    assert_eq!(s.location_removal(&set).unwrap().plans[0].scene, SHOWN);
    assert!(s.plan_title().starts_with("3 · "), "{}", s.plan_title());
    let found = s.scene_by_number(SHOWN).map(|e| e.id.clone());
    assert_eq!(found.as_ref(), Some(&hof));

    // Material: the box names the scene as shown, a folder is made from what is stored.
    let material = s.materials().unwrap().view(LANGUAGE, "").unwrap();
    let choice = material.scenes.iter().find(|m| m.id == hof).unwrap();
    assert_eq!(choice.label, "3 EXT. HOF - NACHT");
    assert_eq!(choice.number, "");

    let (line, text) = went_to(&s, SHOWN);
    assert_eq!(line, line_of(s.script_text(), "EXT. HOF"));
    assert!(text.contains("Scene 3"), "{text}");

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("shown-views");
    let missing = s
        .export_treatment_pdf(&dir.join("t.pdf"), ScriptPaper::A4)
        .unwrap();
    assert_eq!(missing, [SHOWN]);

    let same = s.compare_drafts(&Draft::Current, &Draft::Current).unwrap();
    let numbers: Vec<_> = same.scenes.iter().map(|c| c.number.as_deref()).collect();
    assert_eq!(numbers, [Some("1"), Some("2"), Some(SHOWN)]);

    // A file is named by what is stored.
    let file = s.plan_file(ExportFormat::Pdf);
    let name = file.file_name().unwrap().to_string_lossy();
    assert!(!name.starts_with('3'), "{name}");
}

#[test]
fn a_book_with_some_numbers_counts_the_others() {
    let mut s = imported("shown-partly", PARTLY);
    let hof = id_of(&s, "EXT. HOF - NACHT");

    let view = s.overview();
    let row = view.scenes.iter().find(|r| r.id == hof).unwrap();
    assert_eq!(row.number, "2");

    s.paginate(LANGUAGE);
    let (line, text) = went_to(&s, "2");
    assert_eq!(line, line_of(PARTLY, "EXT. HOF"));
    assert!(text.contains("Scene 2"), "{text}");

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("shown-partly");
    let missing = s
        .export_treatment_pdf(&dir.join("t.pdf"), ScriptPaper::A4)
        .unwrap();
    assert_eq!(missing, ["2"]);
}

/// Each side of the comparison names a scene as that state printed it.
#[test]
fn a_comparison_counts_each_side_for_itself() {
    let [a, b, c] = [
        "INT. SAAL - TAG\n\nEins.\n",
        "EXT. HOF - NACHT\n\nZwei.\n",
        "INT. KELLER - TAG\n\nDrei.\n",
    ];
    let mut s = imported("shown-compare", &[a, b, c].join("\n"));
    // Automatic, the version would write the numbers into the text.
    s.set_scene_numbering(SceneNumbering::Locked, 1).unwrap();
    s.lock_version("Eins", LANGUAGE, OnOutside::Ask).unwrap();
    let locked = Draft::Version(s.versions()[0].id.clone());
    s.set_script_text(&[a, c].join("\n"));

    let compared = s.compare_drafts(&locked, &Draft::Current).unwrap();

    let numbers: Vec<_> = compared
        .scenes
        .iter()
        .map(|d| (d.old_number.as_deref(), d.number.as_deref()))
        .collect();
    assert_eq!(
        numbers,
        [
            (Some("1"), Some("1")),
            (Some("2"), Some("2")),
            (Some("3"), Some("2")),
        ]
    );
}
