use super::drawings::arrow_head;
use super::*;
use crate::figure::{GROUP_DOTS, GROUP_DOT_RADIUS_M};
use crate::optics::{frustum, horizontal_fov_deg};
use klappe_model::Note;
use klappe_model::{
    Arrival, Camera, CameraMark, Character, Departure, Drawing, DrawingShape, FigureTrack, Light,
    LightKind, Mark, ObjectShape, Pose, Sensor, SetObject, Shot, ShotSize, Wall,
};

mod camera_aids;
mod detail;
mod drawings;
mod gaze_cross;
mod labels;
mod lengths;
mod props;
mod ways;

fn project() -> Project {
    let mut p = Project::new("Test");
    p.characters = vec![
        Character {
            id: "e".into(),
            name: "Elisabeth".into(),
            short: "E".into(),
            color: FigureColor::Purple,
            group: None,
            size_m: None,
            aliases: Vec::new(),
            profile: Default::default(),
        },
        Character {
            id: "v".into(),
            name: "Burgvogt".into(),
            short: "B".into(),
            color: FigureColor::Blue,
            group: None,
            size_m: None,
            aliases: Vec::new(),
            profile: Default::default(),
        },
    ];
    p
}

fn set() -> SetPlan {
    SetPlan {
        width_m: 20.0,
        depth_m: 13.0,
        walls: vec![Wall::new(Point::new(0.0, 0.0), Point::new(20.0, 0.0), 0.2)],
        ..Default::default()
    }
}

fn mark(at_s: f64, x: f64, y: f64) -> Mark {
    Mark {
        at_s,
        at: Point::new(x, y),
        pose: Pose::Standing,
        hold_s: 0.0,
        via: Vec::new(),
        curve: Default::default(),
        arrival: Arrival::Walk,
        departure: Departure::Stay,
    }
}

/// The grips of `selected` on a plan whose set has no notes.
/// The grips of `selected`, without the gaze cross (its own tests: `gaze_cross`).
fn grips_of(plan: &FloorPlan, selected: &Source) -> Vec<Item> {
    let items = handles(&project(), (&SetPlan::default(), plan), selected, 0.0);

    items
        .into_iter()
        .filter(|i| i.role != Role::GazeLine && !matches!(i.source, Some(Source::Gaze(_))))
        .collect()
}

fn plan() -> FloorPlan {
    let mut p = FloorPlan::new("a", "Plan A");
    p.figures = vec![
        FigureTrack {
            character: "e".into(),
            gaze: Vec::new(),
            marks: vec![mark(0.0, 2.0, 6.0), mark(8.0, 7.0, 6.0)],
        },
        FigureTrack {
            character: "v".into(),
            gaze: Vec::new(),
            marks: vec![mark(0.0, 12.0, 6.0)],
        },
    ];
    p.cameras = vec![Camera {
        id: "a".into(),
        label: "A".into(),
        sensor: Sensor::Super35,
        lens_mm: 35.0,
        aspect: 2.39,
        marks: vec![CameraMark {
            at_s: 0.0,
            at: Point::new(8.0, 12.0),
            facing_deg: -90.0,
            height_m: 1.6,
            tilt_deg: 0.0,
            hold_s: 0.0,
            via: Vec::new(),
            curve: Default::default(),
            rig: Default::default(),
            lens_mm: None,
        }],
        follows: None,
        color: None,
    }];
    p.lights = vec![Light {
        id: "l1".into(),
        label: "L1".into(),
        kind: LightKind::LedPanel,
        at: Point::new(18.0, 2.0),
        facing_deg: 135.0,
        beam_deg: 60.0,
        color_temp_k: 5600.0,
        power_w: 200.0,
    }];
    p
}

fn count(list: &DisplayList, role: Role) -> usize {
    list.items.iter().filter(|i| i.role == role).count()
}

#[test]
fn draws_every_part_of_the_plan() {
    let list = render(&project(), &set(), &plan(), 0.0, &|_| None);

    assert_eq!(count(&list, Role::Wall), 1);
    assert_eq!(count(&list, Role::Light), 1);
    assert_eq!(count(&list, Role::Axis), 1);
    assert_eq!(count(&list, Role::Frustum), 1);
    assert_eq!(
        count(&list, Role::Mark(FigureColor::Purple, Pose::Standing)),
        2
    );
    assert_eq!(count(&list, Role::Figure(FigureColor::Blue)), 2);
}

fn group_list() -> DisplayList {
    let mut p = project();
    p.characters[0].group = Some(12);
    render(&p, &set(), &plan(), 0.0, &|_| None)
}

