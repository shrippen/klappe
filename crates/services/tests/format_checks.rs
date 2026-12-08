//! Which format checks run (K-23): a choice of the project, kept with it.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use klappe_services::{lint_lines, FormatChecks, Language, OnOutside, Session, Switch};

fn fresh(name: &str) -> std::path::PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);

    dir
}

#[test]
fn the_choice_is_saved_and_read_back() {
    let dir = fresh("format-checks-session");
    let mut s = Session::create(&dir, "Film", Language::German).unwrap();
    assert_eq!(s.project().format_checks, FormatChecks::default());

    let off = FormatChecks::default()
        .with("edge_space", Switch::Off)
        .unwrap();
    s.set_format_checks(off);
    assert!(s.is_dirty());
    s.save(OnOutside::Ask).unwrap();
    drop(s);

    let again = Session::open(&dir).unwrap();

    assert_eq!(again.project().format_checks, off);
    assert!(!again.overview().format_checks.edge_space);
}

#[test]
fn a_switched_off_check_is_gone_from_the_project_s_lines() {
    let dir = fresh("format-checks-lines");
    let mut s = Session::create(&dir, "Film", Language::German).unwrap();
    let text = "INT. SAAL - TAG\n\nText. \n";

    let before = lint_lines(Language::German, text, &s.project().format_checks);
    s.set_format_checks(
        FormatChecks::default()
            .with("edge_space", Switch::Off)
            .unwrap(),
    );
    let after = lint_lines(Language::German, text, &s.project().format_checks);

    assert_eq!(before, ["Zeile 3: Leerzeichen am Rand der Zeile"]);
    assert!(after.is_empty());
}
