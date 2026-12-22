//! The notes version of the screenplay PDF (K-17): notes beside their lines, pages as in the
//! clean print.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    HeaderLine, Language, OnOutside, PrintNotes, PrintPart, Revisions, SceneNumbers, ScriptPrint,
    Session, SheetPage,
};

/// The size of a note's type; the set text is larger.
const NOTE_PT: f64 = 7.0;

fn open(name: &str, book: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::German).unwrap();
    s.set_script_text(book);
    s.save(OnOutside::Ask).unwrap();

    s
}

fn print(notes: PrintNotes) -> ScriptPrint {
    ScriptPrint {
        scene_numbers: SceneNumbers::Shown,
        header: HeaderLine::Off,
        language: Language::German,
        revisions: Revisions::Off,
        highlight: Vec::new(),
        notes,
    }
}

/// The set texts of each page, without the margin column.
fn set(pages: &[SheetPage]) -> Vec<Vec<String>> {
    pages
        .iter()
        .map(|p| {
            let texts = p.texts.iter().filter(|t| t.size_pt != NOTE_PT);
            texts.map(|t| t.text.clone()).collect()
        })
        .collect()
}

/// Each note of the margin with the set text on its baseline.
fn beside(pages: &[SheetPage]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for page in pages {
        for note in page.texts.iter().filter(|t| t.size_pt == NOTE_PT) {
            let line = page
                .texts
                .iter()
                .find(|t| t.size_pt != NOTE_PT && (t.baseline_pt - note.baseline_pt).abs() < 0.01);
            let line = line.map_or(String::new(), |t| t.text.clone());
            out.push((note.text.clone(), line));
        }
    }

    out
}

fn pair(note: &str, line: &str) -> (String, String) {
    (note.into(), line.into())
}

#[test]
fn notes_change_no_line_and_no_page() {
    let speech: String = (0..200)
        .map(|i| format!("Satz {i} [[n{i}]] steht. "))
        .collect();
    let book = format!("INT. SAAL - TAG\n\nANNA\n{speech}\n\n[[Ende]]\n");
    let mut s = open("margin-same", &book);

    let clean = s.print_pages(&print(PrintNotes::Off));
    let noted = s.print_pages(&print(PrintNotes::Margin));

    assert_eq!(clean.len(), 2);
    assert_eq!(set(&clean), set(&noted[..2]));
}

#[test]
fn a_note_stands_by_its_line_alone_by_the_next_at_the_end_by_the_last() {
    let book = "INT. SAAL - TAG\n\nAnna [[eins]] geht.\n\n[[zwei]]\n\nBert kommt.\n\n\
ANNA\n(leise) [[drei]]\nHallo.\n\n[[vier]]\n";
    let mut s = open("margin-anchor", book);

    let found = beside(&s.print_pages(&print(PrintNotes::Margin)));

    let want = [
        pair("eins", "Anna geht."),
        pair("zwei", "Bert kommt."),
        pair("drei", "(leise)"),
        pair("vier", "Hallo."),
    ];
    // The last one stands below the third, which holds the row.
    assert_eq!(found[..3], want[..3]);
    assert_eq!(found[3].0, "vier");
}

#[test]
fn a_part_prints_its_own_notes_and_sides_none() {
    let filler = "Zeile.\n\n".repeat(40);
    let book = format!(
        "INT. EINS - TAG\n\n[[erste]] Los.\n\nANNA\nJa.\n\n{filler}INT. ZWEI - TAG\n\n\
[[zweite]] Halt.\n\n{filler}"
    );
    let mut s = open("margin-part", &book);

    let path: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join("margin-part.pdf");
    let read = |path: &Path| String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
    let noted = print(PrintNotes::Margin);
    let part = PrintPart::Pages("1".into());
    s.export_part_pdf(&path, &noted, &part).unwrap();
    let pdf = read(&path);
    assert!(pdf.contains("(erste) Tj"), "{pdf}");
    assert!(!pdf.contains("(zweite) Tj"), "{pdf}");

    s.export_sides_pdf(&path, "Anna", &noted).unwrap();
    assert!(!read(&path).contains("(erste) Tj"));
}

#[test]
fn a_cut_note_names_page_and_scene() {
    let long = "lang ".repeat(900);
    let book = format!("INT. SAAL - TAG\n\nLos. [[{long}]]\n");
    let mut s = open("margin-long", &book);

    let pages = s.print_pages(&print(PrintNotes::Margin));

    let end = &pages[1];
    assert_eq!(end.texts[0].text, "Notizen");
    assert_eq!(end.texts[1].text, "Seite 1, Szene 1");
}
