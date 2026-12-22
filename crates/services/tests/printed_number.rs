//! A scene whose heading has no number in the text is named by its place in the book in every
//! report, as the PDF and the sides print it.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{Character, FigureColor, Place, Project};
use klappe_services::{
    BreakdownEdit, ElementCategory, Language, OnOutside, ProjectEdit, Report, ReportFormat, Session,
};

/// No number anywhere; ANNA speaks in each scene.
const BOOK: &str = "INT. SAAL – TAG\n\nANNA\nHallo.\n\nEXT. HOF – NACHT\n\nANNA\nJa.\n\n\
INT. KELLER – TAG\n\nANNA\nNein.\n";

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

/// The book with Anna, the place `SAAL` and a prop `Brief` in every scene.
fn open(name: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = vec![Character {
        id: "anna".into(),
        name: "ANNA".into(),
        short: "A".into(),
        color: FigureColor::ALL[0],
        group: None,
        size_m: None,
        aliases: Vec::new(),
        profile: Default::default(),
    }];
    klappe_store::save(&dir, &project, Some(BOOK)).unwrap();
    let saal = Place {
        id: "saal".into(),
        name: "SAAL".into(),
        variants: Vec::new(),
        location: None,
        group: None,
    };
    klappe_store::save_places(&dir, &[saal]).unwrap();

    let mut s = Session::open(&dir).unwrap();
    let brief = s.add_element(ElementCategory::Prop, "Brief").unwrap();
    let ids: Vec<String> = s.project().scenes.iter().map(|x| x.id.clone()).collect();
    for scene in ids {
        s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::AddSceneElement {
            scene,
            element: brief.clone(),
        }))
        .unwrap();
    }

    s
}

/// The CSV of the report, line by line.
fn lines(s: &mut Session, report: Report, name: &str) -> Vec<String> {
    let path = dir_of(name).with_extension("csv");
    s.export_report(report, ReportFormat::Csv, &path, Language::German)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines().map(str::to_owned).collect()
}

#[test]
fn the_scene_report_names_a_scene_by_its_place() {
    let mut s = open("printed-scenes");

    let csv = lines(&mut s, Report::Scenes, "printed-scenes-file");

    let numbers: Vec<&str> = csv[1..]
        .iter()
        .filter_map(|l| l.split(',').next())
        .collect();
    assert_eq!(numbers, ["1", "2", "3"], "{csv:?}");
}

#[test]
fn the_elements_report_names_the_scenes_by_their_place() {
    let mut s = open("printed-elements");

    let csv = lines(&mut s, Report::Elements, "printed-elements-file");

    assert!(csv[1].contains("\"1, 2, 3\""), "{csv:?}");
}

#[test]
fn the_statistics_name_a_scene_by_its_place() {
    let mut s = open("printed-stat");

    let csv = lines(&mut s, Report::Statistics, "printed-stat-file");

    let at = csv.iter().position(|l| l == "Szenen").unwrap();
    assert!(csv[at + 2].starts_with("1,INT. SAAL"), "{csv:?}");
    assert!(csv[at + 4].starts_with("3,INT. KELLER"), "{csv:?}");
    let seen = csv.iter().position(|l| l == "Auftritte").unwrap();
    assert!(csv[seen + 2].starts_with("ANNA,1,"), "{csv:?}");
    assert!(
        csv.contains(&"Längste Szene (Seiten),1/8 (1)".to_owned()),
        "{csv:?}"
    );
}

#[test]
fn the_dialogue_names_a_scene_by_its_place() {
    let mut s = open("printed-dialog");
    let path = dir_of("printed-dialog-file").with_extension("csv");

    s.export_dialogue("anna", ReportFormat::Csv, &path, Language::German)
        .unwrap();

    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("2  EXT. HOF – NACHT,,Ja."), "{text}");
}

#[test]
fn the_cast_table_names_a_scene_by_its_place() {
    let mut s = open("printed-cast");

    let cast = lines(&mut s, Report::Cast, "printed-cast-file");

    assert_eq!(cast[1], "1,X", "{cast:?}");
}

#[test]
fn the_extract_table_names_a_scene_by_its_place() {
    let mut s = open("printed-extract");

    let extract = lines(&mut s, Report::Extract, "printed-extract-file");

    assert!(extract[1].starts_with("1,"), "{extract:?}");
}

#[test]
fn the_place_report_names_a_scene_by_its_place() {
    let mut s = open("printed-places");

    let places = lines(&mut s, Report::Places, "printed-places-file");

    assert!(places.contains(&"SAAL,,1".to_owned()), "{places:?}");
}

#[test]
fn the_revisions_name_a_new_scene_by_its_place() {
    let mut s = open("printed-revisions");
    s.lock_version("Drehfassung", Language::German, OnOutside::Ask)
        .unwrap();
    let text = format!("{}\nINT. DACH – NACHT\n\nNoch mehr.\n", s.script_text());
    s.set_script_text(&text);

    let csv = lines(&mut s, Report::Revisions, "printed-revisions-file");

    assert!(csv[1].starts_with("4,INT. DACH"), "{csv:?}");
}

