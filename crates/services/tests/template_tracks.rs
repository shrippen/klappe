//! Templates take the ways of set objects along (LH-07, LH-24; owner, 03.12.2026), on the
//! example project: the pillar `saeule-1` of the Sängersaal walks from (6, 4) to (6, 10) and
//! (9, 10), Burgvogt carries it from its first mark. A template holds no objects: a way is
//! placed only where the target's set has an object of that id.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{
    Layer, Lock, PlanEdit, Point, ProjectEdit, ServiceError, Session, Snapping, Source,
    TemplateEdit, Venue,
};

const PILLAR: &str = "saeule-1";

const AT: (f64, f64) = (10.0, 10.0);

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

fn near_cm(a: Point, b: Point) -> bool {
    a.distance_m(b) < 0.02
}

/// The example with the pillar walking, carried by Burgvogt from its first mark.
fn open() -> Session {
    let mut s = Session::open(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"),
    )
    .unwrap();
    s.set_snapping(Snapping::Off);
    s.set_time(0.0);
    for at in [p(6.0, 10.0), p(9.0, 10.0)] {
        s.edit_plan(PlanEdit::AddObjectMark {
            object: PILLAR.into(),
            at,
        })
        .unwrap();
    }
    s.edit_plan(PlanEdit::SetCarrier {
        source: Source::ObjectMark {
            object: PILLAR.into(),
            index: 0,
        },
        figure: Some("burgvogt".into()),
    })
    .unwrap();

    s
}

/// Opens a new scene of the example on the location `location`: an empty plan.
fn new_scene(s: &mut Session, location: &str) {
    s.edit_project(ProjectEdit::AddScene {
        number: "13".into(),
        heading: "INT. SAAL".into(),
        location: Some(location.into()),
    })
    .unwrap();
    let id = s.project().scenes.last().unwrap().id.clone();
    s.select_scene(&id).unwrap();
}

/// Files the plan as `Mit Säule` and puts it on a new plan of the Sängersaal at `AT`.
fn filed_and_placed() -> Session {
    let mut s = open();
    s.save_template("Mit Säule").unwrap();
    new_scene(&mut s, "saengersaal");
    s.apply_template("mit-saeule", p(AT.0, AT.1)).unwrap();

    s
}

/// The middle of the box around the figures' and cameras' marks: the template's insertion
/// point when filed.
fn middle(s: &Session) -> Point {
    let plan = s.plan().unwrap();
    let figures = plan
        .figures
        .iter()
        .flat_map(|f| f.marks.iter().map(|m| m.at));
    let cameras = plan
        .cameras
        .iter()
        .flat_map(|c| c.marks.iter().map(|m| m.at));
    let points: Vec<Point> = figures.chain(cameras).collect();
    let span = |value: fn(&Point) -> f64| {
        let low = points.iter().map(value).fold(f64::MAX, f64::min);
        let high = points.iter().map(value).fold(f64::MIN, f64::max);

        (low + high) / 2.0
    };

    p(span(|q| q.x_m), span(|q| q.y_m))
}

/// The pillar's way is filed around the same insertion point as the figures, at the same
/// times; Burgvogt carries it through his placeholder.
#[test]
fn a_filed_template_holds_the_ways_of_objects() {
    let mut s = open();
    let origin = middle(&s);
    let way = s.plan().unwrap().object_track(PILLAR).unwrap().clone();

    s.save_template("Mit Säule").unwrap();

    let template = &s.project().templates[0];
    assert_eq!(template.object_tracks.len(), 1);
    let filed = &template.object_tracks[0];
    assert_eq!(filed.object, PILLAR);
    assert_eq!(filed.marks.len(), way.marks.len());
    for (f, o) in filed.marks.iter().zip(&way.marks) {
        let back = p(o.at.x_m - origin.x_m, o.at.y_m - origin.y_m);
        assert!(near_cm(f.at, back), "{:?} {back:?}", f.at);
        assert_eq!(f.at_s, o.at_s);
        assert_eq!(f.rotation_deg, o.rotation_deg);
        assert_eq!(f.hold_s, o.hold_s);
    }
    assert_eq!(filed.marks[0].carried_by.as_deref(), Some("Burgvogt"));
    assert_eq!(filed.marks[1].carried_by, None);
}

