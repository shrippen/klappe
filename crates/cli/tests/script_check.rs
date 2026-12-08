//! `klappe-cli script-check` (K-23).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A copy of the example project.
fn project(name: &str) -> PathBuf {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&from, &dir);

    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        std::fs::copy(entry.path(), target).unwrap();
    }
}

fn check(dir: &Path, language: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(["script-check", "--project"])
        .arg(dir)
        .args(["--language", language])
        .output()
        .unwrap()
}

#[test]
fn a_clean_screenplay_exits_with_0() {
    let dir = project("cli-check-clean");

    let output = check(&dir, "en");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("No format problems found."));
}

#[test]
fn each_problem_is_a_line_and_the_exit_code_is_2() {
    let dir = project("cli-check-found");
    let script = dir.join("drehbuch.fountain");
    let text = std::fs::read_to_string(&script).unwrap();
    std::fs::write(&script, format!("{text}\nanna\nHallo.\n\nANNA\nJa.\n")).unwrap();

    let output = check(&dir, "de");

    assert_eq!(output.status.code(), Some(2));
    let out = String::from_utf8_lossy(&output.stdout);
    let line = text.matches('\n').count() + 2;
    assert_eq!(
        out.trim(),
        format!("Zeile {line}: Figur in Kleinschrift („anna“)")
    );
}

#[test]
fn the_english_line_words_the_problem_in_english() {
    let dir = project("cli-check-english");
    let script = dir.join("drehbuch.fountain");
    std::fs::write(&script, "INT. SAAL\n\nText.\n").unwrap();

    let output = check(&dir, "en");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "Line 1: Scene heading without a time of day (“INT. SAAL”)"
    );
}

#[test]
fn a_check_the_project_switched_off_is_missing() {
    let dir = project("cli-check-off");
    std::fs::write(dir.join("drehbuch.fountain"), "INT. SAAL\n\nText. \n").unwrap();

    let all = check(&dir, "en");
    assert_eq!(all.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&all.stdout).lines().count(), 2);

    let file = dir.join("projekt.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        format!("{text}\n[format_checks]\nedge_space = false\n"),
    )
    .unwrap();

    let less = check(&dir, "en");
    assert_eq!(less.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&less.stdout).trim(),
        "Line 1: Scene heading without a time of day (“INT. SAAL”)"
    );

    std::fs::write(
        &file,
        format!("{text}\n[format_checks]\nedge_space = false\nheading_without_time = false\n"),
    )
    .unwrap();
    let none = check(&dir, "en");
    assert!(none.status.success());
    assert!(String::from_utf8_lossy(&none.stdout).contains("No format problems found."));
}

#[test]
fn a_missing_project_exits_with_1() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-check-missing");
    let _ = std::fs::remove_dir_all(&dir);

    let output = check(&dir, "en");

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}