/// The locked version `old` (as the text of the version on disk) against the book `now`; the
/// revisions report as lines.
fn revisions(name: &str, old: &str, now: &str) -> Vec<String> {
    let dir = dir_of(name);
    let mut s = Session::create(&dir, "Test", Language::German).unwrap();
    s.set_script_text(old);
    s.lock_version("Drehfassung", Language::German, OnOutside::Ask)
        .unwrap();
    let id = s.versions()[0].id.clone();
    klappe_store::save_version_text(&dir, &id, old).unwrap();
    s.set_script_text(now);

    lines(&mut s, Report::Revisions, &format!("{name}-file"))
}

/// The number and heading of each row of the revisions report.
fn numbers(csv: &[String]) -> Vec<String> {
    csv[1..]
        .iter()
        .map(|l| l.split(',').take(2).collect::<Vec<_>>().join(","))
        .collect()
}

/// A scene of four lines of action; `tag` is its number as `" #n#"` or empty.
fn long(name: &str, tag: &str, changed: bool) -> String {
    let last = if changed { "geändert" } else { "vier" };

    format!(
        "INT. {name} - TAG{tag}\n\n{name} eins.\n\n{name} zwei.\n\n{name} drei.\n\n{name} {last}.\n\n"
    )
}

/// The old book: A to D, numbered or not.
fn old_book(numbered: bool) -> String {
    let tag = |n: u8| {
        if numbered {
            format!(" #{n}#")
        } else {
            String::new()
        }
    };

    ["A", "B", "C", "D"]
        .iter()
        .zip(1..)
        .map(|(name, n)| long(name, &tag(n), false))
        .collect()
}

/// B is struck (its heading stays, `.ENTFÄLLT`), D now stands before C; the comparison reads C
/// as the scene that moved, and changed.
fn now_book(numbered: bool) -> String {
    let tag = |n: u8| {
        if numbered {
            format!(" #{n}#")
        } else {
            String::new()
        }
    };
    let struck = if numbered {
        ".ENTFÄLLT #2#"
    } else {
        ".ENTFÄLLT"
    };

    format!(
        "{}{struck}\n\n{}{}",
        long("A", &tag(1), false),
        long("D", &tag(4), false),
        long("C", &tag(3), true)
    )
}

#[test]
fn the_revisions_skip_a_struck_heading_in_a_book_without_numbers() {
    let csv = revisions("printed-rev-plain", &old_book(true), &now_book(false));

    assert_eq!(
        numbers(&csv),
        ["2,INT. B - TAG", "4,INT. C - TAG"],
        "{csv:?}"
    );
}

#[test]
fn the_revisions_skip_a_struck_heading_in_a_numbered_book() {
    let csv = revisions("printed-rev-numbered", &old_book(true), &now_book(true));

    assert_eq!(
        numbers(&csv),
        ["2,INT. B - TAG", "3,INT. C - TAG"],
        "{csv:?}"
    );
}

#[test]
fn the_revisions_name_a_removed_scene_of_an_unnumbered_version_by_its_place() {
    let csv = revisions("printed-rev-old", &old_book(false), &now_book(false));

    assert_eq!(numbers(&csv)[0], "2,INT. B - TAG", "{csv:?}");
}

/// A scene of four lines of action under `heading`; `who` makes the lines its own.
fn room(heading: &str, who: &str, changed: bool) -> String {
    let last = if changed { "geändert" } else { "vier" };

    format!("{heading}\n\n{who} eins.\n\n{who} zwei.\n\n{who} drei.\n\n{who} {last}.\n\n")
}

const KITCHEN: &str = "INT. KÜCHE - TAG";
const HALL: &str = "INT. FLUR - NACHT";

#[test]
fn the_revisions_name_a_removed_scene_by_its_own_heading_line() {
    let old = [room(KITCHEN, "Koch", false), room(HALL, "Gast", false)].concat()
        + &room(KITCHEN, "Magd", false);
    let now = [room(KITCHEN, "Koch", false), room(HALL, "Gast", false)].concat();

    let csv = revisions("printed-rev-twin", &old, &now);

    assert_eq!(numbers(&csv), ["3,INT. KÜCHE - TAG"], "{csv:?}");
}

#[test]
fn the_revisions_name_a_removed_twin_when_the_first_one_only_changed() {
    let old = [room(KITCHEN, "Koch", false), room(HALL, "Gast", false)].concat()
        + &room(KITCHEN, "Magd", false);
    let now = [room(KITCHEN, "Koch", true), room(HALL, "Gast", false)].concat();

    let csv = revisions("printed-rev-twin-changed", &old, &now);

    assert_eq!(
        numbers(&csv),
        ["1,INT. KÜCHE - TAG", "3,INT. KÜCHE - TAG"],
        "{csv:?}"
    );
}
