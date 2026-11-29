//! A drone flies higher than other cameras (D-60), on the example project: camera `a` has marks
//! at 0 s and 6 s, both 1.6 m high and level. A mark's edit applies to the mark at the playhead.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::Rig;
use klappe_services::{Field, PlanEdit, SceneRole, ServiceError, Session, Source};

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
    assert!(is_bad(set_rig(&mut s, Rig::Dolly), Field::Rig));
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
