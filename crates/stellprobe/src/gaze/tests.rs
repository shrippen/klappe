use super::*;
use klappe_model::{
    Arrival, Camera, CameraMark, Curve, Departure, Mark, ObjectMark, ObjectShape, ObjectTrack,
    Pose, Sensor, SetObject,
};

const NEAR_DEG: f64 = 1e-6;

fn mark(at_s: f64, hold_s: f64, x_m: f64, y_m: f64) -> Mark {
    Mark {
        at_s,
        at: Point::new(x_m, y_m),
        pose: Pose::Standing,
        hold_s,
        via: Vec::new(),
        curve: Curve::default(),
        arrival: Arrival::Walk,
        departure: Departure::Stay,
    }
}

fn point(at_s: f64, x_m: f64, y_m: f64) -> Gaze {
    Gaze {
        turned: false,
        at_s,
        target: GazeTarget::Point {
            at: Point::new(x_m, y_m),
        },
    }
}

fn aimed(at_s: f64, target: GazeTarget) -> Gaze {
    Gaze {
        turned: false,
        at_s,
        target,
    }
}

fn figure(id: &str, marks: Vec<Mark>, gaze: Vec<Gaze>) -> FigureTrack {
    FigureTrack {
        character: id.into(),
        gaze,
        marks,
    }
}

fn plan_of(figures: Vec<FigureTrack>) -> FloorPlan {
    let mut plan = FloorPlan::new("a", "Plan A");
    plan.figures = figures;

    plan
}

/// The facing of the first figure of `plan` at `t_s`.
fn facing(set: &SetPlan, plan: &FloorPlan, t_s: f64) -> f64 {
    figure_placed(set, plan, &plan.figures[0], t_s)
        .unwrap()
        .facing_deg
}

fn is(got: f64, want: f64) {
    assert!((got - want).abs() < NEAR_DEG, "{got} vs {want}");
}

/// Stands at the origin; looks at a point to the south (y runs down: 90°).
#[test]
fn a_figure_faces_its_point() {
    let plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0)],
        vec![point(0.0, 0.0, 5.0)],
    )]);

    is(facing(&SetPlan::default(), &plan, 3.0), 90.0);
}

/// Gaze 1 (0°) holds until 0.5 s before gaze 2 (90°), turns for those 0.5 s, and has arrived
/// at gaze 2's time.
#[test]
fn the_gaze_switches_in_the_last_half_second() {
    let plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0)],
        vec![point(0.0, 10.0, 0.0), point(10.0, 0.0, 10.0)],
    )]);
    let set = SetPlan::default();

    is(facing(&set, &plan, 5.0), 0.0);
    is(facing(&set, &plan, 9.5), 0.0);
    is(facing(&set, &plan, 9.75), 45.0);
    is(facing(&set, &plan, 10.0), 90.0);
    is(facing(&set, &plan, 20.0), 90.0);
}

/// Two gazes 0.2 s apart: the turn takes those 0.2 s, from the earlier one.
#[test]
fn close_gazes_switch_from_the_earlier_time() {
    let plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0)],
        vec![point(1.0, 10.0, 0.0), point(1.2, 0.0, 10.0)],
    )]);
    let set = SetPlan::default();

    is(facing(&set, &plan, 1.0), 0.0);
    is(facing(&set, &plan, 1.1), 45.0);
    is(facing(&set, &plan, 1.2), 90.0);
}

/// The short way round: 350° to 10° passes 0°.
#[test]
fn the_switch_turns_the_short_way() {
    let ahead = |deg: f64| {
        let (sin, cos) = deg.to_radians().sin_cos();
        (10.0 * cos, 10.0 * sin)
    };
    let (a, b) = (ahead(350.0), ahead(10.0));
    let plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0)],
        vec![point(0.0, a.0, a.1), point(5.0, b.0, b.1)],
    )]);

    is(facing(&SetPlan::default(), &plan, 4.75), 0.0);
}

/// Before the first gaze the first holds.
#[test]
fn the_first_gaze_holds_before_it() {
    let plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0)],
        vec![point(5.0, 0.0, 10.0)],
    )]);

    is(facing(&SetPlan::default(), &plan, 1.0), 90.0);
}

