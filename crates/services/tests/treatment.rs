//! The treatment (K-18): the synopses of the book as running text, and the synopsis column of
//! the scene report.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Project, Scene, ScriptPaper};
use klappe_services::{
    error_text, treatment_missing_text, Language, Report, ReportFormat, ServiceError, Session,
};

const BOOK: &str = "Title: Nachtwache\nAuthor: Anna Weber\n\n\
# AKT EINS\n\n\
INT. SAAL – TAG #1#\n\n= Anna kommt an.\n= Sie *wartet*.[[Notiz]]\n\nAnna wartet.\n\n\
EXT. HOF – NACHT #2#\n\nEin Hund.\n\n\
## Zweiter Teil\n\n= Der Teil beginnt.\n\n\
INT. KELLER – NACHT #3#\n\n= Er findet die Seiten.\n\nText.\n\n\
.OMITTED #4#\n\n= Gestrichen.\n\n";

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

fn open(name: &str, book: &str) -> (Session, PathBuf) {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    for (id, number, heading) in [
        ("aaaa", "1", "INT. SAAL – TAG"),
        ("bbbb", "2", "EXT. HOF – NACHT"),
        ("cccc", "3", "INT. KELLER – NACHT"),
    ] {
        project.scenes.push(Scene {
            id: id.into(),
            number: number.into(),
            heading: heading.into(),
            state: BookState::InBook,
            ..Scene::default()
        });
    }
    // Struck from the book: it is not in the text.
    project.scenes.push(Scene {
        id: "dddd".into(),
        number: "9".into(),
        heading: "INT. SPEICHER – TAG".into(),
        state: BookState::NotInBook,
        ..Scene::default()
    });
    klappe_store::save(&dir, &project, Some(book)).unwrap();

    (Session::open(&dir).unwrap(), dir)
}

/// The strings of the PDF's text operators, in file order.
fn texts(pdf: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(pdf)
        .lines()
        .filter_map(|l| l.strip_suffix(") Tj ET"))
        .filter_map(|l| l.split_once(" Td (").map(|(_, t)| t.to_owned()))
        .collect()
}

#[test]
fn the_treatment_runs_in_book_order_under_the_sections() {
    let (s, dir) = open("treatment-order", BOOK);
    let path = dir.join("t.pdf");

    let missing = s.export_treatment_pdf(&path, ScriptPaper::A4).unwrap();

    let pdf = std::fs::read(&path).unwrap();
    assert_eq!(
        texts(&pdf),
        [
            "NACHTWACHE",
            "Anna Weber",
            "AKT EINS",
            "Anna kommt an. Sie wartet.",
            "Zweiter Teil",
            "Der Teil beginnt.",
            "Er findet die Seiten.",
        ]
    );
    // No heading and no number of a scene; scene 2 has no synopsis; 9 is struck, 4 omitted.
    assert!(!String::from_utf8_lossy(&pdf).contains("SAAL"));
    assert_eq!(missing, ["2"]);
}

#[test]
fn the_message_names_the_scenes_left_out() {
    let numbers = ["7", "12", "19"].map(str::to_owned);

    assert_eq!(
        treatment_missing_text(Language::German, &numbers),
        "3 Szenen ohne Synopse (7, 12, 19)"
    );
    assert_eq!(
        treatment_missing_text(Language::English, &numbers[..1]),
        "1 scene without a synopsis (7)"
    );
    assert_eq!(treatment_missing_text(Language::German, &[]), "");
}

#[test]
fn a_paper_is_the_papers_and_the_project_keeps_its_own() {
    let (s, dir) = open("treatment-paper", BOOK);
    let path = dir.join("t.pdf");
    let own = s.project().script.paper;

    s.export_treatment_pdf(&path, ScriptPaper::Letter).unwrap();

    let pdf = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
    assert!(pdf.contains("/MediaBox [0 0 612 792]"), "{pdf}");
    assert_eq!(s.project().script.paper, own);
}

#[test]
fn no_synopsis_writes_nothing_and_says_so() {
    let (s, dir) = open("treatment-none", "INT. SAAL – TAG #1#\n\nAnna.\n\n");
    let path = dir.join("t.pdf");

    let error = s.export_treatment_pdf(&path, ScriptPaper::A4).unwrap_err();

    assert!(matches!(
        error,
        ServiceError::Export(klappe_export::ExportError::EmptyTreatment)
    ));
    assert_eq!(
        error_text(Language::German, &error),
        "Keine Szene hat eine Synopse"
    );
    assert!(!path.exists());
}

#[test]
fn no_scene_in_the_book_has_the_error_of_the_reports() {
    let dir = dir_of("treatment-empty");
    klappe_store::save(&dir, &Project::new("Test"), Some("")).unwrap();
    let s = Session::open(&dir).unwrap();
    let path = dir.join("t.pdf");

    let error = s.export_treatment_pdf(&path, ScriptPaper::A4).unwrap_err();

    assert!(matches!(error, ServiceError::NoBookScenes));
    assert!(!path.exists());
}

#[test]
fn a_long_synopsis_is_wrapped_in_the_pdf() {
    let long = "Ein Satz ".repeat(40);
    let book = format!("INT. SAAL – TAG #1#\n\n= {long}\n\nText.\n\n");
    let (s, dir) = open("treatment-wrap", &book);
    let path = dir.join("t.pdf");

    s.export_treatment_pdf(&path, ScriptPaper::A4).unwrap();

    let lines = texts(&std::fs::read(&path).unwrap());
    assert!(lines.len() > 4, "{lines:?}");
    assert!(lines.iter().all(|l| l.chars().count() <= 60), "{lines:?}");
}

#[test]
fn the_scene_report_has_the_synopses_joined() {
    let (mut s, dir) = open("treatment-report", BOOK);
    let path = dir.join("scenes.csv");

    s.export_report(Report::Scenes, ReportFormat::Csv, &path, Language::English)
        .unwrap();

    let csv = std::fs::read_to_string(&path).unwrap();
    let rows: Vec<&str> = csv.lines().collect();
    assert!(rows[0].starts_with("Number,Heading,Synopsis,"), "{csv}");
    // Two synopses with ` / `, without notes and marks; none: an empty field.
    assert!(
        rows[1].starts_with("1,INT. SAAL – TAG,Anna kommt an. / Sie wartet.,"),
        "{csv}"
    );
    assert!(rows[2].starts_with("2,EXT. HOF – NACHT,,"), "{csv}");
    assert!(
        rows[3].starts_with("3,INT. KELLER – NACHT,Er findet die Seiten.,"),
        "{csv}"
    );
}

#[test]
fn a_section_after_an_omitted_scene_stays() {
    let book = "INT. SAAL – TAG #1#\n\n= Szene eins.\n\n.OMITTED #2#\n\n\
# AKT ZWEI\n\n= Akt zwei beginnt.\n\nINT. HOF – NACHT #3#\n\n= Szene drei.\n\n";
    let (s, dir) = open("treatment-omitted", book);
    let path = dir.join("t.pdf");

    s.export_treatment_pdf(&path, ScriptPaper::A4).unwrap();

    let lines = texts(&std::fs::read(&path).unwrap());
    assert_eq!(
        lines,
        [
            "TEST",
            "Szene eins.",
            "AKT ZWEI",
            "Akt zwei beginnt.",
            "Szene drei."
        ]
    );
}
