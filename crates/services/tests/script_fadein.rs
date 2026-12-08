//! A Fade In file read into the book (K-02).
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{ImportReport, Language, ServiceError, Session};

/// An invented screenplay in the shape Fade In writes: `document.xml` deflated in a ZIP
/// archive (Python `zipfile`, `ZIP_DEFLATED`), beside a file the reader ignores.
const FILE: &str = "../../testdata/nachtwache.fadein";

fn session(name: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    Session::create(&dir, "Nachtwache", Language::English).unwrap()
}

#[test]
fn a_fadein_file_becomes_the_book_and_the_register() {
    let mut s = session("fadein-import");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE);

    let report = s.import_script(&path).unwrap();

    assert_eq!(
        (report.scenes, report.created, report.styles_lost),
        (2, 2, 0)
    );
    // The one bookmark of the file is not kept, and the report says so.
    assert_eq!(
        (
            report.marks_lost,
            report.layout_lost,
            report.unknown_lost,
            report.title_lost
        ),
        (1, 0, 0, 0)
    );
    // `>` forces the transition: `SCHNITT:` alone would read as action.
    assert_eq!(
        s.script_text(),
        "Title: Nachtwache\nCredit: von\nAuthor: Ada Müller\n\n\
         INT. SÄNGERSAAL - TAG\n\n= Elisabeth kommt an.\n\n\
         Licht fällt *durch* die Fenster.\n\n\
         ELISABETH\n(leise)\nDer Weg war vereist & lang.\n\n\
         >SCHNITT:\n\nEXT. HOF - NACHT\n\nSchnee.\n"
    );
}

#[test]
fn a_file_that_is_no_archive_is_refused_and_changes_nothing() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join("fadein-bad.fadein");
    std::fs::write(&path, "<document/>").unwrap();
    let mut s = session("fadein-bad");
    s.set_script_text("INT. HOF - TAG\n");

    let error = s.import_script(&path).unwrap_err();

    assert!(matches!(error, ServiceError::Store(_)), "{error:?}");
    assert_eq!(s.script_text(), "INT. HOF - TAG\n");
}

/// The line on what an import could not keep is worded by the session, in the language asked for.
#[test]
fn the_import_report_words_what_was_lost() {
    let report = ImportReport {
        marks_lost: 3,
        layout_lost: 2,
        unknown_lost: 1,
        title_lost: 1,
        ..ImportReport::default()
    };

    assert_eq!(
        report.lost_text(Language::German),
        "Nicht übernommen: Lesezeichen 3, Formatierung 2, Absätze nur als Handlung 1, Titelzeilen ohne Feld 1"
    );
    assert_eq!(
        ImportReport {
            layout_lost: 2,
            ..ImportReport::default()
        }
        .lost_text(Language::English),
        "Not kept: formatting 2"
    );
    assert_eq!(ImportReport::default().lost_text(Language::German), "");
}