/// A target that is a figure follows its walk: `b` goes from (10, 0) to (10, 10) over 10 s.
#[test]
fn a_figure_target_is_followed() {
    let plan = plan_of(vec![
        figure(
            "a",
            vec![mark(0.0, 0.0, 0.0, 0.0)],
            vec![aimed(0.0, GazeTarget::Figure { id: "b".into() })],
        ),
        figure(
            "b",
            vec![mark(0.0, 0.0, 10.0, 0.0), mark(10.0, 0.0, 10.0, 10.0)],
            Vec::new(),
        ),
    ]);
    let set = SetPlan::default();

    is(facing(&set, &plan, 0.0), 0.0);
    is(facing(&set, &plan, 5.0), 5.0_f64.atan2(10.0).to_degrees());
    is(facing(&set, &plan, 10.0), 45.0);
}

/// A target the plan lacks, one that is not in the scene, and one at the figure's own place
/// leave the facing of a walker as it is without a gaze: south here.
#[test]
fn a_missing_target_falls_back_to_the_walk() {
    let walk = || vec![mark(0.0, 0.0, 0.0, 0.0), mark(10.0, 0.0, 0.0, 10.0)];
    let targets = [
        GazeTarget::Figure {
            id: "nobody".into(),
        },
        GazeTarget::Camera {
            id: "nobody".into(),
        },
        GazeTarget::Object {
            id: "nobody".into(),
        },
        GazeTarget::Figure { id: "b".into() },
        GazeTarget::Figure { id: "a".into() },
    ];

    for target in targets {
        // `b` appears only at 20 s: not in the scene at 5 s.
        let mut late = mark(20.0, 0.0, 5.0, 5.0);
        late.arrival = Arrival::Appear;
        let plan = plan_of(vec![
            figure("a", walk(), vec![aimed(0.0, target.clone())]),
            figure("b", vec![late], Vec::new()),
        ]);

        is(facing(&SetPlan::default(), &plan, 5.0), 90.0);
    }
}

/// Without a gaze: the walk's direction; standing, where it came from; never walked, to the
/// next mark; alone, 0°.
#[test]
fn without_a_gaze_it_faces_its_way() {
    let set = SetPlan::default();
    let walker = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0), mark(10.0, 0.0, 0.0, 10.0)],
        Vec::new(),
    )]);
    is(facing(&set, &walker, 5.0), 90.0);
    is(facing(&set, &walker, 30.0), 90.0);

    let waiting = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 10.0, 0.0, 0.0), mark(20.0, 0.0, 10.0, 0.0)],
        Vec::new(),
    )]);
    is(facing(&set, &waiting, 2.0), 0.0);

    let alone = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 3.0, 3.0)],
        Vec::new(),
    )]);
    is(facing(&set, &alone, 2.0), 0.0);

    let back = plan_of(vec![figure(
        "a",
        vec![
            mark(0.0, 0.0, 0.0, 0.0),
            mark(10.0, 5.0, -10.0, 0.0),
            mark(20.0, 0.0, -10.0, 5.0),
        ],
        Vec::new(),
    )]);
    is(facing(&set, &back, 12.0), 180.0);
    is(facing(&set, &back, 18.0), 90.0);
}

/// A camera is looked at where it is.
#[test]
fn a_camera_target_is_its_place() {
    let camera = Camera {
        id: "k".into(),
        label: "K".into(),
        sensor: Sensor::Super35,
        lens_mm: 35.0,
        aspect: 2.39,
        marks: vec![CameraMark {
            at_s: 0.0,
            at: Point::new(0.0, -10.0),
            facing_deg: 0.0,
            height_m: 1.6,
            tilt_deg: 0.0,
            hold_s: 0.0,
            via: Vec::new(),
            curve: Curve::default(),
            rig: Default::default(),
            lens_mm: None,
        }],
        follows: None,
        color: None,
    };
    let mut plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0)],
        vec![aimed(0.0, GazeTarget::Camera { id: "k".into() })],
    )]);
    plan.cameras = vec![camera];

    is(facing(&SetPlan::default(), &plan, 0.0), 270.0);
}

