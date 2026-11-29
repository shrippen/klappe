//! Every command on a project tells what its load noticed (audit 29.11.2026, finding 10).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use klappe_services::{Language, OnOutside, Session};

/// What the load note for an orphan scene file starts with, in English.
const NOTE: &str = "Scene without a register entry";

/// The example with one locked version and a scene file without a register entry.
fn project(name: &str) -> PathBuf {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&from, &dir);

    let mut s = Session::open(&dir).unwrap();
    s.lock_version("v1", Language::English, OnOutside::Ask)
        .unwrap();
    std::fs::write(dir.join("szenen.toml"), "").unwrap();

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

/// Runs `args` on a fresh project and returns what went to stderr.
fn stderr_of(name: &str, args: &[&str]) -> String {
    stderr_on(&project(name), args)
}

fn stderr_on(dir: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(args)
        .arg("--project")
        .arg(dir)
        .args(["--language", "en"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{stderr}");

    stderr
}

#[test]
fn rename_figure_tells_the_load_notes() {
    let stderr = stderr_of(
        "cli-notes-rename",
        &["rename-figure", "--from", "Elisabeth", "--to", "Elise"],
    );

    assert!(stderr.contains(NOTE), "{stderr}");
}

#[test]
fn lock_version_tells_the_load_notes() {
    let stderr = stderr_of("cli-notes-lock", &["lock-version", "--name", "v2"]);

    assert!(stderr.contains(NOTE), "{stderr}");
}

#[test]
fn remove_version_tells_the_load_notes() {
    let dir = project("cli-notes-remove");
    let id = Session::open(&dir).unwrap().versions()[0].id.clone();

    let stderr = stderr_on(&dir, &["remove-version", "--id", &id]);

    assert!(stderr.contains(NOTE), "{stderr}");
}

#[test]
fn versions_tells_the_load_notes() {
    let stderr = stderr_of("cli-notes-versions", &["versions"]);

    assert!(stderr.contains(NOTE), "{stderr}");
}

#[test]
fn compare_tells_the_load_notes() {
    let stderr = stderr_of("cli-notes-compare", &["compare"]);

    assert!(stderr.contains(NOTE), "{stderr}");
}
