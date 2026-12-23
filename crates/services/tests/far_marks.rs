//! A mark stays within the bounds a template file holds (audit 22, finding 3): what an edit
//! lets a plan hold, saving the plan as a template can take.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{Field, Pace, PlanEdit, Point, Pose, ServiceError, Session, Source};

const FAR_M: f64 = 5000.0;

fn open() -> Session {
    Session::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"))
        .unwrap()
}

fn is_bad(result: Result<(), ServiceError>) -> bool {
    is_bad_in(result, Field::Point)
}

fn is_bad_in(result: Result<(), ServiceError>, field: Field) -> bool {
    matches!(result, Err(ServiceError::BadValue { field: f, .. }) if f == field)
}

fn far() -> Point {
    Point::new(FAR_M, 0.0)
}

#[test]
fn a_figure_mark_cannot_be_dragged_beyond_the_set() {
    let mut s = open();

    let result = s.edit_plan(PlanEdit::Move {
        source: Source::Figure("elisabeth".into()),
        to: far(),
    });

    assert!(is_bad(result));
}

#[test]
fn the_refusal_of_a_far_mark_names_the_place() {
    let mut s = open();

    let result = s.edit_plan(PlanEdit::Move {
        source: Source::Figure("elisabeth".into()),
        to: far(),
    });

    assert!(
        matches!(&result, Err(ServiceError::BadValue { value, .. }) if value == "5000, 0"),
        "{result:?}"
    );
}

/// The refusal names the place the edit made, not the old far mark before it.
#[test]
fn the_refusal_beside_an_old_far_mark_names_the_new_place() {
    let mut s = old_project("far-marks-new-place", |text| {
        text.replacen("\"x_m\": 3.0,", "\"x_m\": 1500.0,", 1)
    });

    let result = s.edit_plan(PlanEdit::Move {
        source: mark(2),
        to: far(),
    });

    assert!(
        matches!(&result, Err(ServiceError::BadValue { value, .. }) if value == "5000, 0"),
        "{result:?}"
    );
}

#[test]
fn the_refusal_beside_an_old_far_camera_mark_names_the_new_place() {
    let mut s = old_project("far-marks-new-camera-place", |text| {
        text.replacen("\"x_m\": 8.0,", "\"x_m\": 1500.0,", 1)
    });
    s.set_time(6.0);

    let result = s.edit_plan(PlanEdit::Move {
        source: Source::Camera("a".into()),
        to: far(),
    });

    assert!(
        matches!(&result, Err(ServiceError::BadValue { value, .. }) if value == "5000, 0"),
        "{result:?}"
    );
}

#[test]
fn a_camera_mark_cannot_be_dragged_beyond_the_set() {
    let mut s = open();

    let result = s.edit_plan(PlanEdit::Move {
        source: Source::Camera("a".into()),
        to: far(),
    });

    assert!(is_bad(result));
}

#[test]
fn a_shifted_figure_cannot_leave_the_set() {
    let mut s = open();

    let result = s.edit_plan(PlanEdit::Shift {
        source: Source::Figure("elisabeth".into()),
        dx_m: FAR_M,
        dy_m: 0.0,
    });

    assert!(is_bad(result));
}

/// Whatever the edits let through, saving the plan as a template takes.
#[test]
fn a_plan_the_edits_allow_can_be_saved_as_a_template() {
    let mut s = open();
    let _ = s.edit_plan(PlanEdit::Move {
        source: Source::Figure("elisabeth".into()),
        to: far(),
    });

    s.save_template("Far").unwrap();
}

const PLAN_FILE: &str = "szenen/m4djbtj6.json";

/// The example project with `change` applied to the plan's file, as an old version would have
/// saved it: no check ran on its marks.
fn old_project(name: &str, change: impl Fn(&str) -> String) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"),
        &dir,
    );
    let file = dir.join(PLAN_FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, change(&text)).unwrap();

    Session::open(&dir).unwrap()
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

/// Elisabeth's third mark lies at x = 1500 m, as an old version let it be dragged (only the
/// mark: a gaze that far does not load).
fn far_figure(name: &str) -> Session {
    old_project(name, |text| {
        text.replacen("\"x_m\": 16.0,", "\"x_m\": 1500.0,", 1)
    })
}

fn mark(index: usize) -> Source {
    Source::Mark {
        character: "elisabeth".into(),
        index,
    }
}

#[test]
fn a_pace_before_an_old_far_mark_is_accepted() {
    let mut s = far_figure("far-marks-pace");

    let result = s.edit_plan(PlanEdit::SetPace {
        source: mark(1),
        pace: Pace::Run,
    });

    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_pose_of_an_old_far_mark_is_accepted() {
    let mut s = far_figure("far-marks-pose");

    let result = s.edit_plan(PlanEdit::SetPose {
        source: mark(2),
        pose: Pose::Lying,
    });

    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_figure_with_an_old_far_mark_can_be_shifted() {
    let mut s = far_figure("far-marks-shift");

    let result = s.edit_plan(PlanEdit::Shift {
        source: Source::Figure("elisabeth".into()),
        dx_m: -1.0,
        dy_m: 0.0,
    });

    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_valid_mark_still_cannot_leave_the_set_beside_an_old_far_one() {
    let mut s = far_figure("far-marks-second");

    let result = s.edit_plan(PlanEdit::Move {
        source: mark(0),
        to: far(),
    });

    assert!(is_bad(result));
}

#[test]
fn the_tilt_of_an_old_far_camera_mark_can_be_set() {
    let mut s = old_project("far-marks-camera", |text| {
        text.replace("\"x_m\": 9.0,", "\"x_m\": 1500.0,")
    });
    s.set_time(6.0);

    let result = s.edit_plan(PlanEdit::SetCameraAim {
        source: Source::Camera("a".into()),
        height_m: 1.6,
        tilt_deg: 10.0,
    });

    assert!(result.is_ok(), "{result:?}");
}

/// An old 60 m mark on a dolly is tolerated (D-60), but no height is no number or beyond a drone.
#[test]
fn an_old_high_camera_mark_takes_no_absurd_height() {
    let mut s = old_project("far-marks-height", |text| {
        text.replacen("\"height_m\": 1.6", "\"height_m\": 60.0", 1)
    });

    for height_m in [f64::NAN, 1e9] {
        let result = s.edit_plan(PlanEdit::SetCameraAim {
            source: Source::Camera("a".into()),
            height_m,
            tilt_deg: 0.0,
        });

        assert!(is_bad_in(result, Field::Height), "{height_m}");
    }
}

#[test]
fn a_template_cannot_be_put_beyond_the_set() {
    let mut s = open();
    let before = s.project().clone();

    let result = s.apply_template("long-take", far());

    assert!(is_bad(result));
    assert!(*s.project() == before);
}

/// The copy of a camera with an old bad tilt is new: the refusal names the tilt, not a point.
#[test]
fn the_refusal_names_the_field_that_fails() {
    let mut s = old_project("far-marks-tilt", |text| {
        text.replacen("\"tilt_deg\": 0.0", "\"tilt_deg\": 200.0", 1)
    });

    let result = s.edit_plan(PlanEdit::Duplicate {
        sources: vec![Source::Camera("a".into())],
        dx_m: 1.0,
        dy_m: 0.0,
    });

    assert!(is_bad_in(result, Field::Tilt));
}
