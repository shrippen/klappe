//! A mark stays within the bounds a template file holds (audit 22, finding 3): what an edit
//! lets a plan hold, saving the plan as a template can take.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{Field, PlanEdit, Point, ServiceError, Session, Source};

const FAR_M: f64 = 5000.0;

fn open() -> Session {
    Session::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"))
        .unwrap()
}

fn is_bad(result: Result<(), ServiceError>) -> bool {
    matches!(
        result,
        Err(ServiceError::BadValue {
            field: Field::Point,
            ..
        })
    )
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
