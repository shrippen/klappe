//! Strands and stamps (K-43): the project's list, what a scene carries, the views and the report,
//! through saving, undo, deleting and the book splitting and moving scenes.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, FigureColor, Project, Scene, SceneNumbering};
use klappe_services::{
    Choice, Language, OnOutside, ProjectEdit, Report, ScheduleEdit, ServiceError, Session,
    StrandEdit, MAX_STAMP_CHARS,
};

const HALL: &str =
    "INT. SAAL – TAG #1#\n\nAnna betritt den Saal und sieht sich um.\n\nANNA\nGuten Tag.\n\n";
const YARD: &str = "EXT. HOF – NACHT #2#\n\nEin Hund bellt im Hof.\n\nBERT\nSei still.\n\n";

fn scene(id: &str, number: &str, heading: &str) -> Scene {
    Scene {
        id: id.into(),
        number: number.into(),
        heading: heading.into(),
        state: BookState::InBook,
        ..Scene::default()
    }
}

/// Scenes 1 (`aaaa`) and 2 (`bbbb`), saved, so the register holds the prints of the book.
fn make(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.script.scene_numbering = SceneNumbering::Locked;
    project.scenes = vec![
        scene("aaaa", "1", "INT. SAAL – TAG"),
        scene("bbbb", "2", "EXT. HOF – NACHT"),
    ];
    klappe_store::save(&dir, &project, Some(&format!("{HALL}{YARD}"))).unwrap();
    Session::open(&dir)
        .unwrap()
        .save(OnOutside::Overwrite)
        .unwrap();

    dir
}

fn run(s: &mut Session, edit: StrandEdit) -> Result<(), ServiceError> {
    s.edit_project(ProjectEdit::Strand(edit))
}

/// Makes a strand, on `scene` if given; its id.
fn add(s: &mut Session, name: &str, scene: Option<&str>) -> String {
    let scene = scene.map(str::to_owned);
    run(
        s,
        StrandEdit::AddStrand {
            name: name.into(),
            scene,
        },
    )
    .unwrap();

    s.project().strands.last().unwrap().id.clone()
}

fn stamp(s: &mut Session, scene: &str, stamp: &str) {
    run(
        s,
        StrandEdit::SetStamp {
            scene: scene.into(),
            stamp: stamp.into(),
        },
    )
    .unwrap();
}

/// The names of the strands and the stamp the scene list shows for `id`.
fn shown(s: &Session, id: &str) -> (Vec<String>, String) {
    let row = s
        .overview()
        .scenes
        .into_iter()
        .find(|r| r.id == id)
        .unwrap();

    (row.strands.into_iter().map(|m| m.name).collect(), row.stamp)
}

#[test]
fn strands_and_stamps_survive_a_save() {
    let dir = make("strands-save");
    let mut s = Session::open(&dir).unwrap();
    add(&mut s, "Liebe", Some("aaaa"));
    add(&mut s, "Erbe", Some("aaaa"));
    stamp(&mut s, "aaaa", "  NEU ");
    s.save(OnOutside::Overwrite).unwrap();

    let s = Session::open(&dir).unwrap();

    assert_eq!(
        shown(&s, "aaaa"),
        (vec!["Liebe".into(), "Erbe".into()], "NEU".into())
    );
    assert_eq!(shown(&s, "bbbb"), (Vec::new(), String::new()));
    let colors: Vec<FigureColor> = s.project().strands.iter().map(|x| x.color).collect();
    assert_eq!(colors, FigureColor::ALL[..2]);
    let header = std::fs::read_to_string(dir.join("projekt.toml")).unwrap();
    assert!(
        header.contains("[[strang]]") && header.contains("color = \"red\""),
        "{header}"
    );
}

#[test]
fn every_edit_is_one_undo_step() {
    let mut s = Session::open(&make("strands-undo")).unwrap();
    add(&mut s, "Liebe", Some("aaaa"));
    stamp(&mut s, "aaaa", "PRÜFEN");

    s.undo();
    assert_eq!(shown(&s, "aaaa"), (vec!["Liebe".into()], String::new()));
    s.undo();
    assert!(s.project().strands.is_empty());
    assert_eq!(shown(&s, "aaaa"), (Vec::new(), String::new()));
}

#[test]
fn a_deleted_strand_leaves_every_scene_and_undo_brings_it_back() {
    let mut s = Session::open(&make("strands-delete")).unwrap();
    let love = add(&mut s, "Liebe", Some("aaaa"));
    let heirs = add(&mut s, "Erbe", Some("bbbb"));
    run(
        &mut s,
        StrandEdit::AddSceneStrand {
            scene: "bbbb".into(),
            strand: love.clone(),
        },
    )
    .unwrap();
    assert_eq!(s.overview().strands[0].scenes, 2);

    run(&mut s, StrandEdit::RemoveStrand { id: love.clone() }).unwrap();

    assert_eq!(shown(&s, "aaaa").0, Vec::<String>::new());
    assert_eq!(shown(&s, "bbbb").0, vec!["Erbe"]);
    assert_eq!(s.project().scenes[1].sheet.strands, vec![heirs]);
    s.undo();
    assert_eq!(shown(&s, "bbbb").0, vec!["Liebe", "Erbe"]);
}

