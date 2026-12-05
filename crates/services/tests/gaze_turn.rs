//! Turning a figure's mark sets its gaze (D-64), on the example project.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_model::{Gaze, GazeTarget};
use klappe_services::{PlanEdit, Point, Session, Source};
use klappe_stellprobe::figure_placed;

fn open() -> Session {
    Session::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"))
        .unwrap()
}

fn mark(character: &str, index: usize) -> Source {
    Source::Mark {
        character: character.into(),
        index,
    }
}

/// Which way the first figure faces at the time of its first mark, as the plan shows it.
fn facing(s: &Session) -> f64 {
    let plan = s.plan().unwrap();
    let track = &plan.figures[0];
    let set = &s.project().locations[0].set;

    figure_placed(set, plan, track, track.marks[0].at_s)
        .unwrap()
        .facing_deg
}

fn is(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-9, "{got} vs {want}");
}

/// A turn of a figure's mark is its gaze there (D-64): one free point 2 m ahead of the mark, at
/// the mark's time; each turn replaces it.
#[test]
fn turns_are_kept_within_a_full_turn() {
    let mut s = open();
    let turn = |s: &mut Session, deg: f64| {
        s.edit_plan(PlanEdit::Turn {
            source: mark("elisabeth", 0),
            facing_deg: deg,
        })
        .unwrap();
    };

    turn(&mut s, -90.0);
    is(facing(&s), 270.0);
    turn(&mut s, 450.0);
    is(facing(&s), 90.0);
    turn(&mut s, 360.0);
    is(facing(&s), 0.0);
}

#[test]
fn turning_a_mark_sets_a_gaze_at_its_time() {
    let mut s = open();
    let before = s.plan().unwrap().figures[0].gaze.len();

    s.edit_plan(PlanEdit::Turn {
        source: mark("elisabeth", 0),
        facing_deg: 90.0,
    })
    .unwrap();

    let track = &s.plan().unwrap().figures[0];
    let at = track.marks[0].at;
    let gaze = track.gaze.iter().find(|g| g.at_s == track.marks[0].at_s);
    let target = gaze.map(|g| g.target.clone());

    assert_eq!(track.gaze.len(), before.max(1));
    assert_eq!(
        target,
        Some(GazeTarget::Point {
            at: Point::new(at.x_m, at.y_m + 2.0)
        })
    );

    s.undo();
    assert_eq!(s.plan().unwrap().figures[0].gaze.len(), before);
}

/// Camera A faces 330 at the start: 15 more is 345; Elisabeth faces 0 at her first mark: 15
/// less is -15, kept as 345 (her gaze there).
#[test]
fn a_spin_adds_to_the_facing() {
    let mut s = open();

    s.edit_plan(PlanEdit::Spin {
        source: Source::Camera("a".into()),
        by_deg: 15.0,
    })
    .unwrap();
    s.edit_plan(PlanEdit::Spin {
        source: mark("elisabeth", 0),
        by_deg: -15.0,
    })
    .unwrap();

    let plan = s.plan().unwrap();
    assert_eq!(plan.cameras[0].marks[0].facing_deg, 345.0);
    is(facing(&s), 345.0);
}

/// The gazes of a shipped project are what `settle_ways` derives: an edit of something else
/// leaves them, and the way the figures look at 20 s, as they are.
fn edit_leaves_gazes(mut s: Session) {
    let gazes = |s: &Session| -> Vec<Vec<Gaze>> {
        let plan = s.plan().unwrap();

        plan.figures.iter().map(|f| f.gaze.clone()).collect()
    };
    let facings = |s: &Session| -> Vec<f64> {
        let plan = s.plan().unwrap();
        let set = &s.project().locations[0].set;

        let at_20 = |t: &klappe_model::FigureTrack| figure_placed(set, plan, t, 20.0);
        plan.figures
            .iter()
            .filter_map(at_20)
            .map(|p| p.facing_deg)
            .collect()
    };
    let (before, facing) = (gazes(&s), facings(&s));

    s.edit_plan(PlanEdit::AddNote {
        at: Point::new(1.0, 1.0),
        text: "x".into(),
    })
    .unwrap();

    assert_eq!(gazes(&s), before);
    assert_eq!(facings(&s), facing);
}

#[test]
fn an_edit_leaves_the_gazes_of_the_example() {
    edit_leaves_gazes(open());
}

#[test]
fn an_edit_leaves_the_gazes_of_the_demo() {
    for name in ["beispiel-de.klappe", "beispiel-en.klappe"] {
        let mut s = Session::open(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../demo")
                .join(name),
        )
        .unwrap();
        s.select_scene("25u6ixvb").unwrap();

        edit_leaves_gazes(s);
    }
}

/// Elisabeth's last mark is (16, 3) at 14 s: a mark south of it gets walked to facing south, not
/// looking back at the point her last gaze holds.
#[test]
fn a_new_mark_of_the_example_is_walked_to_as_it_goes() {
    let mut s = open();

    s.edit_plan(PlanEdit::AddMark {
        character: "elisabeth".into(),
        at: Point::new(16.0, 7.2),
    })
    .unwrap();

    let plan = s.plan().unwrap();
    let set = &s.project().locations[0].set;
    let track = plan.figure("elisabeth").unwrap();
    let facing = figure_placed(set, plan, track, 15.5).unwrap().facing_deg;
    assert!((facing - 90.0).abs() < 1e-9, "{facing} vs 90");
}