/// Placed on a plan of the same set, the pillar walks there too, moved with the figures, and
/// the figure bound to Burgvogt's placeholder carries it.
#[test]
fn a_placed_template_moves_an_object_of_the_set() {
    let s = filed_and_placed();

    let template = &s.project().templates[0].object_tracks[0];
    let placed = s.plan().unwrap().object_track(PILLAR).unwrap();
    assert_eq!(placed.marks.len(), template.marks.len());
    for (m, t) in placed.marks.iter().zip(&template.marks) {
        assert!(near_cm(m.at, p(t.at.x_m + AT.0, t.at.y_m + AT.1)));
        assert_eq!(m.at_s, t.at_s);
    }
    assert_eq!(placed.marks[0].carried_by.as_deref(), Some("burgvogt"));
    assert!(s.plan().unwrap().figure("burgvogt").is_some());
}

/// One undo step takes figures, cameras and the way back.
#[test]
fn undo_takes_the_placed_way_back() {
    let mut s = filed_and_placed();

    s.undo();

    let plan = s.plan().unwrap();
    assert!(plan.object_tracks.is_empty());
    assert!(plan.figures.is_empty());
}

/// On another set the pillar is not there: its way is left out, figures and cameras come.
#[test]
fn a_way_without_its_object_is_left_out() {
    let mut s = open();
    s.save_template("Mit Säule").unwrap();
    s.edit_project(ProjectEdit::AddLocation {
        name: "Halle".into(),
        venue: Venue::Indoor,
        width_m: 8.0,
        depth_m: 5.5,
        wall_height_m: 2.6,
        site: None,
    })
    .unwrap();
    let halle = s.project().locations.iter().find(|l| l.name == "Halle");
    let halle = halle.unwrap().id.clone();
    new_scene(&mut s, &halle);

    s.apply_template("mit-saeule", p(4.0, 3.0)).unwrap();

    let plan = s.plan().unwrap();
    assert!(plan.object_tracks.is_empty());
    assert_eq!(plan.figures.len(), 2);
}

/// A way the plan has already stays as it is: placing adds, it changes nothing that is there.
#[test]
fn a_way_on_the_plan_is_kept() {
    let mut s = open();
    s.save_template("Mit Säule").unwrap();
    let before = s.plan().unwrap().object_track(PILLAR).unwrap().clone();

    s.apply_template("mit-saeule", p(AT.0, AT.1)).unwrap();

    let plan = s.plan().unwrap();
    assert_eq!(plan.object_tracks.len(), 1);
    assert_eq!(plan.object_track(PILLAR), Some(&before));
}

/// The set layer locked: a template that would move an object is refused, one that moves none
/// still goes down.
#[test]
fn a_locked_set_refuses_only_a_template_with_ways() {
    let mut s = open();
    s.save_template("Mit Säule").unwrap();
    new_scene(&mut s, "saengersaal");
    s.set_lock(Layer::Set, Lock::Locked);
    let before = s.project().clone();

    let result = s.apply_template("mit-saeule", p(AT.0, AT.1));

    assert!(matches!(result, Err(ServiceError::Locked(Layer::Set))));
    assert_eq!(s.project(), &before);
    assert!(s.apply_template("shot-reverse", p(AT.0, AT.1)).is_ok());
}

/// A template file passed on keeps its ways; the same template is not taken twice.
#[test]
fn an_imported_template_keeps_its_ways() {
    let mut s = open();
    s.save_template("Mit Säule").unwrap();
    let items = s.project().templates.clone();
    let mut other = open();

    other
        .edit_project(ProjectEdit::Template(TemplateEdit::ImportTemplates {
            items: items.clone(),
        }))
        .unwrap();
    other
        .edit_project(ProjectEdit::Template(TemplateEdit::ImportTemplates {
            items: items.clone(),
        }))
        .unwrap();

    assert_eq!(other.project().templates, items);
}
