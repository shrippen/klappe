//! `klappe-cli script-pdf --watermark` (K-16).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use klappe_services::{Language, OnOutside, Session};

const BOOK: &str = "INT. SAAL – TAG\n\nALPHA\nHallo.\n\n";

/// A saved project and an empty folder beside it.
fn project(name: &str) -> (PathBuf, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("film.klappe");
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(BOOK);
    s.save(OnOutside::Ask).unwrap();
    let out = base.join("out");
    std::fs::create_dir_all(&out).unwrap();

    (dir, out)
}

fn cli(dir: &Path, out: &Path, more: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(["script-pdf", "--language", "en"])
        .arg("--project")
        .arg(dir)
        .arg("--out")
        .arg(out)
        .args(more)
        .output()
        .unwrap()
}

fn read(path: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned()
}

fn errors(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn one_name_marks_the_one_pdf() {
    let (dir, out) = project("cli-wm-one");
    let file = out.join("one.pdf");

    let output = cli(&dir, &file, &["--watermark", "Alma Ostwald"]);

    assert!(output.status.success(), "{}", errors(&output));
    assert!(read(&file).contains("(Alma Ostwald) Tj"));
}

#[test]
fn several_names_give_one_pdf_each_in_the_folder() {
    let (dir, out) = project("cli-wm-each");
    let names = ["--watermark", "Alma", "--watermark", "Bo"];

    let output = cli(&dir, &out, &names);

    assert!(output.status.success(), "{}", errors(&output));
    assert!(read(&out.join("Nachtwache - Alma.pdf")).contains("(Alma) Tj"));
    assert!(read(&out.join("Nachtwache - Bo.pdf")).contains("(Bo) Tj"));
    assert!(String::from_utf8_lossy(&output.stdout).contains("Nachtwache - Bo.pdf"));

    let again = cli(&dir, &out, &names);
    assert!(!again.status.success());
    assert!(errors(&again).contains("Nachtwache - Alma.pdf"));

    let forced = cli(&dir, &out, &[&names[..], &["--overwrite"]].concat());
    assert!(forced.status.success(), "{}", errors(&forced));
}

#[test]
fn several_names_need_a_folder_and_blank_ones_are_refused() {
    let (dir, out) = project("cli-wm-refused");
    let file = out.join("one.pdf");

    let many = cli(&dir, &file, &["--watermark", "Alma", "--watermark", "Bo"]);
    assert!(errors(&many).contains("--out must be an existing folder"));

    let blank = cli(&dir, &file, &["--watermark", " "]);
    assert!(errors(&blank).contains("No recipient"));
    assert!(!file.exists());
}

/// K-15 with K-16: every recipient's PDF has the colours and its own name.
#[test]
fn highlight_and_watermark_go_together() {
    let (dir, out) = project("cli-wm-highlight");
    let one = out.join("one.pdf");

    let single = cli(&dir, &one, &["--highlight", "alpha", "--watermark", "Bo"]);
    assert!(single.status.success(), "{}", errors(&single));
    assert!(read(&one).contains("re f Q") && read(&one).contains("(Bo) Tj"));

    let many = [
        "--highlight",
        "alpha",
        "--watermark",
        "Bo",
        "--watermark",
        "Cy",
    ];
    let output = cli(&dir, &out, &many);

    assert!(output.status.success(), "{}", errors(&output));
    for name in ["Bo", "Cy"] {
        let pdf = read(&out.join(format!("Nachtwache - {name}.pdf")));
        assert!(pdf.contains("re f Q"), "{pdf}");
        assert!(pdf.contains(&format!("({name}) Tj")), "{pdf}");
    }
}

#[test]
fn a_name_the_pdf_cannot_print_is_refused() {
    let (dir, out) = project("cli-wm-unprintable");
    let file = out.join("one.pdf");

    let output = cli(&dir, &file, &["--watermark", "Иван"]);

    assert!(!output.status.success());
    assert!(errors(&output).contains("Иван"), "{}", errors(&output));
    assert!(!file.exists());
}
