//! The figures over the running time (K-76): the scenes of each figure with and without a
//! reply, the longest pause, the two orders and the files.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Character, FigureColor, Project, Scene};
use klappe_services::{
    BreakdownEdit, CourseOrder, CourseRow, Language, ProjectEdit, Report, ReportFormat, Session,
};

/// BOB speaks first and only in scene 1. ANNA speaks in 2 and 4; in 3 she is not. CARL is in
/// no scene.
const BOOK: &str = "INT. A – TAG #1#\n\nBOB\nHallo.\n\n\
INT. B – TAG #2#\n\nANNA\nJa.\n\n\
INT. C – TAG #3#\n\nStille.\n\n\
INT. D – TAG #4#\n\nANNA\nNein.\n\n";

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

fn open(name: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.characters = ["anna", "bob", "carl"]
        .map(|id| Character {
            id: id.into(),
            name: id.to_uppercase(),
            short: id[..1].to_uppercase(),
            color: FigureColor::ALL[0],
            ..Default::default()
        })
        .into();
    project.scenes = ["a", "b", "c", "d"]
        .iter()
        .enumerate()
        .map(|(i, id)| Scene {
            id: (*id).into(),
            number: (i + 1).to_string(),
            heading: format!("INT. {} – TAG", id.to_uppercase()),
            state: BookState::InBook,
            ..Scene::default()
        })
        .collect();
    klappe_store::save(&dir, &project, Some(BOOK)).unwrap();

    Session::open(&dir).unwrap()
}

fn marks(row: &CourseRow) -> Vec<(usize, bool)> {
    row.marks.iter().map(|m| (m.scene, m.speaks)).collect()
}

fn names(rows: &[CourseRow]) -> Vec<&str> {
    rows.iter().map(|r| r.name.as_str()).collect()
}

#[test]
fn a_figure_has_its_scenes_with_and_without_speech_and_its_longest_pause() {
    let mut s = open("course-marks");
    // BOB is there without a reply in the last scene.
    s.edit_project(ProjectEdit::Breakdown(BreakdownEdit::AddSceneCharacter {
        scene: "d".into(),
        character: "bob".into(),
    }))
    .unwrap();

    let course = s
        .figure_course(CourseOrder::FirstAppearance, Language::German)
        .unwrap();

    let numbers: Vec<&str> = course.scenes.iter().map(|s| s.number.as_str()).collect();
    assert_eq!(numbers, ["1", "2", "3", "4"]);
    assert!(course.scenes.iter().all(|s| s.eighths > 0));
    assert_eq!(names(&course.rows), ["BOB", "ANNA"]);
    assert_eq!(marks(&course.rows[0]), [(0, true), (3, false)]);
    assert_eq!(marks(&course.rows[1]), [(1, true), (3, true)]);
    // The pause is the length of the scenes in between.
    let eighths = |of: &[usize]| of.iter().map(|i| course.scenes[*i].eighths).sum::<usize>();
    assert_eq!(course.rows[1].pause, course.scenes[2].length);
    assert!(eighths(&[1, 2]) > eighths(&[2]));
}

#[test]
fn the_rows_are_ordered_by_scene_count_when_asked() {
    let mut s = open("course-order");

    let course = s
        .figure_course(CourseOrder::SceneCount, Language::German)
        .unwrap();

    assert_eq!(names(&course.rows), ["ANNA", "BOB"]);
    // One scene only: no pause.
    assert_eq!(course.rows[1].pause, "–");
}

#[test]
fn it_is_drawn_as_pdf_and_tabled_in_the_other_files() {
    let mut s = open("course-files");
    let dir = dir_of("course-files-out");
    std::fs::create_dir_all(&dir).unwrap();

    let pdf = dir.join("verlauf.pdf");
    s.export_course(
        CourseOrder::SceneCount,
        ReportFormat::Pdf,
        &pdf,
        Language::German,
    )
    .unwrap();
    let csv = dir.join("verlauf.csv");
    s.export_report(Report::Course, ReportFormat::Csv, &csv, Language::German)
        .unwrap();

    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
    let text = std::fs::read_to_string(&csv).unwrap();
    assert!(text.starts_with(
        "Figur,Erster Auftritt,Szenen,Szenen mit Dialog,Längste Pause (Seiten)\r\nBOB,1,1,1,–\r\nANNA,2,2,2,"
    ));
}