/// A group is one larger body with three dots, however many people it counts, and its
/// label names the count (LH-23).
#[test]
fn a_group_is_drawn_as_a_group() {
    let list = group_list();
    let purple = |i: &&Item| i.role == Role::Figure(FigureColor::Purple);
    let radii: Vec<f64> = list
        .items
        .iter()
        .filter(purple)
        .filter_map(|i| match i.shape {
            Shape::Circle { radius_m, .. } => Some(radius_m),
            _ => None,
        })
        .collect();
    let label = list
        .items
        .iter()
        .filter(purple)
        .find_map(|i| i.label.clone());

    assert_eq!(radii.len(), 1);
    assert!(radii[0] > FIGURE_RADIUS_M);
    assert_eq!(label.as_deref(), Some("Elisabeth (12)"));
}

/// The dots in a group's body are a role of their own: in the body's colour they vanish.
#[test]
fn group_dots_differ_from_the_body() {
    let list = group_list();
    let dots: Vec<&Item> = list
        .items
        .iter()
        .filter(
            |i| matches!(i.shape, Shape::Circle { radius_m, .. } if radius_m == GROUP_DOT_RADIUS_M),
        )
        .collect();

    assert_eq!(dots.len(), GROUP_DOTS);
    assert!(dots
        .iter()
        .all(|i| i.role != Role::Figure(FigureColor::Purple)));
}

/// A single person keeps the one small circle and the plain name.
#[test]
fn a_single_figure_has_no_dots() {
    let list = render(&project(), &set(), &plan(), 0.0, &|_| None);
    let circles = list
        .items
        .iter()
        .filter(|i| i.role == Role::Figure(FigureColor::Purple))
        .filter(|i| matches!(i.shape, Shape::Circle { .. }))
        .count();
    let label = list.items.iter().find_map(|i| match i.role {
        Role::Figure(FigureColor::Purple) => i.label.clone(),
        _ => None,
    });

    assert_eq!(circles, 1);
    assert_eq!(label.as_deref(), Some("Elisabeth"));
}

/// Every part of the group, dots and rim included, selects the group's one track.
#[test]
fn the_whole_group_is_hit() {
    let list = group_list();
    let centre = Point::new(2.0, 6.0);
    // Beyond a single figure's radius, inside the group's.
    let rim = Point::new(2.0 + 0.5, 6.0);
    let hits = |at: Point| -> Vec<Option<Source>> {
        list.items
            .iter()
            .filter(|i| i.role == Role::Figure(FigureColor::Purple))
            .filter(|i| crate::hit::hit(i, at, 0.0))
            .map(|i| i.source.clone())
            .collect()
    };

    assert!(hits(rim).contains(&Some(Source::Figure("e".into()))));
    assert!(hits(centre)
        .iter()
        .all(|s| *s == Some(Source::Figure("e".into()))));
    assert!(!hits(Point::new(2.0 + 1.5, 6.0)).contains(&Some(Source::Figure("e".into()))));
}

#[test]
fn walls_are_selectable_by_index() {
    let list = render(&project(), &set(), &plan(), 0.0, &|_| None);

    assert_eq!(list.items[0].source, Some(Source::Wall(0)));
}

#[test]
fn figure_moves_with_time() {
    let at = |t: f64| {
        render(&project(), &set(), &plan(), t, &|_| None)
            .items
            .into_iter()
            .find_map(|i| match (i.role, i.shape) {
                (Role::Figure(FigureColor::Purple), Shape::Circle { center, .. }) => Some(center),
                _ => None,
            })
    };

    assert_eq!(at(0.0), Some(Point::new(2.0, 6.0)));
    assert_eq!(at(4.0), Some(Point::new(4.5, 6.0)));
}

/// A note is a card with its wrapped text as label, on top of the figures.
#[test]
fn notes_come_last_with_their_text() {
    let mut room = set();
    room.notes = vec![Note {
        id: "n1".into(),
        at: Point::new(3.0, 4.0),
        text: "Vorhang schließen".into(),
        width_m: 2.4,
        rotation_deg: 0.0,
        bound: None,
    }];

    let list = render(&project(), &room, &plan(), 0.0, &|_| None);

    let last = list.items.last();
    assert_eq!(last.map(|i| i.role), Some(Role::Note));
    assert_eq!(
        last.and_then(|i| i.label.as_deref()),
        Some("Vorhang schließen")
    );
    assert_eq!(
        last.and_then(|i| i.source.clone()),
        Some(Source::Note("n1".into()))
    );
    let corners = match last.map(|i| i.shape.clone()) {
        Some(Shape::Polygon { points }) => points,
        other => panic!("not a card: {other:?}"),
    };
    assert_eq!(corners[0], Point::new(3.0, 4.0));
    assert!(corners[2].x_m > 3.0 && corners[2].y_m > 4.0);
}

