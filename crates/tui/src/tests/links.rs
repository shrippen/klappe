//! What the project links to the scenes of the book: counts in the header, chips at lines.

use std::fs;

use super::support::*;
use super::*;

const KELLER: &str = "INT. KELLER – NACHT";
const HOF: &str = "INT. HOF – NACHT";

/// The example project with its plan, the scene numbered `12A` in the book too.
fn numbered_a() -> Scratch {
    let book = "INT. SÄNGERSAAL – TAG #12A#\n\nElisabeth tritt an den Tisch.\n\nELISABETH\nIhr kommt spät.\n";
    let scratch = Scratch::new(book);
    let path = scratch.dir.join("szenen.toml");
    let register = fs::read_to_string(&path).unwrap_or_default();
    fs::write(&path, register.replace("\"12\"", "\"12A\"")).unwrap_or_else(|e| unreachable!("{e}"));

    scratch
}

/// The number typed as `12a` while the project says `12A`: the same scene.
#[test]
fn a_number_in_other_case_shows_its_counts_and_chips() {
    let scratch = numbered_a();
    let mut app = scratch.app();
    let _ = screen(&mut app, 120, 20);

    press(&mut app, KeyCode::End);
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Backspace);
    typed(&mut app, "a");
    assert!(
        app.text().starts_with("INT. SÄNGERSAAL – TAG #12a#"),
        "{}",
        app.text()
    );

    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("Shots: 5"), "{top}");

    off_heading(&mut app);
    let frame = screen(&mut app, 120, 20);
    assert!(frame.contains("E · M1"), "{frame}");
    assert!(frame.contains("12.2"), "{frame}");
}

/// The plan belongs to entry 1 (Keller); the book numbers Hof 1 and Keller 2, so the
/// register cannot place the entries until the dialog is answered.
fn swapped_with_plan() -> (Scratch, App) {
    let book = format!("{HOF} #1#\n\nEin Hund bellt.\n\n{KELLER} #2#\n\nWasser tropft.\n\n");
    let scratch = Scratch::new(&book);
    let entry = |id: &str, number: &str, heading: &str| {
        format!("[[szene]]\nid = \"{id}\"\nart = \"scene\"\nnumber = \"{number}\"\nheading = \"{heading}\"\n\n")
    };
    let register = entry("aaaa", "1", KELLER) + &entry("bbbb", "2", HOF);
    fs::write(scratch.dir.join("szenen.toml"), register).unwrap_or_else(|e| unreachable!("{e}"));
    let plans = scratch.dir.join("szenen");
    let plan = plans.join("m4djbtj6.json");
    let json = fs::read_to_string(&plan)
        .unwrap_or_default()
        .replace("m4djbtj6", "aaaa");
    fs::write(plans.join("aaaa.json"), json).unwrap_or_else(|e| unreachable!("{e}"));
    let _ = fs::remove_file(plan);
    let places = "[[ort]]\nid = \"hofhofho\"\nname = \"HOF\"\n\n[[ort]]\nid = \"kellerke\"\nname = \"KELLER\"\n";
    fs::write(scratch.dir.join("orte.toml"), places).unwrap_or_else(|e| unreachable!("{e}"));
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);

    (scratch, app)
}

/// Entry 1 is the Keller scene, the second of the book: the answer moves its links there.
#[test]
fn an_answer_in_the_book_dialog_shows_the_new_links() {
    let (_scratch, mut app) = swapped_with_plan();
    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.mode, Mode::Normal);

    for _ in 0..4 {
        press(&mut app, KeyCode::Down);
    }
    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("INT. KELLER"), "{top}");
    assert!(top.contains("Shots: 5"), "{top}");
}

/// A line typed above the heading, not saved yet: the scene is the same.
#[test]
fn a_line_above_a_heading_keeps_its_links_on_the_scene() {
    let mut app = app();
    let _ = screen(&mut app, 120, 20);

    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Down);
    assert!(
        app.text().starts_with("\nINT. SÄNGERSAAL"),
        "{}",
        app.text()
    );

    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("Shots: 5"), "{top}");

    off_heading(&mut app);
    let frame = screen(&mut app, 120, 20);
    assert!(frame.contains("E · M1"), "{frame}");
}

const THREE: &str =
    "INT. A #11#\n\nEins.\n\nINT. SÄNGERSAAL – TAG #12#\n\nZwei.\n\nINT. C #13#\n\nDrei.\n";

