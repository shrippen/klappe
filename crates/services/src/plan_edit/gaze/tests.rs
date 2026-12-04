use super::super::apply;
use super::super::tests::empty;
use super::super::{Grid, PlanEdit, Snapping};
use klappe_model::{
    Arrival, Curve, Departure, FigureTrack, Gaze, GazeTarget, Mark, Point, Pose, Project,
};
use klappe_stellprobe::{figure_at, figure_placed};
use std::path::Path;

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

/// Marks (0, 0) at 0 s, (10, 0) at 10 s, (10, 10) at 20 s, no gaze.
fn walker() -> Project {
    let mut project = empty();
    project.scenes[0].plans[0].figures = vec![FigureTrack {
        character: "a".into(),
        gaze: Vec::new(),
        marks: vec![
            mark(0.0, 0.0, 0.0, 0.0),
            mark(10.0, 0.0, 10.0, 0.0),
            mark(20.0, 0.0, 10.0, 10.0),
        ],
    }];

    project
}

fn turn(project: &mut Project, index: usize, facing_deg: f64) {
    let edit = PlanEdit::Turn {
        source: klappe_stellprobe::Source::Mark {
            character: "a".into(),
            index,
        },
        facing_deg,
    };

    apply(
        Path::new("."),
        project,
        0,
        0,
        0.0,
        (Snapping::Off, Grid::default()),
        &edit,
    )
    .unwrap();
}

fn facing(project: &Project, t_s: f64) -> f64 {
    let plan = &project.scenes[0].plans[0];

    figure_placed(&project.locations[0].set, plan, &plan.figures[0], t_s)
        .unwrap()
        .facing_deg
}

fn is(got: f64, want: f64) {
    assert!((got - want).abs() < NEAR_DEG, "{got} vs {want}");
}

/// A turn of mark 2 of a figure without a gaze turns it only there: before the way to it (from
/// 9.5 s, the switch before 10 s), it looks as it did without a gaze.
#[test]
fn a_turn_of_a_late_mark_leaves_the_figure_before_it() {
    let mut project = walker();
    let times = [0.0, 5.0, 9.4];
    let plain: Vec<f64> = times
        .iter()
        .map(|t| {
            figure_at(&project.scenes[0].plans[0].figures[0], *t)
                .unwrap()
                .facing_deg
        })
        .collect();

    turn(&mut project, 2, 270.0);

    for (t, want) in times.iter().zip(&plain) {
        is(facing(&project, *t), *want);
    }
    is(facing(&project, 20.0), 270.0);
    is(facing(&project, 0.0), 0.0);
}

/// A turn of mark 0 turns the figure from its start.
#[test]
fn a_turn_of_the_first_mark_turns_from_the_start() {
    let mut project = walker();

    turn(&mut project, 0, 90.0);

    is(facing(&project, 0.0), 90.0);
    let gaze: &Vec<Gaze> = &project.scenes[0].plans[0].figures[0].gaze;
    assert!(matches!(gaze[0].target, GazeTarget::Point { .. }));
}
