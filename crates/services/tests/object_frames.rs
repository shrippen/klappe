//! Review of #214, round 2: the way of an object in its own frame, free-form points of a
//! moving object, and a scene that changes its location.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{
    ObjectGrip, PlanEdit, Point, ProjectEdit, Role, Session, Shape, Snapping, Source,
};

fn open() -> Session {
    Session::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"))
        .unwrap()
}

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

fn near(a: Point, b: Point) -> bool {
    a.distance_m(b) < 1e-6
}

fn body(s: &Session, id: &str) -> Vec<Point> {
    let list = s.display_list();
    let item = list
        .items
        .iter()
        .find(|i| i.role == Role::Object && i.source == Some(Source::Object(id.into())))
        .unwrap();
    match &item.shape {
        Shape::Polygon { points } => points.clone(),
        _ => Vec::new(),
    }
}

fn new_object(s: &mut Session, scene: &str, at: Point) -> String {
    s.edit_plan(PlanEdit::AddObject {
        kind: "table".into(),
        at,
    })
    .unwrap();

    let location = s.project().scene(scene).unwrap().plans[0].location.clone();

    s.project()
        .location(&location)
        .unwrap()
        .set
        .objects
        .last()
        .unwrap()
        .id
        .clone()
}

/// A pillar that walks from (6, 4) at 0° to (16, 4) turned 90°: a width grip dragged by 1 m
/// at the last mark moves the middle by 0.5 m along the object's own x; each mark takes that
/// shift in its own frame, so the first moves along x, the turned one along y.
#[test]
fn a_resize_shifts_each_mark_in_the_frame_of_the_object() {
    let mut s = open();
    s.set_snapping(Snapping::Off);
    let id = "saeule-1";
    s.edit_plan(PlanEdit::AddObjectMark {
        object: id.into(),
        at: p(16.0, 4.0),
    })
    .unwrap();
    s.edit_plan(PlanEdit::Turn {
        source: Source::ObjectMark {
            object: id.into(),
            index: 1,
        },
        facing_deg: 90.0,
    })
    .unwrap();
    s.set_time(20.0);
    let grip = Source::ObjectGrip {
        object: id.into(),
        grip: ObjectGrip::Width,
    };
    let at = s
        .display_list_for(Some(&Source::Object(id.into())))
        .items
        .iter()
        .find(|i| i.source == Some(grip.clone()))
        .and_then(|i| match &i.shape {
            Shape::Circle { center, .. } => Some(*center),
            _ => None,
        })
        .unwrap();

    s.edit_plan(PlanEdit::Move {
        source: grip,
        to: p(at.x_m, at.y_m + 1.0),
    })
    .unwrap();

    let marks = &s.plan().unwrap().object_track(id).unwrap().marks;
    assert!(near(marks[0].at, p(6.5, 4.0)), "{:?}", marks[0].at);
    assert!(near(marks[1].at, p(16.0, 4.5)), "{:?}", marks[1].at);
}

/// Taking a point out of a free form that has walked: the other points stay where they are
/// drawn.
#[test]
fn removing_a_form_point_of_a_moving_object_keeps_the_others() {
    let mut s = open();
    s.edit_plan(PlanEdit::AddShape {
        points: vec![p(2.0, 2.0), p(4.0, 2.0), p(4.0, 3.0), p(2.0, 5.0 / 3.0)],
    })
    .unwrap();
    let id = s.project().locations[0]
        .set
        .objects
        .last()
        .unwrap()
        .id
        .clone();
    s.edit_plan(PlanEdit::AddObjectMark {
        object: id.clone(),
        at: p(8.0, 2.5),
    })
    .unwrap();
    s.set_time(30.0);
    let before = body(&s, &id);

    s.edit_plan(PlanEdit::Remove {
        source: Source::ObjectGrip {
            object: id.clone(),
            grip: ObjectGrip::Point(2),
        },
    })
    .unwrap();

    let after = body(&s, &id);
    assert_eq!(after.len(), 3);
    for point in &after {
        assert!(
            before.iter().any(|b| near(*b, *point)),
            "{point:?} {before:?}"
        );
    }
}

/// A scene that gets another shooting location keeps its plans on the set they are drawn on,
/// so its object ways stay bound to that set's objects (DB-51); undo restores the scene.
#[test]
fn changing_the_location_of_a_scene_keeps_its_object_ways() {
    let mut s = open();
    let id = new_object(&mut s, "m4djbtj6", p(3.0, 3.0));
    s.edit_plan(PlanEdit::AddObjectMark {
        object: id.clone(),
        at: p(5.0, 3.0),
    })
    .unwrap();
    s.edit_project(ProjectEdit::AddLocation {
        name: "Halle".into(),
        venue: klappe_services::Venue::Indoor,
        width_m: 8.0,
        depth_m: 5.5,
        wall_height_m: 2.6,
        site: None,
    })
    .unwrap();
    let halle = s
        .project()
        .locations
        .iter()
        .find(|l| l.name == "Halle")
        .unwrap()
        .id
        .clone();
    s.edit_project(ProjectEdit::AddScene {
        number: "99".into(),
        heading: "x".into(),
        location: Some(halle.clone()),
    })
    .unwrap();
    let other = s
        .project()
        .scenes
        .iter()
        .find(|c| c.number == "99")
        .unwrap()
        .id
        .clone();
    s.select_scene(&other).unwrap();
    assert_eq!(new_object(&mut s, &other, p(1.0, 1.0)), id);
    s.select_scene("m4djbtj6").unwrap();
    let number = s.project().scene("m4djbtj6").unwrap().number.clone();

    s.edit_project(ProjectEdit::EditScene {
        id: "m4djbtj6".into(),
        number,
        heading: "x".into(),
        location: Some(halle),
        sun: None,
    })
    .unwrap();

    assert_eq!(s.plan().unwrap().object_tracks.len(), 1);
    assert_eq!(s.plan().unwrap().location, "saengersaal");
    s.undo();
    assert_eq!(s.project().scene("m4djbtj6").unwrap().location, None);
    assert_eq!(s.plan().unwrap().object_tracks.len(), 1);
}

/// A copy of an object that has walked lands where the object is shown, plus the offset, and
/// turned as it is shown.
#[test]
fn a_copy_of_a_moving_object_starts_where_it_is_shown() {
    let mut s = open();
    s.edit_plan(PlanEdit::AddObjectMark {
        object: "saeule-1".into(),
        at: p(16.0, 4.0),
    })
    .unwrap();
    s.set_time(100.0);
    let count = s.project().locations[0].set.objects.len();

    s.edit_plan(PlanEdit::Duplicate {
        sources: vec![Source::Object("saeule-1".into())],
        dx_m: 0.5,
        dy_m: 0.5,
    })
    .unwrap();

    let objects = &s.project().locations[0].set.objects;
    assert_eq!(objects.len(), count + 1);
    let copy = objects.last().unwrap();
    assert!(near(copy.at, p(16.5, 4.5)), "{:?}", copy.at);
}
