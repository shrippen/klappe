//! "Go to" a scene, a page or a minute (K-48): the input is read, the place found in the last
//! layout, and the bar's line worded.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::Path;

use klappe_model::{BookState, Project, Scene};
use klappe_services::{BreakdownEdit, Goto, Language, ProjectEdit, Session, Spot};

const LANGUAGE: Language = Language::English;

/// Rows of action that make a scene of a bit more than one page.
const ROWS: usize = 70;

fn scene_text(number: &str, rows: usize) -> String {
    let lines: Vec<String> = (0..rows)
        .map(|i| format!("Line {i} of {number}."))
        .collect();

    format!(
        "INT. ROOM {number} - DAY #{number}#\n\n{}\n\n",
        lines.join("\n")
    )
}

fn entry(id: &str, number: &str) -> Scene {
    Scene {
        id: id.into(),
        number: number.into(),
        heading: format!("INT. ROOM {number} - DAY"),
        state: BookState::InBook,
        ..Scene::default()
    }
}

/// Scenes 1, 2A and 3; the first has a long text, the others a short one.
fn session(name: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.scenes = vec![entry("s1", "1"), entry("s2", "2A"), entry("s3", "3")];
    let book = scene_text("1", ROWS) + &scene_text("2A", 4) + &scene_text("3", 8);
    klappe_store::save(&dir, &project, Some(&book)).unwrap();
    let mut s = Session::open(&dir).unwrap();
    s.paginate(LANGUAGE);

    s
}

fn prestop(s: &mut Session, scene: &str, time: &str) {
    s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::SetSheet {
        scene: scene.into(),
        story_day: String::new(),
        prestop: time.into(),
        planned: String::new(),
        continuity: String::new(),
        note: String::new(),
    }))
    .unwrap();
}

fn found(goto: Goto) -> Spot {
    match goto {
        Goto::Found(spot) => spot,
        other => panic!("not found: {other:?}"),
    }
}

fn refused(goto: Goto) -> String {
    match goto {
        Goto::Refused(why) => why,
        other => panic!("not refused: {other:?}"),
    }
}

fn say(key: &str, fill: &[(&str, &str)]) -> String {
    fill.iter().fold(LANGUAGE.text(key), |text, (name, value)| {
        text.replace(&format!("{{{name}}}"), value)
    })
}

#[test]
fn a_scene_number_goes_to_its_heading() {
    let s = session("goto-scene");
    let second = found(s.goto("2a", LANGUAGE));

    // The heading, a blank, ROWS rows and a blank come before the second scene.
    assert_eq!(second.line, ROWS + 3);
    assert_eq!(
        second.text,
        say(
            "goto.scene",
            &[("scene", "2A"), ("heading", "INT. ROOM 2A - DAY")]
        )
    );
    assert_eq!(found(s.goto(" 1 ", LANGUAGE)).line, 0);
    assert!(second.page > 1);
}

#[test]
fn a_missing_scene_says_so() {
    let s = session("goto-no-scene");

    assert_eq!(
        refused(s.goto("99", LANGUAGE)),
        say("goto.noScene", &[("scene", "99")])
    );
    assert_eq!(
        refused(s.goto("2", LANGUAGE)),
        say("goto.noScene", &[("scene", "2")])
    );
}

#[test]
fn nothing_typed_and_nonsense_are_told_apart() {
    let s = session("goto-input");

    assert_eq!(s.goto("  ", LANGUAGE), Goto::Idle);
    assert_eq!(refused(s.goto("hallo", LANGUAGE)), say("goto.unclear", &[]));
}

#[test]
fn a_page_goes_to_its_first_line_and_names_its_scene() {
    let s = session("goto-page");
    let pages = s.script_pages().unwrap();
    let two = pages.breaks.iter().find(|b| b.page == 2).unwrap().line;

    let first = found(s.goto("S. 1", LANGUAGE));
    assert_eq!(first.line, 0);
    assert_eq!(
        first.text,
        say("goto.pageScene", &[("page", "1"), ("scene", "1")])
    );

    let second = found(s.goto("seite 2", LANGUAGE));
    assert_eq!(second.line, two);
    assert_eq!(second.page, 2);
    assert_eq!(
        second.text,
        say("goto.pageScene", &[("page", "2"), ("scene", "1")])
    );
}

#[test]
fn a_page_outside_the_book_says_so() {
    let s = session("goto-page-out");
    let pages = s.script_pages().unwrap().pages.to_string();

    assert_eq!(
        refused(s.goto("p 99", LANGUAGE)),
        say("goto.noPage", &[("page", "99"), ("pages", &pages)])
    );
    assert_eq!(
        refused(s.goto("p 0", LANGUAGE)),
        say("goto.noPage", &[("page", "0"), ("pages", &pages)])
    );
}

#[test]
fn the_minute_is_in_the_scene_where_the_pre_stops_add_up_to_it() {
    let mut s = session("goto-prestop");
    prestop(&mut s, "s1", "1:30");
    prestop(&mut s, "s2", "1:00");
    prestop(&mut s, "s3", "2:00");

    // 1:30 | 2:30 | 4:30
    let scene_of = |input: &str| found(s.goto(input, LANGUAGE)).text;
    let minute = |at: &str, scene: &str| say("goto.minute", &[("minute", at), ("scene", scene)]);

    assert_eq!(scene_of("0 min"), minute("0", "1"));
    assert_eq!(scene_of("1 min"), minute("1", "1"));
    assert_eq!(scene_of("1:30"), minute("1:30", "1"));
    assert_eq!(scene_of("1:31"), minute("1:31", "2A"));
    assert_eq!(scene_of("2:30"), minute("2:30", "2A"));
    assert_eq!(scene_of("3 min"), minute("3", "3"));
    assert_eq!(scene_of("4:30"), minute("4:30", "3"));
    assert_eq!(found(s.goto("2 min", LANGUAGE)).line, ROWS + 3);
}

