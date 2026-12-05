//! A camera mark's circle is selected and edited itself, not the camera at the playhead
//! (D-69), on the example project: camera A has marks at 0 s and 6 s.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_model::{Curve, Rig};
use klappe_services::{Layer, Lock, PlanEdit, PlanMode, Point, ServiceError, Session, Source};

fn open() -> Session {
    Session::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"))
        .unwrap()
}

fn camera_mark(index: usize) -> Source {
    Source::CameraMark {
        camera: "a".into(),
        index,
    }
}

fn at(s: &Session, index: usize) -> Point {
    s.plan().unwrap().camera("a").unwrap().marks[index].at
}

fn facing(s: &Session, index: usize) -> f64 {
    s.plan().unwrap().camera("a").unwrap().marks[index].facing_deg
}

/// The playhead stands at the first mark; the second one is the target.
fn open_at_first() -> Session {
    let mut s = open();
    s.set_mode(PlanMode::Stage);
    s.set_time(0.0);

    s
}

#[test]
fn a_click_on_the_circle_picks_the_mark() {
    let s = open_at_first();

    assert_eq!(s.pick(at(&s, 1)), Some(camera_mark(1)));
}

#[test]
fn a_drag_moves_that_mark() {
    let mut s = open_at_first();
    let first = at(&s, 0);
    let to = Point::new(first.x_m + 1.0, first.y_m + 2.0);

    s.edit_plan(PlanEdit::Move {
        source: camera_mark(1),
        to,
    })
    .unwrap();

    assert_eq!(at(&s, 0), first);
    assert!(at(&s, 1).distance_m(to) < 1e-6);
}

#[test]
fn a_turn_turns_that_mark() {
    let mut s = open_at_first();
    let first = facing(&s, 0);

    s.edit_plan(PlanEdit::Turn {
        source: camera_mark(1),
        facing_deg: 123.0,
    })
    .unwrap();

    assert_eq!(facing(&s, 0), first);
    assert!((facing(&s, 1) - 123.0).abs() < 1e-9);
}

#[test]
fn a_spin_turns_that_mark() {
    let mut s = open_at_first();
    let (first, second) = (facing(&s, 0), facing(&s, 1));

    s.edit_plan(PlanEdit::Spin {
        source: camera_mark(1),
        by_deg: 15.0,
    })
    .unwrap();

    assert_eq!(facing(&s, 0), first);
    assert!(((facing(&s, 1) - second - 15.0).rem_euclid(360.0)).abs() < 1e-9);
}

#[test]
fn remove_deletes_that_mark() {
    let mut s = open_at_first();
    let first = at(&s, 0);
    let count = s.plan().unwrap().camera("a").unwrap().marks.len();

    s.edit_plan(PlanEdit::Remove {
        source: camera_mark(1),
    })
    .unwrap();

    let marks = &s.plan().unwrap().camera("a").unwrap().marks;
    assert_eq!(marks.len(), count - 1);
    assert_eq!(marks[0].at, first);
}

#[test]
fn a_locked_camera_layer_refuses_it() {
    let mut s = open_at_first();
    s.set_lock(Layer::Cameras, Lock::Locked);

    let result = s.edit_plan(PlanEdit::Move {
        source: camera_mark(1),
        to: Point::new(1.0, 1.0),
    });

    assert!(matches!(result, Err(ServiceError::Locked(Layer::Cameras))));
}

#[test]
fn the_lens_is_set_on_that_mark() {
    let mut s = open_at_first();

    s.edit_plan(PlanEdit::SetMarkLens {
        source: camera_mark(1),
        lens_mm: Some(85.0),
    })
    .unwrap();

    let marks = &s.plan().unwrap().camera("a").unwrap().marks;
    assert_eq!(marks[0].lens_mm, None);
    assert_eq!(marks[1].lens_mm, Some(85.0));
    assert_eq!(s.mark_info(&camera_mark(1)).unwrap().lens_mm, Some(85.0));
}

#[test]
fn the_hold_is_set_on_that_mark() {
    let mut s = open_at_first();
    let first = s.plan().unwrap().camera("a").unwrap().marks[0].hold_s;

    s.edit_plan(PlanEdit::SetHold {
        source: camera_mark(1),
        hold_s: 2.0,
    })
    .unwrap();

    let marks = &s.plan().unwrap().camera("a").unwrap().marks;
    assert_eq!(marks[0].hold_s, first);
    assert_eq!(marks[1].hold_s, 2.0);
}

#[test]
fn a_mark_that_is_gone_refuses_the_hold() {
    let mut s = open_at_first();

    let result = s.edit_plan(PlanEdit::SetHold {
        source: camera_mark(5),
        hold_s: 2.0,
    });

    assert!(matches!(result, Err(ServiceError::Gone)));
}

#[test]
fn height_and_tilt_are_set_on_that_mark() {
    let mut s = open_at_first();
    let first = s.plan().unwrap().camera("a").unwrap().marks[0].height_m;

    s.edit_plan(PlanEdit::SetCameraAim {
        source: camera_mark(1),
        height_m: 2.0,
        tilt_deg: -10.0,
    })
    .unwrap();

    let marks = &s.plan().unwrap().camera("a").unwrap().marks;
    assert_eq!(marks[0].height_m, first);
    assert_eq!((marks[1].height_m, marks[1].tilt_deg), (2.0, -10.0));
}

/// The last mark goes the way of the camera: here a shot still uses it, so both are refused.
#[test]
fn the_last_mark_goes_the_way_of_the_camera() {
    let mut s = open_at_first();
    s.edit_plan(PlanEdit::Remove {
        source: camera_mark(1),
    })
    .unwrap();

    let mark = s.edit_plan(PlanEdit::Remove {
        source: camera_mark(0),
    });
    let camera = s.edit_plan(PlanEdit::Remove {
        source: Source::Camera("a".into()),
    });

    assert!(matches!(mark, Err(ServiceError::CameraInUse { .. })));
    assert_eq!(format!("{mark:?}"), format!("{camera:?}"));
    assert_eq!(s.plan().unwrap().camera("a").unwrap().marks.len(), 1);
}

#[test]
fn the_way_shape_is_set_on_that_mark() {
    let mut s = open_at_first();

    s.edit_plan(PlanEdit::SetCurve {
        source: camera_mark(1),
        curve: Curve::Straight,
    })
    .unwrap();

    assert_eq!(
        s.plan().unwrap().camera("a").unwrap().marks[1].curve,
        Curve::Straight
    );
}

#[test]
fn the_rig_is_set_on_that_mark() {
    let mut s = open_at_first();
    let first = s.plan().unwrap().camera("a").unwrap().marks[0].rig;

    s.edit_plan(PlanEdit::SetRig {
        source: camera_mark(1),
        rig: Rig::Crane,
    })
    .unwrap();

    let marks = &s.plan().unwrap().camera("a").unwrap().marks;
    assert_eq!((marks[0].rig, marks[1].rig), (first, Rig::Crane));
}
