//! Notes `[[…]]` reach no print: not the screenplay PDF, its bookmarks and title page, the
//! sides, the treatment or the changed pages.
#![allow(clippy::unwrap_used)]

mod session_common;

use std::path::{Path, PathBuf};

use klappe_model::ScriptPaper;
use klappe_services::{
    Language, OnOutside, Report, ReportFormat, Revisions, SceneNumbers, ScriptPrint, ServiceError,
    Session, ShotOrder,
};
use session_common::{copy, print_texts};

const NOTE: &str = "GEHEIM";

const BOOK: &str = "Title: Nacht [[GEHEIM]]\nAuthor: Ina [[GEHEIM]]\n\n# Akt eins [[GEHEIM]]\n\n\
INT. SAAL [[GEHEIM]] - TAG\n\n= Sie kommt. [[GEHEIM]]\n\nAnna geht [[GEHEIM]] los.\n\n\
ANNA\nHallo [[GEHEIM]] du.\n";

fn open(name: &str, book: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::German).unwrap();
    s.set_script_text(book);
    s.save(OnOutside::Ask).unwrap();

    s
}

fn print(revisions: Revisions) -> ScriptPrint {
    ScriptPrint {
        scene_numbers: SceneNumbers::Shown,
        language: Language::German,
        revisions,
        ..ScriptPrint::default()
    }
}

fn out(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.pdf"))
}

fn read(path: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned()
}

#[test]
fn the_screenplay_and_the_sides_hold_no_note() {
    let mut s = open("notes-print-book", BOOK);

    let path = out("notes-print-book");
    s.export_script_pdf(&path, &print(Revisions::Off)).unwrap();
    let pdf = read(&path);
    assert!(pdf.contains("(Hallo du.) Tj"), "{pdf}");
    assert!(!pdf.contains(NOTE), "{pdf}");

    let path = out("notes-print-sides");
    s.export_sides_pdf(&path, "Anna", &print(Revisions::Off))
        .unwrap();
    assert!(!read(&path).contains(NOTE));
}

#[test]
fn the_treatment_holds_no_note() {
    let s = open("notes-print-treatment", BOOK);

    let path = out("notes-print-treatment");
    s.export_treatment_pdf(&path, ScriptPaper::A4).unwrap();

    let pdf = read(&path);
    assert!(!pdf.contains(NOTE), "{pdf}");
}

/// A note added since the lock changes nothing on paper, so no page is a changed one.
#[test]
fn a_new_note_changes_no_page() {
    let mut s = open("notes-print-changed", "INT. SAAL - TAG\n\nAnna geht.\n");
    s.lock_version("Eins", Language::German, OnOutside::Ask)
        .unwrap();
    // The lock wrote the scene numbers into the text.
    let noted = s.script_text().replace(
        "Anna geht.",
        "Anna geht. [[neu]]\n[[noch eine]] [[und eine]]",
    );
    s.set_script_text(&noted);

    let path = out("notes-print-changed");
    let result = s.export_script_pdf(&path, &print(Revisions::ChangedPages));

    assert!(
        matches!(result, Err(ServiceError::NoChangedPages)),
        "{result:?}"
    );
}

/// A new line of nothing but a bracketed or starred note prints nothing either.
#[test]
fn a_new_note_in_marks_changes_no_page() {
    let mut s = open(
        "notes-print-marks",
        "INT. SAAL - TAG\n\nANNA\nHallo.\n*lacht laut*\n",
    );
    s.lock_version("Eins", Language::German, OnOutside::Ask)
        .unwrap();
    let noted = s
        .script_text()
        .replace("Hallo.", "([[neu]])\nHallo.\n*[[neu]] [[und]]*")
        .replace("*lacht", "*[[neu]] lacht");
    s.set_script_text(&noted);

    let path = out("notes-print-marks");
    let result = s.export_script_pdf(&path, &print(Revisions::ChangedPages));

    assert!(
        matches!(result, Err(ServiceError::NoChangedPages)),
        "{result:?}"
    );
}

