//! The revisions report (K-53): a row per scene changed since the last locked version, with
//! the pages that carry its revision marks, read back from the CSV.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use klappe_services::{
    error_text, HeaderLine, Language, OnOutside, Report, ReportFormat, Revisions, SceneContinued,
    SceneNumbers, ScriptPrint, ScriptSetup, ServiceError, Session,
};

const PRINT: ScriptPrint = ScriptPrint {
    scene_numbers: SceneNumbers::Hidden,
    header: HeaderLine::Off,
    language: Language::English,
    revisions: Revisions::On,
};

/// Paragraphs of action in a scene (two rows each; one A4 page holds 59 rows), so scenes
/// run over page breaks.
const ROWS: usize = 20;

fn scene(number: usize) -> String {
    let lines: Vec<String> = (0..ROWS)
        .map(|i| format!("Scene {number} line {i}."))
        .collect();

    format!(
        "INT. ROOM {number} - DAY #{number}#\n\n{}\n\n",
        lines.join("\n\n")
    )
}

fn dir_of(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

fn session(name: &str, count: usize) -> Session {
    let dir = dir_of(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(&(1..=count).map(scene).collect::<String>());
    // The pages here are counted without the lines of K-40.
    s.set_script_setup(ScriptSetup {
        scene_continued: SceneContinued::Off,
        ..s.project().script
    });

    s
}

fn lock(s: &mut Session) {
    s.lock_version("Drehfassung", Language::English, OnOutside::Ask)
        .unwrap();
}

/// The CSV of the report as cells (`"3, 4"` is one cell).
fn rows(s: &mut Session, name: &str) -> Vec<Vec<String>> {
    let path = dir_of(name).with_extension("csv");
    s.export_report(
        Report::Revisions,
        ReportFormat::Csv,
        &path,
        Language::German,
    )
    .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    text.lines().map(cells).collect()
}

fn cells(line: &str) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut quoted = false;

    for c in line.chars() {
        match (c, quoted) {
            ('"', _) => quoted = !quoted,
            (',', false) => cells.push(String::new()),
            _ => cells.last_mut().unwrap().push(c),
        }
    }

    cells
}

/// What the screenplay PDF marks: the labels of the pages with a `*`.
fn marked_labels(s: &mut Session) -> BTreeSet<String> {
    let pages = s.print_pages(&PRINT);
    let labels = s.script_pages().unwrap().breaks.clone();
    let mut all = vec!["1".to_owned()];
    all.extend(labels.into_iter().map(|b| b.label));

    pages
        .iter()
        .zip(all)
        .filter(|(page, _)| page.texts.iter().any(|t| t.text == "**"))
        .map(|(_, label)| label)
        .collect()
}

/// The label of the page that starts the scene `n` (from 0) in the last layout.
fn page_of(s: &Session, n: usize) -> String {
    let line = s.script_pages().unwrap().scenes[n].line;
    let pages = s.script_pages().unwrap();

    pages
        .breaks
        .iter()
        .rev()
        .find(|b| b.line <= line)
        .map_or_else(|| "1".to_owned(), |b| b.label.clone())
}

/// The label of the page the first line with `text` is printed on.
fn page_at(s: &Session, text: &str) -> String {
    let at = s
        .script_text()
        .lines()
        .position(|l| l.contains(text))
        .unwrap();
    let pages = s.script_pages().unwrap();
    let page = pages.breaks.iter().rev().find(|b| b.line <= at);

    page.map_or_else(|| "1".to_owned(), |b| b.label.clone())
}

fn row(cells: [&str; 5]) -> Vec<String> {
    cells.iter().map(|c| (*c).to_owned()).collect()
}

#[test]
fn a_scene_new_changed_moved_or_struck_has_its_row() {
    let mut s = session("revrep-rows", 5);
    lock(&mut s);
    let struck = page_of(&s, 2);

    // Scene 2: two lines on two pages. Scene 3 struck. Scene 5 moved to the front. Scene 6 new.
    let text = s
        .script_text()
        .replace(&scene(3), "")
        .replace("Scene 2 line 5.", "Scene 2 changed 5.")
        .replace("Scene 2 line 15.", "Scene 2 changed 15.");
    let moved = text.find("INT. ROOM 5").unwrap();
    let text = format!("{}{}{}", &text[moved..], &text[..moved], scene(6));
    s.set_script_text(&text);

    let rows = rows(&mut s, "revrep-rows-file");

    // The pages as the layout the report used has them.
    let first = page_at(&s, "Scene 2 changed 5.");
    let second = page_at(&s, "Scene 2 changed 15.");
    let (new_first, new_last) = (page_at(&s, "INT. ROOM 6"), page_at(&s, "Scene 6 line 19."));
    assert_ne!(first, second);
    assert_ne!(new_first, new_last);
    assert_eq!(
        rows,
        [
            row(["Szene", "Kopf", "Änderung", "Seiten", "Farbe"]),
            row(["5", "INT. ROOM 5 - DAY", "verschoben", "", "Blau"]),
            row([
                "2",
                "INT. ROOM 2 - DAY",
                "geändert",
                &format!("{first}, {second}"),
                "Blau"
            ]),
            row(["3", "INT. ROOM 3 - DAY", "gestrichen", &struck, "Blau"]),
            row([
                "6",
                "INT. ROOM 6 - DAY",
                "neu",
                &format!("{new_first}, {new_last}"),
                "Blau"
            ]),
        ]
    );

    // The pages of the rows are the pages the PDF marks, no more.
    let listed: BTreeSet<String> = [first, second, new_first, new_last].into();
    assert_eq!(marked_labels(&mut s), listed);
}

#[test]
fn without_a_locked_version_there_is_no_revision() {
    let mut s = session("revrep-none", 2);
    s.save(OnOutside::Ask).unwrap();
    let path = dir_of("revrep-none-file").with_extension("csv");

    let result = s.export_report(
        Report::Revisions,
        ReportFormat::Csv,
        &path,
        Language::German,
    );

    assert!(
        matches!(result, Err(ServiceError::NoVersions)),
        "{result:?}"
    );
    assert!(!path.exists());
    assert_eq!(
        error_text(Language::German, &ServiceError::NoVersions),
        "Es gibt noch keine gesperrte Fassung."
    );
}

#[test]
fn without_a_change_there_is_the_head_only() {
    let mut s = session("revrep-same", 2);
    lock(&mut s);

    let rows = rows(&mut s, "revrep-same-file");

    assert_eq!(
        rows,
        [row(["Szene", "Kopf", "Änderung", "Seiten", "Farbe"])]
    );
}

#[test]
fn the_report_is_a_pdf_a_sheet_and_a_workbook() {
    let mut s = session("revrep-formats", 2);
    lock(&mut s);
    let text = s
        .script_text()
        .replace("Scene 2 line 5.", "Scene 2 changed 5.");
    s.set_script_text(&text);

    for format in ReportFormat::ALL {
        let path = dir_of("revrep-formats-file").with_extension(format.name());
        s.export_report(Report::Revisions, format, &path, Language::German)
            .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let text = String::from_utf8_lossy(&bytes);

        match format {
            ReportFormat::Pdf => assert!(bytes.starts_with(b"%PDF"), "pdf"),
            ReportFormat::Csv => assert!(text.contains("geändert"), "csv"),
            ReportFormat::Ods | ReportFormat::Xlsx => {
                assert!(bytes.starts_with(b"PK\x03\x04"), "{}", format.name());
                assert!(text.contains("Revisionen"), "{}", format.name());
                assert!(text.contains("geändert"), "{}", format.name());
            }
        }
    }
}

#[test]
fn a_scene_that_only_lost_lines_has_no_marked_page() {
    let mut s = session("revrep-deleted", 2);
    lock(&mut s);
    let text = s.script_text().replace("Scene 2 line 5.\n\n", "");
    s.set_script_text(&text);

    let rows = rows(&mut s, "revrep-deleted-file");

    // The PDF marks added lines only, so the scene has no page to list.
    assert_eq!(
        rows[1..],
        [row(["2", "INT. ROOM 2 - DAY", "geändert", "", "Blau"])]
    );
    assert!(marked_labels(&mut s).is_empty());
}
