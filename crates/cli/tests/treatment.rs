//! `klappe-cli treatment-pdf` (K-18).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use klappe_services::{Language, OnOutside, Session};

const BOOK: &str = "INT. SAAL – TAG #1#\n\n= Anna kommt an.\n\nText.\n\n\
INT. HOF – TAG #2#\n\nText.\n\n";

fn project(name: &str, book: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(book);
    s.save(OnOutside::Ask).unwrap();

    dir
}

fn cli(dir: &Path, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(["treatment-pdf", "--paper", "letter", "--language", "en"])
        .arg("--project")
        .arg(dir)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap()
}

#[test]
fn the_treatment_is_written_and_the_scenes_left_out_are_named() {
    let dir = project("cli-treatment", BOOK);
    let out = dir.join("treatment.pdf");

    let output = cli(&dir, &out);

    assert!(output.status.success());
    let pdf = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
    assert!(pdf.starts_with("%PDF"));
    assert!(pdf.contains("(Anna kommt an.) Tj"), "{pdf}");
    assert!(pdf.contains("/MediaBox [0 0 612 792]"));
    let note = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(note.contains("1 scene without a synopsis (2)"), "{note}");
}

#[test]
fn without_a_synopsis_it_refuses_and_writes_nothing() {
    let dir = project("cli-treatment-none", "INT. SAAL – TAG #1#\n\nText.\n\n");
    let out = dir.join("treatment.pdf");

    let output = cli(&dir, &out);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("No scene has a synopsis"));
    assert!(!out.exists());
}
