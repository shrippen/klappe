//! What the picture of a camera on the plan says in its header (D-59): the camera's label,
//! its colour and the number of its shot at the playhead, on a copy of the example (shots a 0-6,
//! a 6-14, b 6-9, b 9-14, a 14-20).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{CameraSpot, Session};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        std::fs::copy(entry.path(), target).unwrap();
    }
}

fn open(name: &str) -> Session {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let dir: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&from, &dir);

    Session::open(&dir).unwrap()
}

fn spot(s: &Session, id: &str) -> CameraSpot {
    s.camera_spots().into_iter().find(|p| p.id == id).unwrap()
}

#[test]
fn a_spot_names_the_camera_its_colour_and_its_shot_at_the_playhead() {
    let mut s = open("spots-header");
    let rows = s.shots();
    let number_of = |id: &str| rows.iter().find(|r| r.id == id).unwrap().number.clone();

    s.set_time(7.0);
    let a = spot(&s, "a");
    assert_eq!(a.label, "A");
    assert_eq!(a.shot, number_of("s12-2"));
    assert!(!a.color.is_empty());
    // The body (0.25 m) and its nose (0.25 m).
    assert_eq!(a.reach_m, 0.5);
    assert_eq!(spot(&s, "b").shot, number_of("s12-3"));

    // The end of a shot belongs to the next one.
    s.set_time(14.0);
    assert_eq!(spot(&s, "a").shot, number_of("s12-5"));
}

/// The plan puts the picture opposite the view (#437): the way each camera looks at its first
/// mark, as the example's file has it.
#[test]
fn a_spot_says_which_way_the_camera_looks() {
    let mut s = open("spots-facing");

    s.set_time(0.0);

    assert_eq!(spot(&s, "a").facing_deg, 330.0);
    assert_eq!(spot(&s, "b").facing_deg, 200.0);
}

#[test]
fn a_camera_without_a_shot_now_has_no_number() {
    let mut s = open("spots-none");

    s.set_time(1.0);

    assert_eq!(spot(&s, "b").shot, "");
}

#[test]
fn the_selected_shot_shows_while_the_playhead_is_outside_it() {
    let mut s = open("spots-selected");
    s.select_shot("s12-4").unwrap();
    let number = s
        .shots()
        .into_iter()
        .find(|r| r.id == "s12-4")
        .unwrap()
        .number;

    s.set_time(1.0);

    assert_eq!(spot(&s, "b").shot, number);
    assert_eq!(spot(&s, "a").shot, s.shots()[0].number);
}
