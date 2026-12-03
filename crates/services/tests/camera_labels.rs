//! Labels bound to cameras, their marks and lamps (LH-118, owner 03.12.2026), on the example
//! project: camera `a` with marks at (8, 11) at 0 s and (9, 8) at 6 s, camera `b` with one mark
//! at (18, 4), the lamp `led-1` at (1, 10). They live in the plan's labels like a figure's.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_model::Note;
use klappe_services::{
    Field, Layer, Lock, ObjectChange, PlanEdit, Point, ServiceError, Session, Source,
};

fn open() -> Session {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");

    Session::open(&example).unwrap()
}

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

fn label_of(s: &Session, id: &str) -> Note {
    let labels = &s.plan().unwrap().labels;

    labels.iter().find(|n| n.id == id).unwrap().clone()
}

/// Pins a label with `change` on `source` and gives the id of the new label of the plan.
fn pin(s: &mut Session, source: Source, change: ObjectChange) -> String {
    s.edit_plan(PlanEdit::SetObject { source, change }).unwrap();

    s.plan().unwrap().labels.last().unwrap().id.clone()
}

fn camera(id: &str) -> Source {
    Source::Camera(id.into())
}

fn lamp() -> Source {
    Source::Light("led-1".into())
}

fn label(text: &str) -> ObjectChange {
    ObjectChange::Label(text.into())
}

/// A camera's label is a label of the plan beside the camera at the playhead, bound to it, and
/// follows it; undo takes the move back, the label with it.
#[test]
fn a_camera_label_follows_the_camera() {
    let mut s = open();
    s.set_time(6.0);
    let id = pin(&mut s, camera("a"), label("Totale"));
    let at = label_of(&s, &id).at;

    assert_eq!(label_of(&s, &id).bound.as_deref(), Some("camera:a"));
    assert!(at.x_m > 9.0 && at.y_m < 8.0, "{at:?}");
    assert!(s.project().locations[0]
        .set
        .notes
        .iter()
        .all(|n| n.id != id));

    s.edit_plan(PlanEdit::Move {
        source: camera("a"),
        to: p(10.0, 9.0),
    })
    .unwrap();
    assert_eq!(label_of(&s, &id).at, p(at.x_m + 1.0, at.y_m + 1.0));

    s.undo();
    assert_eq!(label_of(&s, &id).at, at);
}

/// A new mark of a labelled camera does not let the camera's label go; removing the lamp
/// lets its label go, and the label stays where it was.
#[test]
fn a_camera_label_survives_a_new_mark_and_a_removed_lamp_lets_go() {
    let mut s = open();
    let id = pin(&mut s, camera("b"), label("Gegenschuss"));

    s.edit_plan(PlanEdit::AddCameraMark {
        camera: "b".into(),
        at: p(17.0, 6.0),
    })
    .unwrap();
    assert_eq!(label_of(&s, &id).bound.as_deref(), Some("camera:b"));

    let id = pin(&mut s, lamp(), label("Spitze"));
    let at = label_of(&s, &id).at;
    s.edit_plan(PlanEdit::Remove { source: lamp() }).unwrap();

    assert_eq!((label_of(&s, &id).bound, label_of(&s, &id).at), (None, at));
}

