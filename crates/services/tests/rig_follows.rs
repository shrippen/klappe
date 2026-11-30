//! A new camera mark keeps the rig of the way it continues. On the example project camera `a` has marks at 0 s and 6 s.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_model::Rig;
use klappe_services::{PlanEdit, Point, Session, Source};

const LEG_S: f64 = 6.0;

/// The example with camera `a` reaching its second mark by `rig`.
fn leg_by(rig: Rig) -> Session {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let mut s = Session::open(&example).unwrap();
    s.set_time(LEG_S);
    s.edit_plan(PlanEdit::SetRig {
        source: Source::Camera("a".into()),
        rig,
    })
    .unwrap();

    s
}

fn rigs(s: &Session) -> Vec<Rig> {
    let camera = s.plan().unwrap().camera("a").unwrap();

    camera.marks.iter().map(|m| m.rig).collect()
}

fn add_after(s: &mut Session) {
    s.edit_plan(PlanEdit::AddCameraMark {
        camera: "a".into(),
        at: Point::new(9.0, 5.2),
    })
    .unwrap();
}

fn add_before(s: &mut Session) {
    s.edit_plan(PlanEdit::AddMarkBefore {
        source: Source::Camera("a".into()),
        at: Point::new(7.0, 12.0),
    })
    .unwrap();
}

#[test]
fn a_mark_after_a_crane_comes_by_crane() {
    let mut s = leg_by(Rig::Crane);
    add_after(&mut s);

    assert_eq!(rigs(&s)[2], Rig::Crane);
}

#[test]
fn a_mark_before_a_crane_leg_leads_on_by_crane() {
    let mut s = leg_by(Rig::Crane);
    add_before(&mut s);

    assert_eq!(rigs(&s)[1], Rig::Crane);
}