/// A turned note's card turns about its top left corner, clockwise on screen.
#[test]
fn a_turned_note_turns_its_card_about_its_corner() {
    let mut room = set();
    room.notes = vec![Note {
        id: "n1".into(),
        at: Point::new(3.0, 4.0),
        text: "Vorhang schließen".into(),
        width_m: 2.4,
        rotation_deg: 90.0,
        bound: None,
    }];

    let list = render(&project(), &room, &plan(), 0.0, &|_| None);
    let corners = match list.items.last().map(|i| i.shape.clone()) {
        Some(Shape::Polygon { points }) => points,
        other => panic!("not a card: {other:?}"),
    };

    assert_eq!(corners[0], Point::new(3.0, 4.0));
    assert!(
        corners[1].distance_m(Point::new(3.0, 6.4)) < 1e-9,
        "{corners:?}"
    );
}

#[test]
fn walls_come_first_figures_last() {
    let list = render(&project(), &set(), &plan(), 0.0, &|_| None);

    assert_eq!(list.items.first().map(|i| i.role), Some(Role::Wall));
    assert!(matches!(
        list.items.last().map(|i| i.role),
        Some(Role::Figure(_))
    ));
}

/// 1000 x 500 px set 12.5 m wide is 6.25 m deep; it is the first, hindmost item.
#[test]
fn background_is_first_and_keeps_its_aspect() {
    let mut room = set();
    room.background = Some(Background {
        file: "bilder/saal.png".into(),
        at: Point::new(1.0, 2.0),
        width_m: 12.5,
        rotation_deg: 30.0,
        opacity: 0.5,
    });

    let list = render(&project(), &room, &plan(), 0.0, &|file| {
        (file == "bilder/saal.png").then_some((1000, 500))
    });

    assert_eq!(
        list.items.first(),
        Some(&Item {
            role: Role::Background,
            shape: Shape::Image {
                file: "bilder/saal.png".into(),
                at: Point::new(1.0, 2.0),
                width_m: 12.5,
                depth_m: 6.25,
                rotation_deg: 30.0,
                opacity: 0.5,
            },
            label: None,
            source: None,
            opacity: 1.0,
        })
    );
    assert_eq!(list.items.get(1).map(|i| i.role), Some(Role::Wall));
}

#[test]
fn background_needs_a_set_entry_and_a_size() {
    let mut room = set();
    let none_set = render(&project(), &room, &plan(), 0.0, &|_| Some((10, 10)));
    room.background = Some(Background {
        file: "bilder/saal.png".into(),
        at: Point::default(),
        width_m: 5.0,
        rotation_deg: 0.0,
        opacity: 1.0,
    });
    let unknown_size = render(&project(), &room, &plan(), 0.0, &|_| None);
    let zero_size = render(&project(), &room, &plan(), 0.0, &|_| Some((0, 10)));

    for list in [none_set, unknown_size, zero_size] {
        assert_eq!(count(&list, Role::Background), 0);
    }
}

/// A 2 m wide, flat object turned by 90° stands upright: corners at y = -1 and y = 1.
#[test]
fn objects_turn_clockwise() {
    let o = SetObject {
        id: "t".into(),
        at: Point::new(0.0, 0.0),
        width_m: 2.0,
        depth_m: 0.0,
        ..object("table", ObjectShape::Rect, 90.0)
    };
    let corners = object_corners(&o);

    assert!((corners[0].x_m).abs() < 1e-9 && (corners[0].y_m + 1.0).abs() < 1e-9);
    assert!((corners[1].x_m).abs() < 1e-9 && (corners[1].y_m - 1.0).abs() < 1e-9);
}

fn object(kind: &str, shape: ObjectShape, rotation_deg: f64) -> SetObject {
    SetObject {
        id: "o1".into(),
        kind: kind.into(),
        label: String::new(),
        at: Point::new(10.0, 5.0),
        width_m: 4.0,
        depth_m: 2.0,
        rotation_deg,
        shape,
        height_m: None,
        base_m: None,
        mirrored: false,
        element: None,
    }
}

