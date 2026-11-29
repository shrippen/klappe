//! The VFX checklist: a shot's needs in the scene file and the project's list in
//! `projekt.toml` (LH-124, LH-125).
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_model::{Project, Vfx, VfxPoint};
use klappe_store::{builtin_vfx, load, save};

const PROJECT_FILE: &str = "projekt.toml";
const SCENE_FILE: &str = "szenen/m4djbtj6.json";

/// The ids the standard list ships with, in order.
const STANDARD: [&str; 10] = [
    "clean-plate",
    "tracking-markers",
    "screen",
    "hdri",
    "balls",
    "color-chart",
    "lens-data",
    "survey",
    "witness",
    "rig-removal",
];

fn test_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn point(id: &str, name: Option<&str>) -> VfxPoint {
    VfxPoint {
        id: id.into(),
        name: name.map(Into::into),
    }
}

#[test]
fn the_standard_list_ships_with_the_program() {
    let ids: Vec<&str> = builtin_vfx().iter().map(|p| p.id.as_str()).collect();

    assert_eq!(ids, STANDARD);
    assert!(builtin_vfx().iter().all(|p| p.name.is_none()));
}

/// A project that never touched the list has no key, and a file without one has no list of
/// its own. The example is a project of the version before.
#[test]
fn an_old_project_loads_and_saves_without_vfx() {
    let project = load(&example()).unwrap().project;
    let dir = test_dir("vfx-old");

    assert_eq!(project.vfx, None);
    assert!(project.scenes[0].plans[0]
        .shots
        .iter()
        .all(|s| s.vfx == Vfx::default()));

    save(&dir, &project, None).unwrap();
    let header = fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
    let scene = fs::read_to_string(dir.join(SCENE_FILE)).unwrap();

    assert!(!header.contains("vfx"), "{header}");
    assert!(!scene.contains("vfx"), "{scene}");
    assert_eq!(
        scene,
        fs::read_to_string(example().join(SCENE_FILE)).unwrap()
    );
    assert_eq!(load(&dir).unwrap().project, project);
}

#[test]
fn a_shot_with_vfx_is_written_and_read_back() {
    let mut project = load(&example()).unwrap().project;
    let dir = test_dir("vfx-shot");
    project.scenes[0].plans[0].shots[0].vfx = Vfx {
        effect: "Drache über der Burg".into(),
        needs: vec!["clean-plate".into(), "hdri".into()],
        done: vec!["hdri".into()],
    };

    save(&dir, &project, None).unwrap();
    let scene = fs::read_to_string(dir.join(SCENE_FILE)).unwrap();

    assert_eq!(scene.matches("\"vfx\"").count(), 1, "{scene}");
    assert!(
        scene.contains("\"effect\": \"Drache über der Burg\""),
        "{scene}"
    );
    assert_eq!(load(&dir).unwrap().project, project);
}

/// Only what is set is written: needs without an effect, or an effect alone.
#[test]
fn a_vfx_part_writes_only_what_is_set() {
    let mut project = load(&example()).unwrap().project;
    let dir = test_dir("vfx-partial");
    project.scenes[0].plans[0].shots[0].vfx.needs = vec!["screen".into()];

    save(&dir, &project, None).unwrap();
    let scene = fs::read_to_string(dir.join(SCENE_FILE)).unwrap();

    assert!(scene.contains("\"needs\""), "{scene}");
    assert!(!scene.contains("\"effect\""), "{scene}");
    assert!(!scene.contains("\"done\""), "{scene}");
    assert_eq!(load(&dir).unwrap().project, project);
}

#[test]
fn the_projects_own_list_is_written_and_read_back() {
    let dir = test_dir("vfx-list");
    let mut project = Project::new("Film");
    project.vfx = Some(vec![
        point("clean-plate", None),
        point("hdri", Some("Himmelskugel")),
        point("drone", Some("Drohnenflug")),
    ]);

    save(&dir, &project, None).unwrap();
    let header = fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();

    assert_eq!(header.matches("[[vfx]]").count(), 3, "{header}");
    assert_eq!(header.matches("name = ").count(), 2, "{header}");
    assert_eq!(load(&dir).unwrap().project, project);
}

/// An emptied list is the project's choice: it must not turn back into the standard.
#[test]
fn an_emptied_list_stays_empty() {
    let dir = test_dir("vfx-empty");
    let mut project = Project::new("Film");
    project.vfx = Some(Vec::new());

    save(&dir, &project, None).unwrap();

    assert_eq!(load(&dir).unwrap().project.vfx, Some(Vec::new()));
}

/// A point of the project's own needs a name; one without is only for a standard id.
#[test]
fn a_nameless_point_must_be_a_standard_one() {
    let dir = test_dir("vfx-nameless");
    let mut project = Project::new("Film");
    project.vfx = Some(vec![point("drone", None)]);

    assert!(save(&dir, &project, None).is_err());

    project.vfx = Some(vec![point("hdri", None), point("hdri", None)]);

    assert!(save(&dir, &project, None).is_err());
}

#[test]
fn ids_differing_in_case_or_empty_are_refused() {
    let dir = test_dir("vfx-ids");
    let mut project = Project::new("Film");

    project.vfx = Some(vec![point("hdri", None), point("HDRI", Some("Himmel"))]);
    assert!(save(&dir, &project, None).is_err());

    project.vfx = Some(vec![point("", Some("Leer"))]);
    assert!(save(&dir, &project, None).is_err());

    project.vfx = Some(vec![point("  ", Some("Leer"))]);
    assert!(save(&dir, &project, None).is_err());
}
