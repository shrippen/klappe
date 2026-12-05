//! The gaze cross sets a figure's gaze at the playhead (D-64), on the example project.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_model::{Gaze, GazeTarget};
use klappe_services::{Aim, PlanEdit, Point, Session, Source};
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

/// The gaze cross dropped with the playhead at 3 s: one gaze there, one undo step.
#[test]
fn a_set_gaze_is_one_undo_step() {
    let mut s = open();
    let before = s.plan().unwrap().figures[0].gaze.clone();
    let target = GazeTarget::Figure {
        id: "burgvogt".into(),
    };
    s.set_time(3.0);

    s.edit_plan(PlanEdit::SetGaze {
        character: "elisabeth".into(),
        target: target.clone(),
    })
    .unwrap();

    let gaze = &s.plan().unwrap().figures[0].gaze;
    assert!(gaze.iter().any(|g| g.at_s == 3.0 && g.target == target));
    s.undo();
    assert_eq!(s.plan().unwrap().figures[0].gaze, before);
}

/// Where the cross is dropped decides what the figure looks at: the body of another figure
/// there, unless Alt keeps the point; the figure's own body and empty ground are points.
#[test]
fn the_cross_takes_the_body_under_it() {
    let s = open();
    let plan = s.plan().unwrap();
    let set = &s.project().locations[0].set;
    let at = |character: &str| {
        let track = plan.figure(character).unwrap();

        figure_placed(set, plan, track, 0.0).unwrap().at
    };
    let (burgvogt, elisabeth) = (at("burgvogt"), at("elisabeth"));
    let empty = Point::new(burgvogt.x_m, burgvogt.y_m - 3.0);

    assert_eq!(
        s.gaze_target("elisabeth", burgvogt, Aim::Element),
        GazeTarget::Figure {
            id: "burgvogt".into()
        }
    );
    assert_eq!(
        s.gaze_target("elisabeth", burgvogt, Aim::Free),
        GazeTarget::Point { at: burgvogt }
    );
    assert_eq!(
        s.gaze_target("elisabeth", elisabeth, Aim::Element),
        GazeTarget::Point { at: elisabeth }
    );
    assert_eq!(
        s.gaze_target("elisabeth", empty, Aim::Element),
        GazeTarget::Point { at: empty }
    );
}

/// A camera's mark still turns, a figure's no longer does (D-64, stage 2): Camera A faces 330
/// at the start, 15 more is 345; Elisabeth faces as before.
#[test]
fn a_spin_turns_a_camera_not_a_figure() {
    let mut s = open();
    let was = facing(&s);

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
    is(facing(&s), was);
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
