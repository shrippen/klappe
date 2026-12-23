//! The screenplay as a Word file (K-13).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{DocxNotes, Language, SceneNumbers, ServiceError, Session};

const BOOK: &str =
    "Title: Nachtwache\nAuthor: Ada Müller\n\nINT. SÄNGERSAAL - TAG\n\nLicht. [[Regie]]\n";

fn session(name: &str, text: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut session = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    session.set_script_text(text);

    session
}

fn out(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// The archive as text: its entries are stored, not packed, so their names and XML are in it.
fn read(path: &Path) -> String {
    let bytes = std::fs::read(path).unwrap();
    assert!(bytes.starts_with(b"PK"));

    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn the_archive_holds_the_parts_of_a_word_file() {
    let path = out("word.docx");
    session("word-out", BOOK)
        .write_word(&path, SceneNumbers::Shown, DocxNotes::Comments)
        .unwrap();

    let archive = read(&path);
    for name in [
        "[Content_Types].xml",
        "_rels/.rels",
        "word/document.xml",
        "word/_rels/document.xml.rels",
        "word/styles.xml",
        "word/header1.xml",
        "word/header2.xml",
        "word/comments.xml",
    ] {
        assert!(archive.contains(name), "{name}");
    }
    // A heading without a number in the text is numbered by its place, as in the PDF.
    assert!(archive.contains(">1</w:t>"));
    assert!(archive.contains("Regie"));
}

#[test]
fn numbers_and_notes_are_left_out_unless_asked_for() {
    let path = out("word-plain.docx");
    session("word-plain", BOOK)
        .write_word(&path, SceneNumbers::Hidden, DocxNotes::Left)
        .unwrap();

    let archive = read(&path);
    assert!(!archive.contains(">1</w:t>"));
    assert!(!archive.contains("Regie"));
    assert!(!archive.contains("word/comments.xml"));
}

#[test]
fn no_screenplay_no_file() {
    let path = out("word-empty.docx");
    let _ = std::fs::remove_file(&path);

    let written = session("word-empty", "").write_word(&path, SceneNumbers::Shown, DocxNotes::Left);

    assert!(matches!(written, Err(ServiceError::NoScript)));
    assert!(!path.exists());
}

/// The texts of the runs in the archive, in order.
fn texts(path: &Path) -> Vec<String> {
    read(path)
        .split("</w:t>")
        .filter_map(|cut| cut.rsplit_once('>').map(|(_, text)| text.to_owned()))
        .collect()
}

#[test]
fn a_heading_in_a_note_keeps_the_numbers() {
    let book = "INT. A - TAG #11#\n\n[[Idee:\n  \nINT. ALT - TAG\n  \nraus]]\n\nINT. B - TAG #12#\n\nINT. C - TAG #13#\n";
    let path = out("word-numbers.docx");
    session("word-numbers", book)
        .write_word(&path, SceneNumbers::Shown, DocxNotes::Left)
        .unwrap();

    let texts = texts(&path);
    for (number, heading) in [("12", "INT. B - TAG"), ("13", "INT. C - TAG")] {
        let at = texts.iter().position(|t| t == heading).unwrap();
        assert_eq!(&texts[at - 1..=at + 1], [number, heading, number]);
    }
    assert!(!texts.iter().any(|t| t.contains("ALT")));
}
