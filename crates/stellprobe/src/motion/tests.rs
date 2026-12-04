use super::*;
use klappe_model::Pose;

fn mark(at_s: f64, x: f64, hold_s: f64) -> Mark {
    Mark {
        at_s,
        at: Point::new(x, 0.0),
        pose: Pose::Standing,
        hold_s,
        via: Vec::new(),
        curve: Default::default(),
        arrival: Arrival::Walk,
        departure: Departure::Stay,
    }
}

fn track(marks: Vec<Mark>) -> FigureTrack {
    FigureTrack {
        character: "e".into(),
        gaze: Vec::new(),
        marks,
    }
}

fn aimed(at_s: f64, hold_s: f64, height_m: f64, tilt_deg: f64) -> CameraMark {
    CameraMark {
        at_s,
        at: Point::new(0.0, 0.0),
        facing_deg: 0.0,
        height_m,
        tilt_deg,
        hold_s,
        via: Vec::new(),
        curve: Default::default(),
        rig: Default::default(),
        lens_mm: None,
    }
}

/// Height and tilt wait out the pause, then run to the next mark; they hold outside.
#[test]
fn height_and_tilt_run_between_marks() {
    let camera = Camera {
        id: "a".into(),
        label: "A".into(),
        sensor: klappe_model::Sensor::Super35,
        lens_mm: 35.0,
        aspect: 2.39,
        marks: vec![aimed(2.0, 2.0, 1.0, 0.0), aimed(10.0, 0.0, 3.0, -20.0)],
        follows: None,
        color: None,
    };

    assert_eq!(aim_at(&camera, 0.0), Some((1.0, 0.0)));
    assert_eq!(aim_at(&camera, 4.0), Some((1.0, 0.0)));
    assert_eq!(aim_at(&camera, 7.0), Some((2.0, -10.0)));
    assert_eq!(aim_at(&camera, 10.0), Some((3.0, -20.0)));
    assert_eq!(aim_at(&camera, 99.0), Some((3.0, -20.0)));
    assert_eq!(
        aim_at(
            &Camera {
                marks: vec![],
                ..camera
            },
            1.0
        ),
        None
    );
}

#[test]
fn before_between_and_after_marks() {
    let t = track(vec![mark(0.0, 0.0, 0.0), mark(10.0, 10.0, 0.0)]);

    assert_eq!(figure_at(&t, -1.0).map(|p| p.at.x_m), Some(0.0));
    assert_eq!(figure_at(&t, 5.0).map(|p| p.at.x_m), Some(5.0));
    assert_eq!(figure_at(&t, 20.0).map(|p| p.at.x_m), Some(10.0));
}

#[test]
fn hold_waits_then_walks() {
    let t = track(vec![mark(0.0, 0.0, 4.0), mark(10.0, 6.0, 0.0)]);

    assert_eq!(figure_at(&t, 4.0).map(|p| p.at.x_m), Some(0.0));
    assert_eq!(figure_at(&t, 7.0).map(|p| p.at.x_m), Some(3.0));
}

/// Hand-worked: leg (17, 9.5)-(12, 6.5) with `via` (14.5, 4) becomes (17, 9.5)-(11, 7).
#[test]
fn the_bend_follows_a_moved_end() {
    let (a, b) = (Point::new(17.0, 9.5), Point::new(12.0, 6.5));
    let moved = Point::new(11.0, 7.0);
    let via = bend_follow(Point::new(14.5, 4.0), (a, b), (a, moved));

    assert!((via.x_m - (14.0 - 11.0 / 17.0)).abs() < 1e-9, "{via:?}");
    assert!((via.y_m - (8.25 - 75.0 / 17.0)).abs() < 1e-9, "{via:?}");
}

#[test]
fn the_bend_follows_a_turned_leg() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(4.0, 0.0));
    let via = bend_follow(Point::new(2.0, 3.0), (a, b), (a, Point::new(0.0, 4.0)));

    assert!(via.distance_m(Point::new(-3.0, 2.0)) < 1e-9, "{via:?}");
}

