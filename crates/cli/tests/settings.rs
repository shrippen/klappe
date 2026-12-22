//! `klappe-cli settings`: the project's settings shown and set (DB-33, DN-05, DB-31, LH-76).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use klappe_services::{Language, LineSlack, Numbering, SceneNumbering, ScriptPaper, Session};

const BOOK: &str = "INT. SAAL - TAG\n\nAlpha geht.\n";

/// A saved project with one scene; a new project numbers automatically from 1.
fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::German).unwrap();
    s.set_script_text(BOOK);
    s.save(klappe_services::OnOutside::Ask).unwrap();

    dir
}

fn cli(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .arg("settings")
        .arg("--project")
        .arg(dir)
        .args(args)
        .args(["--language", "en"])
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn settings_are_shown() {
    let dir = project("cli-settings-shown");

    let shown = stdout(&cli(&[], &dir));

    assert_eq!(
        shown,
        "script-language\tde\n\
         words\tlocal\n\
         script-paper\ta4\n\
         contd-after-action\toff\n\
         line-slack\toff\n\
         scene-continued\ton\n\
         scene-numbering\tautomatic\n\
         first-scene\t1\n\
         shot-numbering\tscene\n"
    );
}

/// Only `projekt.toml` changes: the book keeps its numbers until the next save.
#[test]
fn settings_are_set_without_touching_the_book() {
    let dir = project("cli-settings-set");
    let book = std::fs::read_to_string(dir.join("drehbuch.fountain")).unwrap();

    let shown = stdout(&cli(
        &[
            "--scene-numbering",
            "locked",
            "--first-scene",
            "12",
            "--script-paper",
            "letter",
            "--contd-after-action",
            "on",
            "--line-slack",
            "on",
            "--words",
            "international",
            "--shot-numbering",
            "group",
        ],
        &dir,
    ));

    assert!(shown.contains("scene-numbering\tlocked\n"), "{shown}");
    assert!(shown.contains("first-scene\t12\n"), "{shown}");
    assert!(shown.contains("words\tinternational\n"), "{shown}");
    let s = Session::open(&dir).unwrap();
    let script = s.project().script;
    assert_eq!(script.scene_numbering, SceneNumbering::Locked);
    assert_eq!(script.first_scene, 12);
    assert_eq!(script.paper, ScriptPaper::Letter);
    assert!(script.contd_after_action);
    assert_eq!(script.line_slack, LineSlack::On);
    assert_eq!(s.project().numbering, Numbering::Group);
    let after = std::fs::read_to_string(dir.join("drehbuch.fountain")).unwrap();
    assert_eq!(after, book);

    // What is not named stays.
    let again = stdout(&cli(&["--first-scene", "3"], &dir));
    assert!(again.contains("scene-numbering\tlocked\n"), "{again}");
    assert!(again.contains("script-paper\tletter\n"), "{again}");
}

/// The window offers international words for a German project only.
#[test]
fn english_words_are_never_international() {
    let dir = project("cli-settings-words");

    let refused = cli(
        &["--script-language", "en", "--words", "international"],
        &dir,
    );

    assert!(!refused.status.success());
    let message = String::from_utf8_lossy(&refused.stderr);
    assert!(message.contains("German project only"), "{message}");
    let s = Session::open(&dir).unwrap();
    assert_eq!(s.project().script.language.map(|l| l.name()), Some("de"));
}

/// Words chosen before become local when the project turns English, as in the window.
#[test]
fn an_english_project_takes_local_words() {
    let dir = project("cli-settings-english");
    stdout(&cli(&["--words", "international"], &dir));

    let shown = stdout(&cli(&["--script-language", "en"], &dir));

    assert!(shown.contains("script-language\ten\n"), "{shown}");
    assert!(shown.contains("words\tlocal\n"), "{shown}");
}

#[test]
fn the_first_scene_is_a_number_from_one() {
    let dir = project("cli-settings-first");

    assert!(!cli(&["--first-scene", "0"], &dir).status.success());
    assert!(!cli(&["--first-scene", "zwölf"], &dir).status.success());
    assert_eq!(Session::open(&dir).unwrap().project().script.first_scene, 1);
}
