//! The screenplay as a Fade In file: written and read back (K-07).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{fadein_loss_text, Language, ServiceError, Session};

const BOOK: &str = "Title: Nachtwache\nAuthor: Ada Müller\n\nINT. SÄNGERSAAL - TAG #1#\n\n= Elisabeth kommt an.\n\nLicht fällt *durch* die Fenster. [[Regie]]\n\n# Akt\n\nELISABETH\nDer Weg war vereist.\n";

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

#[test]
fn the_file_is_read_by_the_reader_of_fade_in_files() {
    let path = out("fadeout-read.fadein");
    let loss = session("fadeout-out", BOOK)
        .export_script_fadein(&path)
        .unwrap();
    assert_eq!((loss.sections, loss.notes), (1, 1));

    let xml = klappe_store::load_fadein_file(&path).unwrap();
    let (script, read_loss) = klappe_script::read_fadein(&xml).unwrap();

    assert_eq!(
        script.title_page[0],
        ("Title".to_owned(), "Nachtwache".to_owned())
    );
    assert_eq!(script.elements.len(), 5);
    assert_eq!(read_loss, klappe_script::FadeInLoss::default());
}

#[test]
fn the_book_goes_out_and_comes_back() {
    let path = out("fadeout-roundtrip.fadein");
    session("fadeout-rt-out", BOOK)
        .export_script_fadein(&path)
        .unwrap();

    let mut other = session("fadeout-rt-in", "");
    let report = other.import_script(&path).unwrap();

    assert_eq!(report.scenes, 1);
    let text = other.script_text();
    assert!(text.contains("Title: Nachtwache"), "{text}");
    assert!(text.contains("INT. SÄNGERSAAL - TAG #1#"), "{text}");
    assert!(text.contains("= Elisabeth kommt an."), "{text}");
    assert!(text.contains("Licht fällt *durch* die Fenster."), "{text}");
    assert!(text.contains("ELISABETH\nDer Weg war vereist."), "{text}");
    assert!(!text.contains("Regie"), "{text}");
}

#[test]
fn the_archive_holds_the_one_document() {
    let path = out("fadeout-zip.fadein");
    session("fadeout-zip", BOOK)
        .export_script_fadein(&path)
        .unwrap();

    let bytes = std::fs::read(&path).unwrap();
    let xml = klappe_store::load_fadein_file(&path).unwrap();

    assert!(bytes.starts_with(b"PK"));
    assert!(xml.contains("<document "));
}

#[test]
fn what_is_left_out_is_worded() {
    let path = out("fadeout-loss.fadein");
    let loss = session("fadeout-loss", BOOK)
        .export_script_fadein(&path)
        .unwrap();

    assert_eq!(
        fadein_loss_text(Language::English, &loss),
        "Not in the Fade In file: sections 1, notes 1, title page: order of fields 1"
    );
    assert_eq!(
        fadein_loss_text(Language::German, &loss),
        "Nicht in der Fade-In-Datei: Abschnitte 1, Notizen 1, Titelseite: Reihenfolge der Felder 1"
    );
    assert_eq!(fadein_loss_text(Language::German, &Default::default()), "");
}

#[test]
fn a_boneyard_is_counted_as_left_out() {
    let text = format!("{BOOK}\n/* alt */\n");
    let path = out("fadeout-boneyard.fadein");

    let loss = session("fadeout-boneyard", &text)
        .export_script_fadein(&path)
        .unwrap();

    assert_eq!(loss.boneyards, 1);
}

#[test]
fn no_screenplay_writes_no_file() {
    let path = out("fadeout-none.fadein");
    let _ = std::fs::remove_file(&path);

    let result = session("fadeout-none", "").export_script_fadein(&path);

    assert!(matches!(result, Err(ServiceError::NoScript)));
    assert!(!path.exists());
}

#[test]
fn the_offered_name_has_the_extension() {
    let s = session("fadeout-offer", BOOK);

    let path = s.offered_file("Nachtwache", "fadein");

    assert_eq!(path.file_name().unwrap(), "Nachtwache.fadein");
}

#[test]
fn the_paper_of_the_project_is_the_paper_of_the_file() {
    let mut s = session("fadeout-paper", BOOK);
    let setup = klappe_services::ScriptSetup {
        paper: klappe_services::ScriptPaper::Letter,
        ..s.project().script.clone()
    };
    s.set_script_setup(setup);
    let path = out("fadeout-paper.fadein");

    s.export_script_fadein(&path).unwrap();

    let xml = klappe_store::load_fadein_file(&path).unwrap();
    assert!(
        xml.contains("page_width=\"2159\" page_height=\"2794\""),
        "{xml}"
    );
}

#[test]
fn the_new_counts_are_worded() {
    let loss = klappe_services::FadeInWriteLoss {
        title_order: 1,
        dual_voices: 2,
        ..Default::default()
    };

    assert_eq!(
        fadein_loss_text(Language::German, &loss),
        "Nicht in der Fade-In-Datei: Titelseite: Reihenfolge der Felder 1, Doppeldialog ohne erste Stimme 2"
    );
    assert_eq!(
        fadein_loss_text(Language::English, &loss),
        "Not in the Fade In file: title page: order of fields 1, dual dialogue without a first voice 2"
    );
}