/// The printed plan and the name of its file hold no note of the heading.
#[test]
fn the_plan_prints_hold_no_note() {
    let mut s = Session::open(&copy("notes-print-plan-book")).unwrap();
    let noted = s
        .script_text()
        .replace("SÄNGERSAAL", "SÄNGERSAAL [[GEHEIM]]");
    s.set_script_text(&noted);
    s.save(OnOutside::Ask).unwrap();

    assert_eq!(s.plan_title(), "12 · INT. SÄNGERSAAL – TAG · Plan A");

    let path = out("notes-print-plan");
    s.export_pdf(
        &path,
        klappe_services::Paper::A4,
        print_texts(),
        ShotOrder::Cut,
    )
    .unwrap();
    assert!(!read(&path).contains(NOTE));

    let path = path.with_extension("svg");
    s.export_svg(&path, klappe_services::Paper::A4, print_texts())
        .unwrap();
    assert!(!read(&path).contains(NOTE));
}

/// No report but the one of notes and synopses holds a note: not in headings, place names,
/// times of day or the replies of a figure.
#[test]
fn the_reports_hold_no_note() {
    let book = "INT. SAAL [[GEHEIM]] - TAG [[GEHEIM]]\n\nAnna [[GEHEIM]] geht.\n\n\
ANNA [[GEHEIM]]\n([[GEHEIM]])\nHallo.\n(leise [[GEHEIM]])\nDu [[GEHEIM]].\n\n\
@Bert [[GEHEIM]]\nJa.\n\nINT. SAAL [[GEHEIM]] NORD - TAG\n\nNichts.\n\n\
EXT. HOF - NACHT [[GEHEIM]]\n\n= Er wartet. [[GEHEIM]]\n\nER [[GEHEIM]] wartet.\n";
    let mut s = open("notes-print-reports", book);
    s.lock_version("Eins", Language::German, OnOutside::Ask)
        .unwrap();
    let changed = s.script_text().replace("wartet.\n", "bleibt.\n");
    s.set_script_text(&changed);
    s.save(OnOutside::Ask).unwrap();

    for report in Report::ALL.into_iter().filter(|r| *r != Report::Notes) {
        let path = out("notes-print-report").with_extension("csv");
        let written = match report {
            Report::Dialogue => {
                s.export_dialogue("anna", ReportFormat::Csv, &path, Language::German)
            }
            _ => s.export_report(report, ReportFormat::Csv, &path, Language::German),
        };
        // The reports of shoot days have nothing to say about a book.
        if matches!(written, Err(ServiceError::NoShootDays)) {
            continue;
        }
        written.unwrap();

        let csv = read(&path);
        assert!(!csv.to_uppercase().contains(NOTE), "{report:?}: {csv}");
    }
}

/// The figures and places a book with notes makes are those of the book without them.
#[test]
fn notes_make_no_figure_and_no_place_of_their_own() {
    let book = "INT. SAAL - TAG\n\nANNA [[GEHEIM]]\nHallo.\n\n@Bert [[GEHEIM]]\nJa.\n";
    let mut s = open("notes-print-names", book);
    let changed = s.script_text().replace("- TAG", "- [[TAG oder NACHT?]]");
    s.set_script_text(&changed);
    s.save(OnOutside::Ask).unwrap();

    let mut figures: Vec<String> = s
        .project()
        .characters
        .iter()
        .map(|c| c.name.clone())
        .chain(s.pending_figures().iter().map(|p| p.name.clone()))
        .map(|name| name.to_uppercase())
        .collect();
    figures.sort();
    assert_eq!(figures, ["ANNA", "BERT"]);

    let places: Vec<&str> = s.places().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(places, ["SAAL"]);
    assert!(s.pending_places().is_empty(), "{:?}", s.pending_places());
}
