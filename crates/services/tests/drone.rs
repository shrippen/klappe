//! A drone flies higher than other cameras (D-60), on the example project: camera `a` has marks
//! at 0 s and 6 s, both 1.6 m high and level. A mark's edit applies to the mark at the playhead.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::Rig;
use klappe_services::{Field, PlanEdit, Point, SceneRole, ServiceError, Session, Source};

const WIDTH_PX: usize = 120;
const LEG_S: f64 = 6.0;
const STRAIGHT_DOWN_DEG: f64 = -90.0;

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn open() -> Session {
    Session::open(&example()).unwrap()
}

fn camera() -> Source {
    Source::Camera("a".into())
}

fn set_rig(s: &mut Session, rig: Rig) -> Result<(), ServiceError> {
    s.edit_plan(PlanEdit::SetRig {
        source: camera(),
        rig,
    })
}

fn set_aim(s: &mut Session, height_m: f64, tilt_deg: f64) -> Result<(), ServiceError> {
    s.edit_plan(PlanEdit::SetCameraAim {
        source: camera(),
        height_m,
        tilt_deg,
    })
}

fn heights(s: &Session) -> Vec<f64> {
    let camera = s.plan().unwrap().camera("a").unwrap();

    camera.marks.iter().map(|m| m.height_m).collect()
}

fn is_bad(result: Result<(), ServiceError>, field: Field) -> bool {
    matches!(result, Err(ServiceError::BadValue { field: f, .. }) if f == field)
}

/// The camera flies to its second mark as a drone.
fn drone_leg() -> Session {
    let mut s = open();
    s.set_time(LEG_S);
    set_rig(&mut s, Rig::Drone).unwrap();

    s
}

#[test]
fn a_drone_mark_may_be_up_to_120_m_high() {
    let mut s = drone_leg();

    set_aim(&mut s, 120.0, 0.0).unwrap();
    assert_eq!(heights(&s), [1.6, 120.0]);

    assert!(is_bad(set_aim(&mut s, 120.1, 0.0), Field::Height));
    assert_eq!(heights(&s), [1.6, 120.0]);
}

#[test]
fn other_rigs_stay_within_50_m() {
    let mut s = open();
    s.set_time(LEG_S);

    set_aim(&mut s, 50.0, 0.0).unwrap();
    assert!(is_bad(set_aim(&mut s, 50.1, 0.0), Field::Height));
    assert_eq!(heights(&s), [1.6, 50.0]);
}

/// The first mark has no leg of its own: it counts with the leg that leaves it.
#[test]
fn the_first_mark_counts_with_the_leg_that_leaves_it() {
    let mut s = open();
    s.set_time(0.0);
    assert!(is_bad(set_aim(&mut s, 100.0, 0.0), Field::Height));

    s.set_time(LEG_S);
    set_rig(&mut s, Rig::Drone).unwrap();
    s.set_time(0.0);

    set_aim(&mut s, 100.0, 0.0).unwrap();
    assert_eq!(heights(&s), [100.0, 1.6]);
}

#[test]
fn a_mark_cannot_leave_the_drone_while_it_is_too_high() {
    let mut s = drone_leg();
    set_aim(&mut s, 100.0, 0.0).unwrap();

    assert!(is_bad(set_rig(&mut s, Rig::Crane), Field::Rig));
    assert_eq!(
        s.plan().unwrap().camera("a").unwrap().marks[1].rig,
        Rig::Drone
    );

    // Nor can the rig of the leg that the first mark counts with.
    s.set_time(0.0);
    set_aim(&mut s, 100.0, 0.0).unwrap();
    s.set_time(LEG_S);
    set_aim(&mut s, 40.0, 0.0).unwrap();
    let refused = set_rig(&mut s, Rig::Crane);
    assert!(
        matches!(&refused, Err(ServiceError::BadValue { value, .. }) if value == "crane"),
        "{refused:?}"
    );
}

#[test]
fn nothing_beyond_the_drone_limit_is_ever_allowed() {
    let mut s = drone_leg();

    assert!(is_bad(set_aim(&mut s, 1000.0, 0.0), Field::Height));
    assert!(is_bad(set_aim(&mut s, f64::NAN, 0.0), Field::Height));
}