#[test]
fn a_leg_without_length_moves_the_bend_with_its_middle() {
    let a = Point::new(1.0, 1.0);
    let via = bend_follow(Point::new(2.0, 1.0), (a, a), (a, Point::new(3.0, 1.0)));

    assert!(via.distance_m(Point::new(3.0, 1.0)) < 1e-9, "{via:?}");
}

#[test]
fn no_marks_no_place() {
    assert_eq!(figure_at(&track(vec![]), 1.0), None);
}

#[test]
fn turns_the_short_way() {
    assert!((turn(350.0, 10.0, 0.5) - 0.0).abs() < 1e-9);
    assert!((turn(10.0, 350.0, 0.5) - 0.0).abs() < 1e-9);
    assert!((turn(0.0, 90.0, 0.5) - 45.0).abs() < 1e-9);
}

fn curved(at_s: f64, at: Point, via: &[Point]) -> Mark {
    Mark {
        at,
        via: via.to_vec(),
        ..mark(at_s, 0.0, 0.0)
    }
}

/// An arch from (0, 0) to (10, 0) over one bend at its top, (5, 4).
fn arch() -> Mark {
    curved(8.0, Point::new(10.0, 0.0), &[Point::new(5.0, 4.0)])
}

/// The middle of the time is the middle of the length (the top of this symmetric arch),
/// and equal times cover equal lengths: the steps between samples every 0.1 s are as long
/// as each other, which steps of the curve parameter would not be.
#[test]
fn a_curve_is_walked_at_even_pace() {
    let t = track(vec![mark(0.0, 0.0, 0.0), arch()]);
    let at = |t_s: f64| figure_at(&t, t_s).unwrap().at;

    assert!(
        at(4.0).distance_m(Point::new(5.0, 4.0)) < 0.05,
        "{:?}",
        at(4.0)
    );

    let steps_m: Vec<f64> = (0..80)
        .map(|i| at(f64::from(i) * 0.1).distance_m(at(f64::from(i + 1) * 0.1)))
        .collect();
    let mean_m = steps_m.iter().sum::<f64>() / steps_m.len() as f64;
    for step_m in &steps_m {
        assert!(
            (step_m - mean_m).abs() < 0.01 * mean_m,
            "{step_m} vs {mean_m}"
        );
    }
}

/// Bends on a line, the first twice as far from the start as from the end: the spline
/// runs fast and slow in its parameter, the figure is where the length says. Half the time
/// is half the 10 m, x = 5, whichever the parameter does.
#[test]
fn even_pace_holds_with_uneven_bends() {
    let via = [Point::new(2.0, 0.0), Point::new(9.0, 0.0)];
    let t = track(vec![
        mark(0.0, 0.0, 0.0),
        curved(10.0, Point::new(10.0, 0.0), &via),
    ]);

    for second in 0..=10 {
        let x_m = figure_at(&t, f64::from(second)).unwrap().at.x_m;
        assert!((x_m - f64::from(second)).abs() < 0.01, "{second}: {x_m}");
    }
}

/// No `via`: the leg stays straight, with the same numbers as before curves existed.
#[test]
fn without_via_the_leg_is_straight() {
    let t = track(vec![mark(0.0, 0.0, 0.0), mark(10.0, 10.0, 0.0)]);

    assert_eq!(figure_at(&t, 2.5).map(|p| p.at), Some(Point::new(2.5, 0.0)));
}

/// Ends of a curve are the marks, before and after it.
#[test]
fn a_curve_ends_at_its_marks() {
    let t = track(vec![mark(0.0, 0.0, 0.0), arch()]);

    assert_eq!(figure_at(&t, 0.0).map(|p| p.at), Some(Point::new(0.0, 0.0)));
    assert_eq!(
        figure_at(&t, 8.0).map(|p| p.at),
        Some(Point::new(10.0, 0.0))
    );
}

/// The first mark has nothing to come from: its `via` is not used.
#[test]
fn via_on_the_first_mark_is_ignored() {
    let mut first = mark(0.0, 0.0, 0.0);
    first.via = vec![Point::new(0.0, 9.0)];
    let t = track(vec![first, mark(10.0, 10.0, 0.0)]);

    assert_eq!(figure_at(&t, 5.0).map(|p| p.at), Some(Point::new(5.0, 0.0)));
    assert_eq!(
        path([(
            Point::new(0.0, 0.0),
            &[Point::new(0.0, 9.0)][..],
            Curve::Smooth
        )])
        .len(),
        1
    );
}