/// A numbered book of three scenes, the plan on the second (`12`), and a heading typed
/// between the first and the second, not saved: the new scene shows none of its
/// neighbour's links, the scene below keeps its own.
#[test]
fn a_heading_typed_between_scenes_keeps_the_links_below() {
    let scratch = Scratch::new(THREE);
    let mut app = scratch.app();
    let _ = screen(&mut app, 120, 20);

    for _ in 0..4 {
        press(&mut app, KeyCode::Down);
    }
    typed(&mut app, "INT. NEU\n\n");
    assert!(
        app.text().contains("INT. NEU\n\nINT. SÄNGERSAAL"),
        "{}",
        app.text()
    );

    // The cursor is in the new scene: it shows none of its neighbour's links.
    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("INT. NEU"), "{top}");
    assert!(!top.contains("Shots"), "{top}");

    // The scene below, now at the third place, shows its own.
    for _ in 0..3 {
        press(&mut app, KeyCode::Down);
    }
    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("12  INT. SÄNGERSAAL"), "{top}");
    assert!(top.contains("Shots: 5"), "{top}");
}

/// A book without numbers knows its headings by their text: a heading typed above, not
/// saved, has no links, and the scene below keeps its own.
#[test]
fn a_book_without_numbers_keeps_the_links_below() {
    let scratch = Scratch::new("INT. SÄNGERSAAL – TAG\n\nZwei.\n\nINT. C\n\nDrei.\n");
    let mut app = scratch.app();
    let _ = screen(&mut app, 120, 20);
    // Without a number the register asks which scene its entry is.
    ctrl(&mut app, 'k');
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Esc);
    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("Shots: 5"), "{top}");

    typed(&mut app, "INT. NEU\n\n");
    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("INT. NEU"), "{top}");
    assert!(!top.contains("Shots"), "{top}");

    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("INT. SÄNGERSAAL"), "{top}");
    assert!(top.contains("Shots: 5"), "{top}");
}

/// The first heading deleted, not saved: scene 12 moves up to the first place with its links.
#[test]
fn a_heading_deleted_above_keeps_the_links_below() {
    let scratch = Scratch::new(THREE);
    let mut app = scratch.app();
    let _ = screen(&mut app, 120, 20);

    press(&mut app, KeyCode::End);
    for _ in 0..12 {
        press(&mut app, KeyCode::Backspace);
    }
    assert!(app.text().starts_with("\n\nEins."), "{}", app.text());

    for _ in 0..4 {
        press(&mut app, KeyCode::Down);
    }
    let frame = screen(&mut app, 120, 20);
    let top = frame.lines().next().unwrap_or_default();
    assert!(top.contains("INT. SÄNGERSAAL"), "{top}");
    assert!(top.contains("Shots: 5"), "{top}");
}

/// The example scene with its first action, which carries the mark `E · M1`, as given.
fn scene_with_action(action: &str) -> Scratch {
    Scratch::new(&format!(
        "INT. SÄNGERSAAL – TAG #12#\n\n{action}\n\nELISABETH\nIhr kommt spät.\n"
    ))
}

/// At 90 columns the text has 88, a row of action 87: the first row of this action is
/// full, so its mark stands on the second row beside `kurz` (D-10, owner 03.12.2026).
#[test]
fn marks_stand_on_the_first_row_with_room() {
    let scratch = scene_with_action(&format!("{}kurz", "x".repeat(87)));
    let mut app = scratch.app();
    let buffer = render(&mut app, 90, 12);

    let (_, mark) = find(&buffer, 90, 12, "E · M1");
    let (_, short) = find(&buffer, 90, 12, "kurz");
    assert_eq!(mark, short, "{}", text_of(&buffer, 90, 12));
    let (_, full) = find(&buffer, 90, 12, &"x".repeat(87));
    assert_eq!(full + 1, short, "the text keeps its full width");
}

/// No row of the action has room: its mark is left out, the cue keeps its own.
#[test]
fn marks_are_left_out_without_room() {
    let scratch = scene_with_action(&"x".repeat(2 * 87));
    let mut app = scratch.app();
    let frame = screen(&mut app, 90, 12);

    assert!(!frame.contains("E · M1"), "{frame}");
    assert!(frame.contains("12.2"), "{frame}");
}
