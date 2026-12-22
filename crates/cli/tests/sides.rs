//! `klappe-cli sides` (DB-62) and `script-pdf --scenes` and `--pages` (K-12).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use klappe_services::{Language, OnOutside, Session};

const BOOK: &str = "INT. SAAL – TAG\n\nALPHA\nHallo.\n\nINT. KÜCHE – TAG\n\nBETA\nJa.\n\n";

fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(BOOK);
    s.save(OnOutside::Ask).unwrap();

    dir
}

fn sides(dir: &Path, figure: &str, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(["sides", "--language", "en", "--figure", figure])
        .arg("--project")
        .arg(dir)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap()
}

#[test]
fn the_sides_hold_the_scenes_of_the_figure() {
    let dir = project("cli-sides");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-sides.pdf");

    let output = sides(&dir, "beta", &out);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let pdf = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
    assert!(pdf.contains("(Ja.) Tj") && pdf.contains("(2) Tj"), "{pdf}");
    assert!(!pdf.contains("(Hallo.) Tj"), "{pdf}");
}

#[test]
fn an_unknown_figure_is_refused_in_words() {
    let dir = project("cli-sides-unknown");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-sides-unknown.pdf");
    let _ = std::fs::remove_file(&out);

    let output = sides(&dir, "gamma", &out);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Character not found: gamma"));
    assert!(!out.exists());
}

fn script_pdf(dir: &Path, flag: &str, list: &str, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(["script-pdf", "--language", "en", flag, list])
        .arg("--project")
        .arg(dir)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap()
}

#[test]
fn scenes_print_only_the_scenes_named() {
    let dir = project("cli-scenes");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-scenes.pdf");

    let output = script_pdf(&dir, "--scenes", "2", &out);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let pdf = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
    assert!(pdf.contains("(Ja.) Tj"), "{pdf}");
    assert!(pdf.contains("/Count 1"), "{pdf}");
}

#[test]
fn pages_print_only_the_pages_named() {
    let dir = project("cli-pages");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-pages.pdf");
    let _ = std::fs::remove_file(&out);

    let bad = script_pdf(&dir, "--pages", "9", &out);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("The book has no such number: 9"));
    assert!(!out.exists());

    let output = script_pdf(&dir, "--pages", "1", &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let pdf = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
    assert!(pdf.contains("/Count 1"), "{pdf}");
}

/// K-15: `--highlight` lays fields under the speeches; a name that speaks nowhere is refused.
#[test]
fn highlight_colours_speeches_and_refuses_strangers() {
    let dir = project("cli-highlight");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-highlight.pdf");
    let _ = std::fs::remove_file(&out);

    let bad = script_pdf(&dir, "--highlight", "gamma", &out);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("Character not found: gamma"));
    assert!(!out.exists());

    let output = script_pdf(&dir, "--highlight", "alpha", &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let pdf = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
    assert!(pdf.contains("re f Q"), "{pdf}");
}

/// K-17: `--notes` prints the notes beside the text.
#[test]
fn notes_are_printed_on_request() {
    let dir = project("cli-notes");
    let mut s = Session::open(&dir).unwrap();
    s.set_script_text("INT. SAAL – TAG\n\nAnna geht. [[merk]]\n");
    s.save(OnOutside::Ask).unwrap();
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-notes.pdf");

    let output = script_pdf(&dir, "--scenes", "1", &out);
    assert!(output.status.success());
    let clean = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
    assert!(!clean.contains("merk"), "{clean}");

    let output = Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(["script-pdf", "--notes", "--project"])
        .arg(&dir)
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    assert!(output.status.success());
    let noted = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
    assert!(noted.contains("(merk) Tj"), "{noted}");
}