/// The drawn way passes every bend, at the point where one piece ends and the next starts.
#[test]
fn a_drawn_path_passes_its_bends() {
    let a = Point::new(0.0, 0.0);
    let b = Point::new(10.0, 0.0);
    let bends = [Point::new(3.0, 4.0), Point::new(7.0, -4.0)];
    let straight = path([(a, &[][..], Curve::Smooth), (b, &[][..], Curve::Smooth)]);
    let bent = path([(a, &[][..], Curve::Smooth), (b, &bends[..], Curve::Smooth)]);

    assert_eq!(straight, vec![a, b]);
    assert_eq!(bent.len(), 3 * CURVE_SEGMENTS + 1);
    assert_eq!(bent.first(), Some(&a));
    assert_eq!(bent.last(), Some(&b));
    assert_eq!(bent[CURVE_SEGMENTS], bends[0]);
    assert_eq!(bent[2 * CURVE_SEGMENTS], bends[1]);
}

/// Hand-worked: over (0, 0), (5, 4), (10, 0) the first piece has the neighbours (0, 0) and
/// (10, 0); at its middle x is (2.5 + 2.5 - 0.625) / 2 = 2.1875 and y (2 + 4 - 1.5) / 2
/// = 2.25. The second piece mirrors it.
#[test]
fn grips_sit_in_the_middle_of_each_piece() {
    let a = Point::new(0.0, 0.0);
    let b = Point::new(10.0, 0.0);

    assert_eq!(
        bend_grips(a, (&[], Curve::Smooth), b),
        vec![Point::new(5.0, 0.0)]
    );

    let grips = bend_grips(a, (&[Point::new(5.0, 4.0)], Curve::Smooth), b);
    assert_eq!(grips.len(), 2);
    assert!((grips[0].x_m - 2.1875).abs() < 1e-9, "{grips:?}");
    assert!((grips[0].y_m - 2.25).abs() < 1e-9, "{grips:?}");
    assert!((grips[1].x_m - 7.8125).abs() < 1e-9, "{grips:?}");
    assert!((grips[1].y_m - 2.25).abs() < 1e-9, "{grips:?}");
}

/// A way over a bend on its line is as long as the line; over one off it, a smooth curve
/// is longer than the two straight legs to the bend, but not by much.
#[test]
fn a_way_is_as_long_as_its_curve() {
    let a = Point::new(0.0, 0.0);
    let b = Point::new(10.0, 0.0);

    assert_eq!(way_length_m(a, (&[], Curve::Smooth), b), 10.0);

    let on_line_m = way_length_m(a, (&[Point::new(5.0, 0.0)], Curve::Smooth), b);
    assert!((on_line_m - 10.0).abs() < 1e-6, "{on_line_m}");

    let bend = Point::new(5.0, 4.0);
    let legs_m = a.distance_m(bend) + bend.distance_m(b);
    let curved_m = way_length_m(a, (&[bend], Curve::Smooth), b);
    assert!(curved_m > legs_m && curved_m < 1.1 * legs_m, "{curved_m}");
}

fn appearing(at_s: f64, x: f64) -> Mark {
    Mark {
        arrival: Arrival::Appear,
        ..mark(at_s, x, 0.0)
    }
}

fn leaving(at_s: f64, x: f64, hold_s: f64) -> Mark {
    Mark {
        departure: Departure::Leave,
        ..mark(at_s, x, hold_s)
    }
}

fn x_at(t: &FigureTrack, t_s: f64) -> Option<f64> {
    figure_at(t, t_s).map(|p| p.at.x_m)
}

/// A first mark that appears: nobody there before it, there from its time on.
#[test]
fn a_first_mark_that_appears_is_not_there_before() {
    let t = track(vec![appearing(4.0, 2.0), mark(10.0, 8.0, 0.0)]);

    assert_eq!(x_at(&t, 0.0), None);
    assert_eq!(x_at(&t, 3.9), None);
    assert_eq!(x_at(&t, 4.0), Some(2.0));
    assert_eq!(x_at(&t, 7.0), Some(5.0));
}

