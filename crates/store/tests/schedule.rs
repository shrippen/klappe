//! The shooting schedule: `drehplan/<id>.toml`, one file per version, optional.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_model::{Project, Schedule, ShootDay, Strip, FIRST_UNIT};
use klappe_store::{file_name, kind_of, load, read_tree, save, FileKind, StoreError};

fn dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);

    dir
}

fn schedule(id: &str) -> Schedule {
    Schedule {
        id: id.into(),
        name: format!("Fassung {id}"),
        days: vec![ShootDay {
            id: "d1".into(),
            date: Some("2027-03-15".into()),
            unit: 2,
            strips: vec![
                Strip::Scene { scene: "s1".into() },
                Strip::Move {
                    note: "Burghof".into(),
                },
                // An unknown scene loads and stays.
                Strip::Scene {
                    scene: "gone".into(),
                },
            ],
        }],
    }
}

/// What a save writes loads back the same; a removed version loses its file.
#[test]
fn versions_round_trip() {
    let dir = dir("schedule-round-trip");
    let mut project = Project::new("T");
    project.schedules = vec![schedule("a"), schedule("b")];
    project.active_schedule = Some("b".into());

    save(&dir, &project, None).unwrap();
    let loaded = load(&dir).unwrap().project;

    assert_eq!(loaded.schedules, project.schedules);
    assert_eq!(loaded.active_schedule, project.active_schedule);
    assert!(read_tree(&dir).unwrap().contains_key("drehplan/a.toml"));

    project.schedules.pop();
    save(&dir, &project, None).unwrap();

    assert!(!dir.join("drehplan/b.toml").exists());
    let loaded = load(&dir).unwrap().project;
    assert_eq!(loaded.schedules.len(), 1);
    // The id of a version that is gone is not written.
    assert_eq!(loaded.active_schedule, None);
}

/// An active id without a version loads as it is and goes with the next save.
#[test]
fn an_unknown_active_version_loads() {
    let dir = dir("schedule-unknown-active");
    save(&dir, &Project::new("T"), None).unwrap();
    let header = dir.join("projekt.toml");
    let text = fs::read_to_string(&header).unwrap();
    fs::write(&header, format!("aktiver_drehplan = \"gone\"\n{text}")).unwrap();

    let loaded = load(&dir).unwrap().project;
    save(&dir, &loaded, None).unwrap();

    assert_eq!(load(&dir).unwrap().project.active_schedule, None);
}

/// A scene twice, a day that does not exist and unit 0 are refused.
#[test]
fn broken_versions_are_refused() {
    let breaks: [fn(&mut ShootDay); 3] = [
        |d| d.strips.push(Strip::Scene { scene: "s1".into() }),
        |d| d.date = Some("2027-02-30".into()),
        |d| d.unit = 0,
    ];
    for (i, broken) in breaks.into_iter().enumerate() {
        let dir = dir(&format!("schedule-broken-{i}"));
        let mut good = Project::new("T");
        good.schedules = vec![schedule("a")];
        save(&dir, &good, None).unwrap();

        let path = dir.join("drehplan/a.toml");
        let mut bad = schedule("a");
        broken(&mut bad.days[0]);
        fs::write(&path, toml::to_string(&bad).unwrap()).unwrap();

        assert!(
            matches!(load(&dir), Err(StoreError::Parse { .. })),
            "case {i} loads"
        );
    }
}

#[test]
fn schedule_files_have_their_kind() {
    assert_eq!(kind_of("drehplan/a.toml"), Some(FileKind::Schedule));
    assert_eq!(file_name(FileKind::Schedule), None);
    assert_eq!(FIRST_UNIT, 1);
}

/// A project without schedules loads and saves without creating `drehplan/`.
#[test]
fn no_schedule_no_folder() {
    let dir = dir("schedule-no-folder");
    let project = Project::new("T");

    save(&dir, &project, None).unwrap();
    assert!(!dir.join("drehplan").exists());

    let loaded = load(&dir).unwrap().project;
    assert!(loaded.schedules.is_empty());

    save(&dir, &loaded, None).unwrap();
    assert!(!dir.join("drehplan").exists());
}
