#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{catalog, clip, files, ids};
use klappe_material::{refresh, Catalog, MaterialError, RoleList, SCHEMA};

#[test]
fn a_catalog_survives_yaml() {
    let mut scan = files(&[
        "g/GX010001.MP4",
        "g/GX020001.MP4",
        "i/D_1.NEF",
        "i/D_2.NEF",
        "a/x.srt",
    ]);
    scan.push(clip("A/C1.mp4", "2026-05-01T10:00:00Z", 12.5, "7"));
    let mut c = refresh(&catalog(), scan, &mut ids());
    c.recordings[0].role = Some("main".into());
    c.recordings[0].assigned.take = Some(2);
    c.recordings[0].rejected.push("role:sound".into());
    c.missing.push("gone.mp4".into());

    let text = c.to_yaml().unwrap();

    assert_eq!(Catalog::from_yaml(&text).unwrap(), c);
}

#[test]
fn a_newer_schema_is_refused() {
    let text = format!("schema: {}\nsource: {{id: s, name: n}}\n", SCHEMA + 1);

    assert!(matches!(
        Catalog::from_yaml(&text),
        Err(MaterialError::NewerSchema { .. })
    ));
}

#[test]
fn text_that_is_no_catalog_is_an_error() {
    assert!(matches!(
        Catalog::from_yaml("- just\n- a list\n"),
        Err(MaterialError::Yaml(_))
    ));
}

#[test]
fn the_standard_roles_and_tasks() {
    let list = RoleList::standard();
    let role = |id: &str| list.roles.iter().find(|r| r.id == id).unwrap();

    let ids: Vec<&str> = list.roles.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "main",
            "witness",
            "sound",
            "scan",
            "hdri",
            "drone",
            "reference",
            "training",
            "reject"
        ]
    );
    assert_eq!(role("main").tasks, ["edit", "grade"]);
    assert_eq!(role("sound").tasks, ["sync_sound"]);
    assert_eq!(role("training").tasks, ["training"]);
    assert!(role("scan").tasks.is_empty());
    assert!(list.roles.iter().all(|r| r.name.is_none()));

    let tasks: Vec<&str> = list.tasks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(
        tasks,
        [
            "edit",
            "sync_sound",
            "grade",
            "matchmove",
            "keying",
            "comp",
            "training"
        ]
    );
}
