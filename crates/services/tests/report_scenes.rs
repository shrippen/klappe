//! The scene of a row in the reports of notes and revisions, which find it by the heading's
//! line in the book, not by the printed number. See `reports.rs` for the others.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, Project, Scene};
use klappe_services::{Language, Report, Session};

fn scene(id: &str, number: &str, heading: &str) -> Scene {
    Scene {
        id: id.into(),
        number: number.into(),
        heading: heading.into(),
        state: BookState::InBook,
        ..Scene::default()
    }
}

fn dir_of(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

/// The ids of the scenes of the project, in order.
fn scene_ids(s: &Session) -> Vec<String> {
    s.project().scenes.iter().map(|x| x.id.clone()).collect()
}

/// A session whose book is `text` (read in as a file, which aligns the register with it).
fn read_book(s: &mut Session, name: &str, text: &str) {
    let path = dir_of(name).with_extension("fountain");
    std::fs::write(&path, text).unwrap();
    s.import_script(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    s.paginate(Language::German);
}

/// A note in scene 2 names it.
#[test]
fn a_note_names_its_scene() {
    let mut s =
        Session::create(&dir_of("report-scene-notes"), "Notizen", Language::German).unwrap();
    read_book(
        &mut s,
        "report-scene-notes-book",
        "INT. SAAL - TAG #1#\n\nEins.\n\nEXT. HOF - NACHT #2#\n\nZwei. [[Licht prüfen]]\n",
    );

    let tables = s
        .report_tables(Report::Notes, "", Language::German)
        .unwrap();

    let table = &tables[0];
    assert_eq!(table.rows.len(), 1, "{:?}", table.rows);
    assert_eq!(table.rows[0][0], "2");
    assert_eq!(table.scenes, [scene_ids(&s)[1].clone()]);
}

/// A changed scene names itself; a struck one, which is not in the book any more, none.
#[test]
fn a_revised_scene_names_itself_and_a_struck_one_none() {
    let mut s = Session::create(
        &dir_of("report-scene-revisions"),
        "Fassung",
        Language::German,
    )
    .unwrap();
    read_book(
        &mut s,
        "report-scene-revisions-1",
        "INT. SAAL - TAG #1#\n\nEins.\n\nEXT. HOF - NACHT #2#\n\nZwei.\n\nINT. KELLER - TAG #3#\n\nDrei.\n",
    );
    let ids = scene_ids(&s);
    s.lock_version(
        "Drehfassung",
        Language::German,
        klappe_services::OnOutside::Ask,
    )
    .unwrap();
    read_book(
        &mut s,
        "report-scene-revisions-2",
        "INT. SAAL - TAG #1#\n\nEins, neu.\n\nINT. KELLER - TAG #3#\n\nDrei.\n",
    );

    let tables = s
        .report_tables(Report::Revisions, "", Language::German)
        .unwrap();

    let table = &tables[0];
    assert_eq!(table.scenes.len(), table.rows.len());
    // The struck scenes first (the old SAAL and HOF), then the SAAL of the book now. The
    // struck ones, which the book does not hold, have no scene to go to.
    assert_eq!(table.scenes, ["", "", &ids[0]], "{:?}", table.rows);
    assert_eq!(table.rows[2][0], "1");
}

/// Two scenes both numbered 5: a row names the scene it is in, not the first with its number.
fn open_twin(name: &str) -> Session {
    let dir = dir_of(name);
    let mut project = Project::new("Test");
    project.scenes = vec![
        scene("aaaa", "5", "INT. A - TAG"),
        scene("bbbb", "5", "INT. B - TAG"),
    ];
    let book = "INT. A - TAG #5#\n\nEins. [[Notiz]]\n\nINT. B - TAG #5#\n\nZwei.\n";
    klappe_store::save(&dir, &project, Some(book)).unwrap();

    Session::open(&dir).unwrap()
}

#[test]
fn a_note_names_its_scene_though_the_number_is_twice_in_the_book() {
    let mut s = open_twin("report-twin-notes");
    s.paginate(Language::German);

    let tables = s
        .report_tables(Report::Notes, "", Language::German)
        .unwrap();

    assert_eq!(tables[0].rows.len(), 1, "{:?}", tables[0].rows);
    assert_eq!(tables[0].scenes, ["aaaa"]);
}

#[test]
fn a_revised_scene_names_itself_though_the_number_is_twice_in_the_book() {
    let mut s = open_twin("report-twin-revisions");
    s.paginate(Language::German);
    s.lock_version(
        "Drehfassung",
        Language::German,
        klappe_services::OnOutside::Ask,
    )
    .unwrap();
    s.set_script_text("INT. A - TAG #5#\n\nEins, neu.\n\nINT. B - TAG #5#\n\nZwei.\n");
    s.paginate(Language::German);

    let tables = s
        .report_tables(Report::Revisions, "", Language::German)
        .unwrap();

    // The old A is struck, the new A is A: never B, which has the same number.
    assert!(
        !tables[0].scenes.contains(&"bbbb".to_owned()),
        "{:?} {:?}",
        tables[0].rows,
        tables[0].scenes
    );
}
