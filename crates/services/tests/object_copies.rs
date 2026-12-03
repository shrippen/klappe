//! Copying a set object with its way and copying a mark of that way (LH-24, LH-08), on the
//! example project: the pillar `saeule-1` stands at (6, 4); Elisabeth walks from (3, 6.5) at
//! 0 s, pauses 2 s, and arrives at (10, 6.5) at 6 s.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{Layer, Lock, PlanEdit, Point, ServiceError, Session, Snapping, Source};

/// Walking speed that times a way, as new marks do (m/s).
const WALK_M_S: f64 = 1.4;

const PILLAR: &str = "saeule-1";

const BY: (f64, f64) = (0.5, 0.5);

fn open() -> Session {
    let mut s = Session::open(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"),
    )
    .unwrap();
    s.set_snapping(Snapping::Off);
    s
}

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

fn near(a: Point, b: Point) -> bool {
    a.distance_m(b) < 1e-9
}

fn pillar_mark(index: usize) -> Source {
    Source::ObjectMark {
        object: PILLAR.into(),
        index,
    }
}

fn copy(s: &mut Session, sources: Vec<Source>) -> Result<(), ServiceError> {
    s.edit_plan(PlanEdit::Duplicate {
        sources,
        dx_m: BY.0,
        dy_m: BY.1,
    })
}

/// The pillar walks at 0 s from (6, 4) to (6, 10) and on to (9, 10).
fn walk_pillar(s: &mut Session) {
    s.set_time(0.0);
    for at in [p(6.0, 10.0), p(9.0, 10.0)] {
        s.edit_plan(PlanEdit::AddObjectMark {
            object: PILLAR.into(),
            at,
        })
        .unwrap();
    }
}

/// A mark of an object's way: time, place, turn, pause, carrier.
#[derive(Debug, PartialEq)]
struct Seen {
    at_s: f64,
    at: Point,
    rotation_deg: f64,
    hold_s: f64,
    carried_by: Option<String>,
}

fn track_of(s: &Session, object: &str) -> Vec<Seen> {
    let Some(track) = s.plan().unwrap().object_track(object) else {
        return Vec::new();
    };

    track
        .marks
        .iter()
        .map(|m| Seen {
            at_s: m.at_s,
            at: m.at,
            rotation_deg: m.rotation_deg,
            hold_s: m.hold_s,
            carried_by: m.carried_by.clone(),
        })
        .collect()
}

/// The id of the object copied last.
fn copied_id(s: &Session) -> String {
    s.project().locations[0]
        .set
        .objects
        .last()
        .unwrap()
        .id
        .clone()
}

/// The copy of a walking object walks the same way at the same times, by the offset away;
/// pause and turn stay.
#[test]
fn a_copied_object_takes_its_way_along() {
    let mut s = open();
    walk_pillar(&mut s);
    s.edit_plan(PlanEdit::SetHold {
        source: pillar_mark(1),
        hold_s: 1.5,
    })
    .unwrap();
    let original = track_of(&s, PILLAR);

    copy(&mut s, vec![Source::Object(PILLAR.into())]).unwrap();

    let copied = track_of(&s, &copied_id(&s));
    assert_eq!(copied.len(), original.len());
    for (c, o) in copied.iter().zip(&original) {
        assert!(near(c.at, p(o.at.x_m + BY.0, o.at.y_m + BY.1)));
        assert_eq!(c.at_s, o.at_s);
        assert_eq!(c.hold_s, o.hold_s);
        assert_eq!(c.rotation_deg, o.rotation_deg);
    }
    assert_eq!(track_of(&s, PILLAR), original);
}

/// The copy is carried by the same figure, as a copied camera follows the same one: it keeps
/// its own offset to her.
#[test]
fn a_copied_object_keeps_its_carrier() {
    let mut s = open();
    walk_pillar(&mut s);
    s.edit_plan(PlanEdit::SetCarrier {
        source: pillar_mark(0),
        figure: Some("elisabeth".into()),
    })
    .unwrap();

    copy(&mut s, vec![Source::Object(PILLAR.into())]).unwrap();

    let copied = track_of(&s, &copied_id(&s));
    assert_eq!(copied[0].carried_by.as_deref(), Some("elisabeth"));
}

/// One undo step takes the copy and its way back.
#[test]
fn undo_takes_the_copy_and_its_way_back() {
    let mut s = open();
    walk_pillar(&mut s);
    let tracks = s.plan().unwrap().object_tracks.len();

    copy(&mut s, vec![Source::Object(PILLAR.into())]).unwrap();
    assert_eq!(s.plan().unwrap().object_tracks.len(), tracks + 1);

    s.undo();
    assert_eq!(s.plan().unwrap().object_tracks.len(), tracks);
}

/// An object without a way has a copy without one.
#[test]
fn a_still_object_has_a_still_copy() {
    let mut s = open();

    copy(&mut s, vec![Source::Object(PILLAR.into())]).unwrap();

    assert!(s.plan().unwrap().object_tracks.is_empty());
}

/// A copied mark comes right after its original, by the offset away and a walk of
/// 0.5·√2 m later; the mark behind it moves later by that walk. The carrier carries on from
/// the copy.
#[test]
fn a_copied_object_mark_follows_the_original() {
    let mut s = open();
    walk_pillar(&mut s);
    s.edit_plan(PlanEdit::SetCarrier {
        source: pillar_mark(1),
        figure: Some("elisabeth".into()),
    })
    .unwrap();
    let before = track_of(&s, PILLAR);
    let walk_s = (BY.0 * BY.0 + BY.1 * BY.1).sqrt() / WALK_M_S;

    copy(&mut s, vec![pillar_mark(1)]).unwrap();

    let after = track_of(&s, PILLAR);
    assert_eq!(after.len(), 4);
    assert_eq!(after[1], before[1]);
    assert!(near(after[2].at, p(6.5, 10.5)));
    assert!((after[2].at_s - (before[1].at_s + walk_s)).abs() < 1e-9);
    assert_eq!(after[2].rotation_deg, before[1].rotation_deg);
    assert_eq!(after[2].hold_s, 0.0);
    assert_eq!(after[2].carried_by.as_deref(), Some("elisabeth"));
    assert!(near(after[3].at, before[2].at));
    assert!((after[3].at_s - (before[2].at_s + walk_s)).abs() < 1e-9);
    assert_eq!(s.undo_step(), Some("Duplicate"));
}

/// Two marks of one way are copied each behind its own original.
#[test]
fn object_marks_are_copied_each_behind_its_own() {
    let mut s = open();
    walk_pillar(&mut s);

    copy(&mut s, vec![pillar_mark(0), pillar_mark(1)]).unwrap();

    let at: Vec<Point> = track_of(&s, PILLAR).iter().map(|m| m.at).collect();
    let want = [
        p(6.0, 4.0),
        p(6.5, 4.5),
        p(6.0, 10.0),
        p(6.5, 10.5),
        p(9.0, 10.0),
    ];
    assert_eq!(at.len(), want.len());
    assert!(at.iter().zip(want).all(|(a, b)| near(*a, b)));
}

#[test]
fn a_locked_set_refuses_the_mark_copy() {
    let mut s = open();
    walk_pillar(&mut s);
    s.set_lock(Layer::Set, Lock::Locked);

    let result = copy(&mut s, vec![pillar_mark(0)]);

    assert!(matches!(result, Err(ServiceError::Locked(Layer::Set))));
    assert_eq!(track_of(&s, PILLAR).len(), 3);
}
