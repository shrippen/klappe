//! The questions about the headings of the book (`Ctrl+K`, DB-51): a place name no
//! scripted location is called by.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::support::*;
use super::*;

const BOOK: &str = "INT. SÄNGERSAAL – TAG #12#\n\nElisabeth tritt an den Tisch.\n\n";

/// The example project with one scripted location the headings of `book` do not name, so they
/// ask: with none unused, a save would take their names without a question.
fn bare(book: &str) -> Scratch {
    let scratch = Scratch::new(book);
    fs::write(
        scratch.dir.join("orte.toml"),
        "[[ort]]\nid = \"kkkkkkkk\"\nname = \"KELLER\"\n",
    )
    .unwrap_or_else(|e| unreachable!("{e}"));

    scratch
}

/// Saves once: the register settles what follows the book (prints), not the places' business.
fn settle(scratch: &Scratch) {
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    ctrl(&mut app, 's');
}

fn orte(scratch: &Scratch) -> String {
    fs::read_to_string(scratch.dir.join("orte.toml")).unwrap_or_default()
}

/// Every file of the folder with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(folder) = open.pop() {
        for entry in fs::read_dir(&folder).unwrap_or_else(|e| unreachable!("{e}")) {
            let path = entry.unwrap_or_else(|e| unreachable!("{e}")).path();
            if path.is_dir() {
                open.push(path);
                continue;
            }
            let bytes = fs::read(&path).unwrap_or_default();
            found.insert(path.strip_prefix(dir).unwrap_or(&path).to_path_buf(), bytes);
        }
    }

    found
}

fn changed(a: &BTreeMap<PathBuf, Vec<u8>>, b: &BTreeMap<PathBuf, Vec<u8>>) -> Vec<String> {
    let mut keys: Vec<_> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();

    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| k.display().to_string())
        .collect()
}

#[test]
fn ctrl_k_asks_about_a_location_no_place_has() {
    let scratch = bare(BOOK);
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    assert!(app.book_note.contains("locations"), "{}", app.book_note);

    ctrl(&mut app, 'k');

    assert_eq!(app.mode, Mode::Book);
    let frame = screen(&mut app, 100, 24);
    assert!(
        frame.contains("SÄNGERSAAL, in 1 scene heading(s)"),
        "{frame}"
    );
    assert!(
        frame.contains("New scripted location SÄNGERSAAL"),
        "{frame}"
    );
    assert!(
        frame.contains("Scripted location of the scene headings"),
        "{frame}"
    );
}

#[test]
fn opening_and_looking_without_an_answer_changes_no_file() {
    let scratch = bare(BOOK);
    settle(&scratch);
    let before = snapshot(&scratch.dir);

    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Esc);
    ctrl(&mut app, 's');

    assert_eq!(
        changed(&before, &snapshot(&scratch.dir)),
        Vec::<String>::new()
    );
}

#[test]
fn an_answer_writes_only_the_places() {
    let scratch = bare(BOOK);
    settle(&scratch);
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    let before = snapshot(&scratch.dir);
    ctrl(&mut app, 'k');

    press(&mut app, KeyCode::Enter);

    assert_eq!(app.mode, Mode::Normal, "no question left");
    assert_eq!(app.book_note, "");
    assert!(orte(&scratch).contains("name = \"SÄNGERSAAL\""));
    assert_eq!(
        changed(&before, &snapshot(&scratch.dir)),
        ["orte.toml".to_owned()]
    );
    let again = scratch.app();
    assert!(!again.asks_place());
}

#[test]
fn an_answer_keeps_what_another_program_wrote_meanwhile() {
    let scratch = bare("INT. SÄNGERSAAL – TAG #12#\n\nA.\n\nINT. HOF – NACHT #13#\n\nB.\n\n");
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    fs::write(
        scratch.dir.join("orte.toml"),
        "[[ort]]\nid = \"xxxxxxxx\"\nname = \"GARTEN\"\n",
    )
    .unwrap_or_else(|e| unreachable!("{e}"));

    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Enter);

    let file = orte(&scratch);
    assert!(
        file.contains("GARTEN") && file.contains("SÄNGERSAAL"),
        "{file}"
    );
    assert!(app.asks_place(), "HOF is still open");
}

#[test]
fn a_known_location_asks_nothing_and_its_file_stays() {
    let scratch = Scratch::new(BOOK);
    settle(&scratch);
    let before = snapshot(&scratch.dir);
    assert!(before.contains_key(Path::new("orte.toml")));

    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    ctrl(&mut app, 'k');
    ctrl(&mut app, 's');

    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(
        changed(&before, &snapshot(&scratch.dir)),
        Vec::<String>::new()
    );
}

#[test]
fn ctrl_z_takes_back_a_place_answer_and_ctrl_y_does_it_again() {
    let scratch = bare(BOOK);
    settle(&scratch);
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Enter);
    assert!(orte(&scratch).contains("SÄNGERSAAL"));

    ctrl(&mut app, 'z');

    assert!(!orte(&scratch).contains("SÄNGERSAAL"), "{}", orte(&scratch));
    assert!(app.asks_place(), "the question is back");

    ctrl(&mut app, 'y');

    assert!(orte(&scratch).contains("name = \"SÄNGERSAAL\""));
    assert!(!app.asks_place());
}

#[test]
fn ctrl_z_undoes_typing_after_a_place_answer_before_the_answer() {
    let scratch = bare(BOOK);
    settle(&scratch);
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Enter);
    ctrl_end(&mut app);
    let text = app.text();
    typed(&mut app, "Ah");

    ctrl(&mut app, 'z');

    assert_eq!(app.text(), text, "only the typing is undone");
    assert!(orte(&scratch).contains("SÄNGERSAAL"));

    ctrl(&mut app, 'z');

    assert!(!orte(&scratch).contains("SÄNGERSAAL"));
    assert!(app.asks_place());
}

/// Review of PR 313: an answer to a question another program had answered made no session step
/// but was counted as one; Ctrl+Z then took back the earlier answer instead of the typing.
#[test]
fn a_gone_question_is_no_step_of_ctrl_z() {
    let scratch = bare("INT. SÄNGERSAAL – TAG #12#\n\nA.\n\nINT. HOF – NACHT #13#\n\nB.\n\n");
    settle(&scratch);
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Esc);
    ctrl_end(&mut app);
    typed(&mut app, "Ah");
    ctrl(&mut app, 's');

    // The scene question the save raised; its answer reads `orte.toml` again, so the other
    // program answers after it, and the place question has gone only on disk.
    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Enter);
    let mut other = klappe_services::Session::open(&scratch.dir).unwrap();
    other
        .resolve_place("HOF", klappe_services::PlaceChoice::Create)
        .unwrap();
    assert!(app.asks_place(), "HOF is still asked");
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Esc);
    ctrl(&mut app, 'z');
    ctrl(&mut app, 'z');

    assert!(orte(&scratch).contains("SÄNGERSAAL"), "{}", orte(&scratch));
}