#[test]
fn a_scene_without_a_pre_stop_runs_as_long_as_its_pages() {
    let mut s = session("goto-layout");
    prestop(&mut s, "s2", "0:30");
    let spans = &s.script_pages().unwrap().scenes;
    let first = (spans[0].eighths as f64 * 7.5) as u32;
    let past = format!("{}:{:02}", (first + 1) / 60, (first + 1) % 60);

    // The first scene runs by its layout, the second after it.
    assert_eq!(
        found(s.goto(&past, LANGUAGE)).text,
        say("goto.minute", &[("minute", &past), ("scene", "2A")])
    );
    assert_eq!(
        found(s.goto("0:01", LANGUAGE)).text,
        say("goto.minute", &[("minute", "0:01"), ("scene", "1")])
    );
}

#[test]
fn a_minute_behind_the_end_says_so() {
    let mut s = session("goto-past-end");
    prestop(&mut s, "s1", "1:00");
    prestop(&mut s, "s2", "1:00");
    prestop(&mut s, "s3", "1:30");

    assert_eq!(
        refused(s.goto("3:31", LANGUAGE)),
        say("goto.pastEnd", &[("minute", "3:31"), ("end", "3:30")])
    );
    assert_eq!(
        found(s.goto("3:30", LANGUAGE)).page,
        found(s.goto("3", LANGUAGE)).page
    );
}

#[test]
fn an_empty_book_has_nowhere_to_go() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("goto-empty");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Leer", LANGUAGE).unwrap();
    s.paginate(LANGUAGE);

    for input in ["1", "S. 1", "5 min"] {
        assert_eq!(
            refused(s.goto(input, LANGUAGE)),
            say("goto.empty", &[]),
            "{input}"
        );
    }
}

#[test]
fn a_book_that_was_never_numbered_counts_its_scenes() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("goto-unnumbered");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Frei", LANGUAGE).unwrap();
    s.set_script_text("INT. SAAL - TAG\n\nEins.\n\nEXT. HOF - NACHT\n\nZwei.\n");
    s.paginate(LANGUAGE);

    assert_eq!(found(s.goto("2", LANGUAGE)).line, 4);
}

/// A locked book (DB-34) that grew: the pages are 1, 2, 2A, 2B, 3, 4.
fn locked_book(name: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", LANGUAGE).unwrap();
    let rows = |n: usize, rows: usize| {
        let lines: Vec<String> = (0..rows).map(|i| format!("Scene {n} line {i}.")).collect();

        format!("INT. ROOM {n} - DAY #{n}#\n\n{}\n\n", lines.join("\n"))
    };
    let book: String = (1..=5).map(|n| rows(n, 40)).collect();
    s.set_script_text(&book);
    s.lock_version("Drehfassung", LANGUAGE, klappe_services::OnOutside::Ask)
        .unwrap();
    let at = book.find("INT. ROOM 3").unwrap();
    s.set_script_text(&format!("{}{}{}", &book[..at], rows(9, 70), &book[at..]));
    s.paginate(LANGUAGE);

    s
}

#[test]
fn a_page_is_found_by_its_printed_number() {
    let s = locked_book("goto-locked");
    let pages = s.script_pages().unwrap();
    let labels: Vec<String> = pages.breaks.iter().map(|b| b.label.clone()).collect();
    assert_eq!(labels[..2], ["2", "2A"], "{labels:?}");
    let place = |label: &str| pages.breaks.iter().find(|b| b.label == label).unwrap();

    // Page 3 is not the third page in the row.
    let three = found(s.goto("S. 3", LANGUAGE));
    assert_eq!(three.line, place("3").line);
    assert_eq!(three.page, place("3").page);
    assert!(three.page > 3);
    assert!(
        three.text.starts_with(&say("goto.page", &[("page", "3")])),
        "{}",
        three.text
    );

    let two_a = found(s.goto("s2a", LANGUAGE));
    assert_eq!(two_a.line, place("2A").line);
    assert_eq!(two_a.page, place("2A").page);
    assert!(two_a.text.contains("2A"), "{}", two_a.text);
    assert_eq!(found(s.goto("Seite 2a", LANGUAGE)).line, place("2A").line);
}

#[test]
fn page_one_starts_below_the_title_page() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("goto-title");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Titel", LANGUAGE).unwrap();
    s.set_script_text("Title: Nachtwache\nAuthor: X\n\nINT. SAAL - TAG #1#\n\nText.\n");
    s.paginate(LANGUAGE);

    let one = found(s.goto("S. 1", LANGUAGE));

    assert_eq!(one.line, 3);
    assert_eq!(
        one.text,
        say("goto.pageScene", &[("page", "1"), ("scene", "1")])
    );
}

#[test]
fn a_scene_without_a_number_shows_its_heading_only() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("goto-nonumber");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Frei", LANGUAGE).unwrap();
    s.set_script_text("INT. SAAL - TAG\n\nEins.\n\nEXT. HOF - NACHT #2#\n\nZwei.\n");
    s.paginate(LANGUAGE);

    // The first scene has no number in a book that has one: the heading stands for it.
    let minute = found(s.goto("0:01", LANGUAGE));

    assert_eq!(
        minute.text,
        say(
            "goto.minuteHead",
            &[("minute", "0:01"), ("scene", "INT. SAAL - TAG")]
        )
    );
}