fn table(at: Point) -> SetObject {
    SetObject {
        id: "t".into(),
        kind: "table".into(),
        label: "Tisch".into(),
        at,
        width_m: 1.0,
        depth_m: 1.0,
        rotation_deg: 0.0,
        shape: ObjectShape::Rect,
        height_m: Some(0.8),
        base_m: None,
        mirrored: false,
        element: None,
    }
}

/// An object without a track is looked at where the set puts it.
#[test]
fn an_object_target_is_where_the_set_has_it() {
    let set = SetPlan {
        objects: vec![table(Point::new(0.0, 7.0))],
        ..Default::default()
    };
    let plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0)],
        vec![aimed(0.0, GazeTarget::Object { id: "t".into() })],
    )]);

    is(facing(&set, &plan, 0.0), 90.0);
}

/// A figure looks at an object it carries; that does not ask the figure's gaze again, and the
/// object is where the offset puts it: (3, -3) from the figure.
#[test]
fn looking_at_a_carried_object_ends() {
    let mut plan = plan_of(vec![figure(
        "a",
        vec![mark(0.0, 0.0, 0.0, 0.0), mark(8.0, 0.0, 4.0, 0.0)],
        vec![aimed(0.0, GazeTarget::Object { id: "t".into() })],
    )]);
    plan.object_tracks = vec![ObjectTrack {
        object: "t".into(),
        marks: vec![ObjectMark {
            at_s: 0.0,
            at: Point::new(3.0, -3.0),
            rotation_deg: 0.0,
            hold_s: 0.0,
            carried_by: Some("a".into()),
        }],
    }];
    let set = SetPlan {
        objects: vec![table(Point::new(3.0, -3.0))],
        ..Default::default()
    };

    is(facing(&set, &plan, 0.0), 315.0);
    // Walking east it faces as at the start: the offset does not turn, the table stays
    // 3 m ahead and 3 m to the left.
    is(facing(&set, &plan, 4.0), 315.0);
    assert!(figure_placed(&set, &plan, &plan.figures[0], 4.0).is_some());
}

fn carried(object: &str, by: &str, x_m: f64, y_m: f64) -> ObjectTrack {
    ObjectTrack {
        object: object.into(),
        marks: vec![ObjectMark {
            at_s: 0.0,
            at: Point::new(x_m, y_m),
            rotation_deg: 0.0,
            hold_s: 0.0,
            carried_by: Some(by.into()),
        }],
    }
}

/// An object another figure carries is where that figure's gaze puts it: "b" turns from 0° to
/// 90° at 10 s and takes the object, 3 m ahead of it at the start, round with it.
#[test]
fn another_carrier_turns_the_object_with_its_gaze() {
    let mut plan = plan_of(vec![
        figure(
            "a",
            vec![mark(0.0, 0.0, 10.0, 10.0)],
            vec![aimed(0.0, GazeTarget::Object { id: "t".into() })],
        ),
        figure(
            "b",
            vec![mark(0.0, 0.0, 0.0, 0.0)],
            vec![point(0.0, 10.0, 0.0), point(10.0, 0.0, 10.0)],
        ),
    ]);
    plan.object_tracks = vec![carried("t", "b", 3.0, 0.0)];
    let set = SetPlan::default();

    // b turns clockwise by 90°: the object goes from (3, 0) to (0, 3).
    is(
        facing(&set, &plan, 12.0),
        normalize_deg(Point::new(10.0, 10.0).bearing_deg(Point::new(0.0, 3.0))),
    );
}

/// A looks at an object B carries and B at one A carries: each asks the other once, and it ends.
#[test]
fn carriers_looking_at_each_others_objects_end() {
    let mut plan = plan_of(vec![
        figure(
            "a",
            vec![mark(0.0, 0.0, 0.0, 0.0)],
            vec![aimed(0.0, GazeTarget::Object { id: "t".into() })],
        ),
        figure(
            "b",
            vec![mark(0.0, 0.0, 10.0, 0.0)],
            vec![aimed(0.0, GazeTarget::Object { id: "u".into() })],
        ),
    ]);
    plan.object_tracks = vec![carried("t", "b", 12.0, 0.0), carried("u", "a", 0.0, 4.0)];
    let set = SetPlan::default();

    assert!(figure_placed(&set, &plan, &plan.figures[0], 3.0).is_some());
    assert!(figure_placed(&set, &plan, &plan.figures[1], 3.0).is_some());
}