/// Leaving at a mark: there during the pause, gone after it, also after the last mark.
#[test]
fn a_figure_that_leaves_is_gone_after_the_pause() {
    let t = track(vec![mark(0.0, 0.0, 0.0), leaving(10.0, 10.0, 2.0)]);

    assert_eq!(x_at(&t, 5.0), Some(5.0));
    assert_eq!(x_at(&t, 11.0), Some(10.0));
    assert_eq!(x_at(&t, 12.0), Some(10.0));
    assert_eq!(x_at(&t, 12.6), None);
    assert_eq!(x_at(&t, 99.0), None);
}

/// Leave at mark 2, appear at mark 3: nothing between the pause and mark 3, instead of
/// a walk across.
#[test]
fn a_figure_comes_back_where_it_appears() {
    let t = track(vec![
        mark(0.0, 0.0, 0.0),
        leaving(4.0, 4.0, 1.0),
        appearing(10.0, 9.0),
        mark(14.0, 11.0, 0.0),
    ]);

    assert_eq!(x_at(&t, 5.0), Some(4.0));
    assert_eq!(x_at(&t, 7.0), None);
    assert_eq!(x_at(&t, 9.9), None);
    assert_eq!(x_at(&t, 10.0), Some(9.0));
    assert_eq!(x_at(&t, 12.0), Some(10.0));
}

/// An appearing mark after a staying one: the figure waits out its pause, then is gone
/// until the new mark, which it does not walk to.
#[test]
fn an_appearing_mark_is_not_walked_to() {
    let t = track(vec![mark(0.0, 0.0, 1.0), appearing(10.0, 9.0)]);

    assert_eq!(x_at(&t, 1.0), Some(0.0));
    assert_eq!(x_at(&t, 5.0), None);
    assert_eq!(x_at(&t, 10.0), Some(9.0));
    assert_eq!(x_at(&t, 50.0), Some(9.0));
}

/// Gone stays gone over marks that only walk, until one appears.
#[test]
fn gone_lasts_until_a_mark_appears() {
    let t = track(vec![
        leaving(0.0, 0.0, 0.0),
        mark(5.0, 5.0, 0.0),
        appearing(10.0, 9.0),
    ]);

    assert_eq!(x_at(&t, 0.0), Some(0.0));
    assert_eq!(x_at(&t, 5.0), None);
    assert_eq!(x_at(&t, 7.0), None);
    assert_eq!(x_at(&t, 10.0), Some(9.0));
}

/// LH-108: a straight way runs from bend to bend, with the corner at the bend, at an even
/// pace; its length is the legs', its drawing the points, its grips the leg middles.
#[test]
fn a_straight_way_has_corners() {
    let (a, b, bend) = (
        Point::new(0.0, 0.0),
        Point::new(10.0, 0.0),
        Point::new(5.0, 4.0),
    );
    let way = (&[bend][..], Curve::Straight);

    let legs_m = a.distance_m(bend) + bend.distance_m(b);
    assert!((way_length_m(a, way, b) - legs_m).abs() < 1e-6);
    assert_eq!(
        path([(a, &[][..], Curve::Smooth), (b, way.0, Curve::Straight)]),
        vec![a, bend, b]
    );
    assert_eq!(
        bend_grips(a, way, b),
        vec![a.lerp(bend, 0.5), bend.lerp(b, 0.5)]
    );

    let mut arch = Mark {
        curve: Curve::Straight,
        ..arch()
    };
    arch.via = vec![bend];
    let t = track(vec![mark(0.0, 0.0, 0.0), arch]);
    let top = figure_at(&t, 4.0).unwrap().at;
    assert!(top.distance_m(bend) < 0.01, "{top:?}");
    let quarter = figure_at(&t, 2.0).unwrap().at;
    assert!(quarter.distance_m(a.lerp(bend, 0.5)) < 0.01, "{quarter:?}");
}
