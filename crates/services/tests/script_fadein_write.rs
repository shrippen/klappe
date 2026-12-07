//! The screenplay as a Fade In file: written and read back (K-07).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    error_text, fadein_loss_text, osf_loss_text, Language, ServiceError, Session,
};

const BOOK: &str = "Title: Nachtwache\nAuthor: Ada Müller\n\nINT. SÄNGERSAAL - TAG #1#\n\n= Elisabeth kommt an.\n\nLicht fällt *durch* die Fenster. [[Regie]]\n\n# Akt\n\nELISABETH\nDer Weg war vereist.\n";

/// `BOOK` with a note no paragraph stands before, which Fade In has no place for.
const BOOK_LOST_NOTE: &str =
    "Title: Nachtwache\nAuthor: Ada Müller\n\n[[Vorweg]]\n\nINT. SÄNGERSAAL - TAG #1#\n\n# Akt\n";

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
    assert_eq!((loss.sections, loss.notes), (1, 0));

    let xml = klappe_store::load_fadein_file(&path).unwrap();
    let (script, read_loss) = klappe_script::read_fadein(&xml).unwrap();

    assert_eq!(
        script.title_page[0],
        ("Title".to_owned(), "Nachtwache".to_owned())
    );
    // Heading, synopsis, action, its note, cue and dialogue.
    assert_eq!(script.elements.len(), 6);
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
    assert!(text.contains("[[Regie]]"), "{text}");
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
    let loss = session("fadeout-loss", BOOK_LOST_NOTE)
        .export_script_fadein(&path)
        .unwrap();

    assert_eq!(
        fadein_loss_text(Language::English, &loss),
        "Not in the Fade In file: sections 1, notes 1"
    );
    assert_eq!(
        fadein_loss_text(Language::German, &loss),
        "Nicht in der Fade-In-Datei: Abschnitte 1, Notizen 1"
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
        ..s.project().script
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
fn the_count_of_a_second_voice_is_worded() {
    let loss = klappe_services::FadeInWriteLoss {
        dual_voices: 2,
        ..Default::default()
    };

    assert_eq!(
        fadein_loss_text(Language::German, &loss),
        "Nicht in der Fade-In-Datei: Doppeldialog ohne erste Stimme 2"
    );
    assert_eq!(
        fadein_loss_text(Language::English, &loss),
        "Not in the Fade In file: dual dialogue without a first voice 2"
    );
}

/// K-09: the same XML without the archive, read back by `import_script`.
#[test]
fn an_osf_file_is_plain_xml_and_comes_back() {
    let path = out("osfout-roundtrip.osf");
    let loss = session("osfout-out", BOOK)
        .export_script_osf(&path)
        .unwrap();
    assert_eq!((loss.sections, loss.notes), (1, 0));

    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"<?xml"));

    let mut other = session("osfout-in", "");
    let report = other.import_script(&path).unwrap();

    assert_eq!(report.scenes, 1);
    let text = other.script_text();
    assert!(text.contains("Title: Nachtwache"), "{text}");
    assert!(text.contains("ELISABETH\nDer Weg war vereist."), "{text}");
}

#[test]
fn an_xml_file_with_the_osf_root_is_read() {
    let path = out("osfout-xml.xml");
    session("osfout-xml-out", BOOK)
        .export_script_osf(&path)
        .unwrap();

    let mut other = session("osfout-xml-in", "");
    let report = other.import_script(&path).unwrap();

    assert_eq!(report.scenes, 1);
}

#[test]
fn an_xml_file_without_the_osf_root_is_refused_and_changes_nothing() {
    let path = out("osfout-other.xml");
    std::fs::write(
        &path,
        "<?xml version=\"1.0\"?>\n<document><p>x</p></document>",
    )
    .unwrap();
    let mut s = session("osfout-other", "INT. HOF - TAG\n");

    let error = s.import_script(&path).unwrap_err();

    assert!(matches!(error, ServiceError::NotOsf(_)), "{error:?}");
    assert_eq!(
        error_text(Language::German, &error),
        "Keine Open-Screenplay-Datei: the root is <document>, not <document type=\"Open Screenplay Format document\">"
    );
    assert_eq!(
        error_text(Language::English, &error),
        "Not an Open Screenplay file: the root is <document>, not <document type=\"Open Screenplay Format document\">"
    );
    assert_eq!(s.script_text(), "INT. HOF - TAG\n");
}

#[test]
fn what_an_osf_file_lacks_is_worded() {
    let path = out("osfout-loss.osf");
    let loss = session("osfout-loss", BOOK_LOST_NOTE)
        .export_script_osf(&path)
        .unwrap();

    assert_eq!(
        osf_loss_text(Language::English, &loss),
        "Not in the OSF file: sections 1, notes 1"
    );
    assert_eq!(
        osf_loss_text(Language::German, &loss),
        "Nicht in der OSF-Datei: Abschnitte 1, Notizen 1"
    );
}

#[test]
fn a_broken_osf_file_is_named_open_screenplay() {
    let path = out("osfout-broken.osf");
    std::fs::write(&path, "<foo/>").unwrap();
    let mut s = session("osfout-broken", "");

    let error = s.import_script(&path).unwrap_err();

    assert!(matches!(error, ServiceError::NotOsf(_)), "{error:?}");
    assert!(error_text(Language::English, &error).starts_with("Not an Open Screenplay file"));
}
