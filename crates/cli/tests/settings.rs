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
         shot-numbering\tscene\n\
         header-left\t\n\
         header-center\t\n\
         header-right\t{page}.\n\
         footer-left\t\n\
         footer-center\t\n\
         footer-right\t\n\
         first-page-lines\toff\n\
         autocorrect-quotes\ton\n\
         autocorrect-ellipsis\ton\n\
         autocorrect-dash\ton\n\
         autocorrect-capitals\ton\n\
         autocorrect-spaces\ton\n"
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

/// K-25: one rule goes off, the others and the rest of the settings stay.
#[test]
fn an_autocorrect_rule_is_switched() {
    let dir = project("cli-settings-autocorrect");

    let shown = stdout(&cli(&["--autocorrect-dash", "off"], &dir));

    assert!(shown.contains("autocorrect-dash\toff\n"), "{shown}");
    assert!(shown.contains("autocorrect-quotes\ton\n"), "{shown}");
    let rules = Session::open(&dir).unwrap().project().autocorrect;
    assert!(!rules.dash && rules.quotes && rules.spaces);
}

/// K-38: the six texts and the switch, in the words of `--language`; an empty text clears.
#[test]
fn head_and_foot_are_set_and_shown() {
    let dir = project("cli-settings-lines");

    let shown = stdout(&cli(
        &[
            "--header-left",
            "{title} draft",
            "--header-right",
            "",
            "--footer-center",
            "{page}/{pages}",
            "--first-page-lines",
            "on",
        ],
        &dir,
    ));

    assert!(shown.contains("header-left\t{title} draft\n"), "{shown}");
    assert!(shown.contains("header-right\t\n"), "{shown}");
    assert!(shown.contains("footer-center\t{page}/{pages}\n"), "{shown}");
    assert!(shown.contains("first-page-lines\ton\n"), "{shown}");
    let lines = Session::open(&dir).unwrap().page_lines(Language::German);
    assert_eq!(lines.bottom_center, "{seite}/{seiten}");
    assert!(lines.first_page && lines.top_right.is_empty());

    // What is not named stays.
    let again = stdout(&cli(&["--footer-right", "{scene}"], &dir));
    assert!(again.contains("header-left\t{title} draft\n"), "{again}");
    assert!(again.contains("footer-right\t{scene}\n"), "{again}");
}

/// `- {page} -` is a usual way to write a page number, not an option.
#[test]
fn a_text_may_start_with_a_hyphen() {
    let dir = project("cli-settings-hyphen");
    let options = [
        "--header-left",
        "--header-center",
        "--header-right",
        "--footer-left",
        "--footer-center",
        "--footer-right",
    ];

    for option in options {
        let shown = stdout(&cli(&[option, "- {page} -"], &dir));
        let name = option.trim_start_matches('-');
        assert!(
            shown.contains(&format!("{name}\t- {{page}} -\n")),
            "{shown}"
        );
    }
}

/// The other settings stay as the file has them, also where `settings` would settle them.
#[test]
fn head_and_foot_alone_leave_the_screenplay_settings() {
    let dir = project("cli-settings-lines-only");
    let file = dir.join("projekt.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    // International words in an English project: only a hand-edited file holds that.
    let edited = text.replace(
        "language = \"de\"",
        "language = \"en\"\nwords = \"international\"",
    );
    assert_ne!(edited, text);
    std::fs::write(&file, &edited).unwrap();

    stdout(&cli(&["--header-left", "Draft"], &dir));

    let after = std::fs::read_to_string(&file).unwrap();
    assert!(after.contains("words = \"international\""), "{after}");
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