/// The 3D view has no far plane: a drone at 100 m looking straight down sees the floor.
#[test]
fn a_drone_at_100_m_looking_down_sees_the_floor() {
    let mut s = drone_leg();
    set_aim(&mut s, 100.0, STRAIGHT_DOWN_DEG).unwrap();

    let picture = s.camera_picture(Some("a"), WIDTH_PX).unwrap();

    assert!(picture.frame.role.contains(&SceneRole::Floor.code()));
}

fn heights_and_rigs(s: &Session) -> Vec<(f64, Rig)> {
    let camera = s.plan().unwrap().camera("a").unwrap();

    camera.marks.iter().map(|m| (m.height_m, m.rig)).collect()
}

/// A drone at 100 m: the next mark continues the leg, so it is a drone's too.
#[test]
fn a_mark_added_after_a_high_drone_mark_stays_a_drone() {
    let mut s = drone_leg();
    set_aim(&mut s, 100.0, 0.0).unwrap();

    s.edit_plan(PlanEdit::AddCameraMark {
        camera: "a".into(),
        at: Point::new(9.0, 5.2),
    })
    .unwrap();

    let marks = heights_and_rigs(&s);
    assert_eq!(marks.len(), 3);
    assert_eq!(marks[2], (100.0, Rig::Drone));
}

/// The first mark counts with the leg that leaves it; a mark set before it is where the drone
/// comes from, so the old first mark is reached by drone.
#[test]
fn a_mark_set_before_a_high_first_mark_works() {
    let mut s = drone_leg();
    s.set_time(0.0);
    set_aim(&mut s, 100.0, 0.0).unwrap();

    s.edit_plan(PlanEdit::AddMarkBefore {
        source: camera(),
        at: Point::new(7.0, 12.0),
    })
    .unwrap();

    let marks = heights_and_rigs(&s);
    assert_eq!(marks.len(), 3);
    assert_eq!(marks[0].0, 100.0);
    assert_eq!(marks[1], (100.0, Rig::Drone));
}

/// A project that was saved too high stays editable: its old mark moving to another place in the
/// list is no new violation.
#[test]
fn an_old_violation_does_not_block_an_insert_in_front() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("drone-old-violation");
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example(), &dir);
    let file = dir.join("szenen/m4djbtj6.json");
    let text = std::fs::read_to_string(&file).unwrap();
    // The second mark of camera a (the second 1.6 in the file).
    let first = text.find("\"height_m\": 1.6").unwrap();
    let second = first + 1 + text[first + 1..].find("\"height_m\": 1.6").unwrap();
    let high = format!(
        "{}\"height_m\": 100.0{}",
        &text[..second],
        &text[second + 15..]
    );
    std::fs::write(&file, high).unwrap();
    let mut s = Session::open(&dir).unwrap();
    assert_eq!(heights_and_rigs(&s)[1].0, 100.0);

    s.edit_plan(PlanEdit::AddMarkBefore {
        source: camera(),
        at: Point::new(7.0, 12.0),
    })
    .unwrap();

    assert_eq!(heights_and_rigs(&s).len(), 3);
}

/// Mark 2 is too high for its dolly already: the refusal names the rig chosen at mark 3, not
/// the old mark's.
#[test]
fn an_old_violation_leaves_the_chosen_rig_in_the_refusal() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("drone-chosen-rig");
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example(), &dir);
    let file = dir.join("szenen/m4djbtj6.json");
    let text = std::fs::read_to_string(&file).unwrap();
    // The second 1.6 in the file is mark 2 of camera a, its last one.
    let first = text.find("\"height_m\": 1.6").unwrap();
    let second = first + 1 + text[first + 1..].find("\"height_m\": 1.6").unwrap();
    let end = second + text[second..].find("\n          ],").unwrap();
    let third = r#",{"at_s": 12.0, "at": {"x_m": 9.0, "y_m": 7.0}, "facing_deg": 320.0,
        "height_m": 80.0, "tilt_deg": 0.0, "hold_s": 0.0, "rig": "drone"}"#;
    let high = format!(
        "{}\"height_m\": 100.0{}{third}{}",
        &text[..second],
        &text[second + 15..end],
        &text[end..]
    );
    std::fs::write(&file, high).unwrap();
    let mut s = Session::open(&dir).unwrap();
    s.set_time(2.0 * LEG_S);

    let refused = set_rig(&mut s, Rig::Crane);

    assert!(
        matches!(&refused, Err(ServiceError::BadValue { value, .. }) if value == "crane"),
        "{refused:?}"
    );
}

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
