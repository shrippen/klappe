//! Which format checks run (K-23): a choice of the project, kept with it.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use klappe_model::Numbering;
use klappe_services::{
    lint_lines, FormatCheck, FormatCheckRow, FormatChecks, Language, OnOutside, ProjectEdit,
    Session, Switch,
};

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

    let off = FormatChecks::default().with(FormatCheck::EdgeSpace, Switch::Off);
    s.set_format_checks(off);
    assert!(s.is_dirty());
    s.save(OnOutside::Ask).unwrap();
    drop(s);

    let again = Session::open(&dir).unwrap();

    assert_eq!(again.project().format_checks, off);
    assert!(!again.overview().format_checks.edge_space);
}

/// A setting, no edit: undo of the edit before it leaves the choice as it is.
#[test]
fn undo_and_redo_keep_the_choice() {
    let mut s = Session::create(&fresh("format-checks-undo"), "Film", Language::German).unwrap();
    let off = FormatChecks::default().with(FormatCheck::EdgeSpace, Switch::Off);
    s.edit_project(ProjectEdit::SetNumbering {
        numbering: Numbering::Camera,
    })
    .unwrap();
    s.set_format_checks(off);

    s.undo();
    assert_eq!(s.project().format_checks, off);
    s.redo();
    assert_eq!(s.project().format_checks, off);
}

#[test]
fn a_switched_off_check_is_gone_from_the_project_s_lines() {
    let dir = fresh("format-checks-lines");
    let mut s = Session::create(&dir, "Film", Language::German).unwrap();
    let text = "INT. SAAL - TAG\n\nText. \n";

    let before = lint_lines(Language::German, text, &s.project().format_checks);
    s.set_format_checks(FormatChecks::default().with(FormatCheck::EdgeSpace, Switch::Off));
    let after = lint_lines(Language::German, text, &s.project().format_checks);

    assert_eq!(before, ["Zeile 3: Leerzeichen am Rand der Zeile"]);
    assert!(after.is_empty());
}

#[test]
fn the_list_has_every_check_with_both_texts_in_both_languages() {
    let rows = FormatCheckRow::all();
    let names: Vec<&str> = rows.iter().map(|r| r.name).collect();

    assert_eq!(
        names,
        [
            "lowercase_character",
            "orphan_parenthetical",
            "double_blank",
            "edge_space",
            "heading_without_time"
        ]
    );
    for language in [Language::German, Language::English] {
        for row in &rows {
            for prefix in ["lint.", "project.check."] {
                let key = format!("{prefix}{}", row.key);

                assert_ne!(language.text(&key), key, "{key} missing");
            }
        }
    }
}