#[test]
fn strands_are_renamed_recoloured_and_reordered() {
    let mut s = Session::open(&make("strands-manage")).unwrap();
    let love = add(&mut s, "Liebe", Some("aaaa"));
    let heirs = add(&mut s, "Erbe", Some("aaaa"));

    run(
        &mut s,
        StrandEdit::EditStrand {
            id: love.clone(),
            name: "Romanze".into(),
            color: FigureColor::Cyan,
        },
    )
    .unwrap();
    run(
        &mut s,
        StrandEdit::MoveStrand {
            id: heirs.clone(),
            index: 0,
        },
    )
    .unwrap();

    assert_eq!(shown(&s, "aaaa").0, vec!["Erbe", "Romanze"]);
    let taken = run(
        &mut s,
        StrandEdit::EditStrand {
            id: heirs,
            name: "romanze".into(),
            color: FigureColor::Red,
        },
    );
    assert!(
        matches!(taken, Err(ServiceError::NameTaken(_))),
        "{taken:?}"
    );
    let empty = run(
        &mut s,
        StrandEdit::AddStrand {
            name: " ".into(),
            scene: None,
        },
    );
    assert!(empty.is_err());
    let long = run(
        &mut s,
        StrandEdit::SetStamp {
            scene: "aaaa".into(),
            stamp: "x".repeat(MAX_STAMP_CHARS + 1),
        },
    );
    assert!(
        matches!(long, Err(ServiceError::BadValue { .. })),
        "{long:?}"
    );
}

/// A scene moved to another place in the book takes them along; a scene cut in two by a new
/// heading is asked about, and keeps them on the part the user names.
#[test]
fn a_move_and_a_split_keep_them_with_the_scene() {
    let dir = make("strands-split");
    let long = "Die Kerzen brennen. Anna zaehlt die Stuehle an der langen Tafel.\n\n\
                Sie oeffnet die Fenster und sieht lange in den Garten hinaus.\n\n";
    let hall = HALL.replace("ANNA\n", &format!("{long}ANNA\n"));
    std::fs::write(dir.join("drehbuch.fountain"), format!("{hall}{YARD}")).unwrap();
    let mut s = Session::open(&dir).unwrap();
    add(&mut s, "Liebe", Some("aaaa"));
    stamp(&mut s, "bbbb", "KÜRZEN");
    s.save(OnOutside::Overwrite).unwrap();
    let moved = |s: &Session| {
        assert_eq!(shown(s, "aaaa"), (vec!["Liebe".into()], String::new()));
        assert_eq!(shown(s, "bbbb"), (Vec::new(), "KÜRZEN".into()));
    };

    std::fs::write(dir.join("drehbuch.fountain"), format!("{YARD}{hall}")).unwrap();
    let mut s = Session::open(&dir).unwrap();
    assert_eq!(s.project().scenes[0].id, "bbbb", "book order");
    moved(&s);
    s.save(OnOutside::Overwrite).unwrap();

    let split = hall.replace("ANNA\n", "INT. FLUR – TAG #1A#\n\nANNA\n");
    std::fs::write(dir.join("drehbuch.fountain"), format!("{YARD}{split}")).unwrap();
    let mut s = Session::open(&dir).unwrap();

    moved(&s);
    let asked = s.pending_scenes()[0].clone();
    assert_eq!(asked.id, "aaaa");
    let first = asked.candidates.iter().find(|c| c.number == "1").unwrap();
    s.resolve_scene("aaaa", Choice::Scene(first.clone()))
        .unwrap();

    assert_eq!(s.project().scenes.len(), 3);
    moved(&s);
    let new = s
        .project()
        .scenes
        .iter()
        .find(|x| !["aaaa", "bbbb"].contains(&x.id.as_str()));
    assert!(new.unwrap().sheet.is_empty());
}

#[test]
fn the_strips_and_the_scene_report_carry_them() {
    let mut s = Session::open(&make("strands-report")).unwrap();
    let head = |s: &mut Session| {
        s.report_tables(Report::Scenes, "", Language::German)
            .unwrap()[0]
            .head
            .clone()
    };
    assert!(!head(&mut s)
        .iter()
        .any(|h| h == "Stränge" || h == "Stempel"));

    add(&mut s, "Liebe", Some("aaaa"));
    assert!(head(&mut s).iter().any(|h| h == "Stränge"));
    assert!(!head(&mut s).iter().any(|h| h == "Stempel"));
    stamp(&mut s, "bbbb", "NEU");
    let table = s
        .report_tables(Report::Scenes, "", Language::German)
        .unwrap()
        .remove(0);
    assert_eq!(table.head[5..], ["Stränge", "Stempel"]);
    assert_eq!(table.rows[0][5..], ["Liebe", ""]);
    assert_eq!(table.rows[1][5..], ["", "NEU"]);

    s.edit_project(ProjectEdit::Schedule(ScheduleEdit::AddSchedule {
        name: "A".into(),
    }))
    .unwrap();
    let id = s.project().schedules[0].id.clone();
    let view = s.schedule(&id).unwrap();
    let names: Vec<&str> = view.unscheduled[0]
        .strands
        .iter()
        .map(|m| m.name.as_str())
        .collect();
    assert_eq!(names, ["Liebe"]);
    assert_eq!(view.unscheduled[1].stamp, "NEU");
}
