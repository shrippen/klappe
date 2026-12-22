//! A card, a new plan and an edit of the heading go to the heading of the book the scene is,
//! also without a number or with one that two headings carry.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use klappe_model::{Kind, Project, Scene, SceneNumbering};
use klappe_services::{Language, ProjectEdit, Session};

/// Two scenes with one speaker each; `number` stands behind both headings.
fn book(number: &str) -> String {
    format!("INT. HALLE - TAG{number}\n\nANNA\nHallo.\n\nEXT. HOF - NACHT{number}\n\nBERT\nHi.\n")
}

fn imported(name: &str, text: &str) -> Session {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let mut s = Session::create(&base.join("projekt"), "Film", Language::German).unwrap();
    let file = base.join("buch.fountain");
    fs::write(&file, text).unwrap();
    s.import_script(&file).unwrap();

    s
}

fn rename_heading(s: &mut Session, scene: usize, heading: &str) {
    let entry = s.project().scenes[scene].clone();

    s.edit_project(ProjectEdit::EditScene {
        id: entry.id,
        number: entry.number,
        heading: heading.into(),
        location: entry.location,
        sun: entry.sun,
    })
    .unwrap();
}

/// The names of the cast of the scene's card with their cues.
fn cast(s: &Session, scene: usize) -> Vec<(String, usize)> {
    let card = s.scene_card(&s.project().scenes[scene].id).unwrap();

    card.cast.into_iter().map(|c| (c.name, c.cues)).collect()
}

#[test]
fn a_new_heading_reaches_a_book_without_numbers() {
    let mut s = imported("finding-heading", &book(""));
    assert_eq!(s.project().scenes[1].number, "");

    rename_heading(&mut s, 1, "EXT. GARTEN - NACHT");

    assert_eq!(s.script_text(), book("").replace("EXT. HOF", "EXT. GARTEN"));
}

#[test]
fn two_headings_with_one_number_are_told_apart() {
    let mut s = imported("finding-twins", &book(" #5#"));
    assert_eq!(s.project().scenes[1].number, "5");

    assert_eq!(cast(&s, 0), [("Anna".to_owned(), 1)]);
    assert_eq!(cast(&s, 1), [("Bert".to_owned(), 1)]);

    rename_heading(&mut s, 1, "EXT. GARTEN - NACHT");

    assert_eq!(
        s.script_text(),
        book(" #5#").replace("EXT. HOF", "EXT. GARTEN")
    );
}

/// The entry 9 `INT. HOF - TAG`, never compared with the book `text`: an open question.
fn unsure(name: &str, text: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    let mut project = Project::new("Film");
    project.script.scene_numbering = SceneNumbering::Locked;
    project.scenes = vec![Scene {
        id: "aaaa".into(),
        kind: Kind::Scene,
        number: "9".into(),
        heading: "INT. HOF - TAG".into(),
        ..Scene::default()
    }];
    klappe_store::save(&dir, &project, Some(text)).unwrap();
    let s = Session::open(&dir).unwrap();
    assert_eq!(s.pending_scenes().len(), 1);

    s
}

/// Two headings that read alike over different scenes, and an entry that may be either.
#[test]
fn a_heading_the_book_cannot_tell_apart_stays() {
    let text = "INT. HOF - TAG #9#\n\nANNA\nHallo.\n\nINT. HOF - TAG #9#\n\nBERT\nHi.\n";
    let mut s = unsure("finding-unsure", text);

    rename_heading(&mut s, 0, "INT. GARTEN - TAG");

    assert_eq!(s.script_text(), text);
}

/// The only scene with that heading has another number, or none: nobody said it is entry 9.
#[test]
fn an_edit_does_not_answer_the_question() {
    for (name, number) in [("finding-other", " #12#"), ("finding-none", "")] {
        let text = format!("INT. HOF - TAG{number}\n\nANNA\nHallo.\n");
        let mut s = unsure(name, &text);

        rename_heading(&mut s, 0, "INT. GARTEN - TAG");
        assert_eq!(s.script_text(), text);

        let mut s = unsure(name, &text);
        s.edit_project(ProjectEdit::EditScene {
            id: "aaaa".into(),
            number: "10".into(),
            heading: "INT. HOF - TAG".into(),
            location: None,
            sun: None,
        })
        .unwrap();
        assert_eq!(s.script_text(), text);
    }
}
