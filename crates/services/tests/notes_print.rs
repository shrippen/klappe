//! Notes `[[…]]` reach no print: not the screenplay PDF, its bookmarks and title page, the
//! sides, the treatment or the changed pages.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::ScriptPaper;
use klappe_services::{
    HeaderLine, Language, OnOutside, PrintNotes, Revisions, SceneNumbers, ScriptPrint,
    ServiceError, Session,
};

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
        header: HeaderLine::Title,
        language: Language::German,
        revisions,
        highlight: Vec::new(),
        notes: PrintNotes::Off,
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