/// A mark label is bound to the camera's mark at the playhead and follows that mark only; it
/// lets go when the camera's marks change in number.
#[test]
fn a_camera_mark_label_follows_its_mark() {
    let mut s = open();
    s.set_time(0.0);
    let first = pin(&mut s, camera("a"), ObjectChange::LabelMark("Start".into()));
    s.set_time(6.0);
    let last = pin(&mut s, camera("a"), ObjectChange::LabelMark("Ende".into()));
    let (at_first, at_last) = (label_of(&s, &first).at, label_of(&s, &last).at);

    assert_eq!(
        label_of(&s, &first).bound.as_deref(),
        Some("camera-mark:a:0")
    );
    assert_eq!(
        label_of(&s, &last).bound.as_deref(),
        Some("camera-mark:a:1")
    );
    assert!(at_first.x_m > 8.0 && at_first.y_m < 11.0, "{at_first:?}");

    s.edit_plan(PlanEdit::Move {
        source: camera("a"),
        to: p(10.0, 9.0),
    })
    .unwrap();
    assert_eq!(
        label_of(&s, &last).at,
        p(at_last.x_m + 1.0, at_last.y_m + 1.0)
    );
    assert_eq!(label_of(&s, &first).at, at_first);

    s.edit_plan(PlanEdit::AddCameraMark {
        camera: "a".into(),
        at: p(12.0, 8.0),
    })
    .unwrap();
    assert_eq!(label_of(&s, &first).bound, None);
    assert_eq!(label_of(&s, &last).bound, None);
}

/// A lamp's label follows the lamp.
#[test]
fn a_lamp_label_follows_the_lamp() {
    let mut s = open();
    let id = pin(&mut s, lamp(), label("Spitze"));
    let at = label_of(&s, &id).at;

    assert_eq!(label_of(&s, &id).bound.as_deref(), Some("light:led-1"));

    s.edit_plan(PlanEdit::Move {
        source: lamp(),
        to: p(2.0, 12.0),
    })
    .unwrap();

    assert_eq!(label_of(&s, &id).at, p(at.x_m + 1.0, at.y_m + 2.0));
}

/// Labelling is an edit of the notes layer: a locked camera or lamp layer does not refuse it,
/// a locked notes layer does; a mark label needs a camera with a way, the label a text.
#[test]
fn labels_of_cameras_and_lamps_are_on_the_notes_layer() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);
    s.set_lock(Layer::Lights, Lock::Locked);

    s.edit_plan(PlanEdit::SetObject {
        source: camera("a"),
        change: label("A"),
    })
    .unwrap();
    s.edit_plan(PlanEdit::SetObject {
        source: lamp(),
        change: label("Spitze"),
    })
    .unwrap();

    assert!(matches!(
        s.edit_plan(PlanEdit::SetObject {
            source: lamp(),
            change: ObjectChange::LabelMark("Spitze".into()),
        }),
        Err(ServiceError::BadValue {
            field: Field::Source,
            ..
        })
    ));
    assert!(matches!(
        s.edit_plan(PlanEdit::SetObject {
            source: camera("b"),
            change: ObjectChange::LabelMark("Start".into()),
        }),
        Err(ServiceError::BadValue {
            field: Field::Source,
            ..
        })
    ));
    assert!(matches!(
        s.edit_plan(PlanEdit::SetObject {
            source: camera("nope"),
            change: label("Nichts"),
        }),
        Err(ServiceError::Gone)
    ));
    assert!(matches!(
        s.edit_plan(PlanEdit::SetObject {
            source: camera("a"),
            change: ObjectChange::LabelMark(" ".into()),
        }),
        Err(ServiceError::BadValue {
            field: Field::Note,
            ..
        })
    ));

    s.set_lock(Layer::Notes, Lock::Locked);
    assert!(matches!(
        s.edit_plan(PlanEdit::SetObject {
            source: camera("a"),
            change: label("A"),
        }),
        Err(ServiceError::Locked(Layer::Notes))
    ));
}

/// A camera's label goes with its plan: a copy of the plan has its own copy.
#[test]
fn a_camera_label_goes_with_its_plan() {
    let mut s = open();
    let id = pin(&mut s, camera("b"), label("Gegenschuss"));
    let at = label_of(&s, &id).at;
    let first = s.plan().unwrap().id.clone();
    s.copy_plan("B").unwrap();

    s.edit_plan(PlanEdit::Move {
        source: camera("b"),
        to: p(15.0, 4.0),
    })
    .unwrap();
    assert_ne!(label_of(&s, &id).at, at);

    s.select_plan(&first).unwrap();
    assert_eq!(label_of(&s, &id).at, at);
}