/// A 4 by 2 m ellipse at (10, 5): rightmost point (12, 5), lowest (10, 6), every corner
/// on the curve; turned by 90° the long axis stands upright.
#[test]
fn an_ellipse_object_is_inscribed_in_its_box() {
    let corners = object_corners(&object("pillar", ObjectShape::Ellipse, 0.0));

    assert_eq!(corners.len(), ELLIPSE_CORNERS);
    assert!((corners[0].x_m - 12.0).abs() < 1e-9 && (corners[0].y_m - 5.0).abs() < 1e-9);
    let quarter = corners[ELLIPSE_CORNERS / 4];
    assert!((quarter.x_m - 10.0).abs() < 1e-9 && (quarter.y_m - 6.0).abs() < 1e-9);
    for c in &corners {
        let (dx, dy) = ((c.x_m - 10.0) / 2.0, (c.y_m - 5.0) / 1.0);
        assert!((dx * dx + dy * dy - 1.0).abs() < 1e-9);
    }

    let upright = object_corners(&object("pillar", ObjectShape::Ellipse, 90.0));
    assert!((upright[0].x_m - 10.0).abs() < 1e-9 && (upright[0].y_m - 7.0).abs() < 1e-9);
}

/// An object whose kind no library knows (an old project) is a rectangle of its own size.
#[test]
fn an_unknown_kind_is_drawn_as_a_rectangle() {
    let corners = object_corners(&object("zeppelin", ObjectShape::default(), 0.0));

    assert_eq!(corners.len(), 4);
    assert_eq!((corners[0].x_m, corners[0].y_m), (8.0, 4.0));
    assert_eq!((corners[2].x_m, corners[2].y_m), (12.0, 6.0));
}

/// The nose points where the body faces: 90° is down.
#[test]
fn nose_points_where_it_faces() {
    let tip = nose(Point::new(0.0, 0.0), 90.0, 1.0)[1];

    assert!(tip.x_m.abs() < 1e-9);
    assert!((tip.y_m - (1.0 + NOSE_M)).abs() < 1e-9);
}

/// The axis runs through both figures and on by the set's diagonal on each side.
#[test]
fn axis_reaches_across_the_set() {
    let list = render(&project(), &set(), &plan(), 0.0, &|_| None);
    let axis = list.items.iter().find_map(|i| match (i.role, &i.shape) {
        (Role::Axis, Shape::Line { from, to, .. }) => Some((*from, *to)),
        _ => None,
    });
    let diagonal = 20.0_f64.hypot(13.0);

    let (from, to) = axis.unwrap();
    assert!((from.x_m - (2.0 - diagonal)).abs() < 1e-9 && (from.y_m - 6.0).abs() < 1e-9);
    assert!((to.x_m - (12.0 + diagonal)).abs() < 1e-9);
}

fn shot(lens_mm: Option<f64>, from_s: f64, to_s: f64) -> Shot {
    Shot {
        size: ShotSize::Wide,
        lens_mm,
        ..Shot::new("s", "1.1", "a", from_s, to_s)
    }
}

fn frustum_of(plan: &FloorPlan, t_s: f64) -> Vec<Point> {
    render(&project(), &set(), plan, t_s, &|_| None)
        .items
        .into_iter()
        .find_map(|i| match (i.role, i.shape) {
            (Role::Frustum, Shape::Polygon { points }) => Some(points),
            _ => None,
        })
        .unwrap_or_default()
}

/// The shot's own lens wins while it runs; outside it the camera's lens applies.
#[test]
fn frustum_follows_the_shots_lens() {
    let mut p = plan();
    p.shots = vec![shot(Some(40.0), 0.0, 4.0)];
    let fov = |lens_mm: f64| horizontal_fov_deg(Sensor::Super35, lens_mm);
    let expect = |lens_mm: f64| {
        frustum(
            Point::new(8.0, 12.0),
            -90.0,
            fov(lens_mm),
            20.0_f64.hypot(13.0),
        )
    };

    let during = frustum_of(&p, 2.0);
    let after = frustum_of(&p, 5.0);

    assert!(
        (during[1].x_m - expect(40.0)[1].x_m).abs() < 1e-6,
        "{during:?}"
    );
    assert!(
        (after[1].x_m - expect(35.0)[1].x_m).abs() < 1e-6,
        "{after:?}"
    );
}

/// A lens a mark states reaches the frustum; a shot's lens does not count then (LH-33).
#[test]
fn frustum_follows_the_lens_of_the_marks() {
    let mut by_mark = plan();
    by_mark.cameras[0].marks[0].lens_mm = Some(70.0);
    by_mark.shots = vec![shot(Some(40.0), 0.0, 4.0)];
    let mut by_shot = plan();
    by_shot.shots = vec![shot(Some(70.0), 0.0, 4.0)];

    assert_eq!(frustum_of(&by_mark, 2.0), frustum_of(&by_shot, 2.0));
}

#[test]
fn unknown_character_is_skipped() {
    let mut p = plan();
    p.figures[0].character = "nobody".into();

    let list = render(&project(), &set(), &p, 0.0, &|_| None);

    assert_eq!(
        count(&list, Role::Mark(FigureColor::Purple, Pose::Standing)),
        0
    );
}
