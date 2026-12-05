//! The `Way` gazes derived from the marks and the turns (`settle_ways`), and the gazes that go
//! with their marks in time and in the plan.

use super::super::PlanEdit;
use super::tests::*;
use super::{shift_between, SAME_TIME_S};
use klappe_model::{FigureTrack, Gaze, GazeTarget, Point, Project};
use klappe_stellprobe::figure_placed;

/// A mark turned after its neighbour's turn still walks on after its own.
#[test]
fn a_turn_before_a_turned_mark_walks_on() {
    let mut project = walker();

    turn(&mut project, 1, 270.0);
    turn(&mut project, 0, 0.0);

    is(facing(&project, 5.0), 0.0);
}

#[test]
fn a_turn_after_a_turned_mark_walks_on() {
    let mut project = walker();

    turn(&mut project, 2, 270.0);
    turn(&mut project, 1, 90.0);

    is(facing(&project, 15.0), 90.0);
}

/// The gazes go with the times of their marks when an edit moves the marks.
#[test]
fn a_pause_moves_the_later_gazes() {
    let mut project = walker();

    turn(&mut project, 1, 270.0);
    run(
        &mut project,
        PlanEdit::SetHold {
            source: mark_of(1),
            hold_s: 5.0,
        },
    );

    is(facing(&project, 13.0), 270.0);
}

#[test]
fn a_mark_before_the_first_moves_the_gazes() {
    let mut project = walker();

    turn(&mut project, 1, 270.0);
    run(
        &mut project,
        PlanEdit::AddMarkBefore {
            source: mark_of(0),
            at: Point::new(-14.0, 0.0),
        },
    );

    // The old mark 1 is now mark 2.
    is(facing(&project, arrival_s(&project, 2)), 270.0);
}

#[test]
fn a_new_pace_moves_the_gazes() {
    let mut project = walker();

    turn(&mut project, 1, 270.0);
    run(
        &mut project,
        PlanEdit::SetPace {
            source: mark_of(1),
            pace: crate::Pace::Speed(5.0),
        },
    );

    assert!(arrival_s(&project, 1) < 9.0);
    is(facing(&project, arrival_s(&project, 1)), 270.0);
}

#[test]
fn a_copied_mark_moves_the_later_gazes() {
    let mut project = walker();

    turn(&mut project, 2, 270.0);
    run(
        &mut project,
        PlanEdit::Duplicate {
            sources: vec![mark_of(1)],
            dx_m: 3.0,
            dy_m: 0.0,
        },
    );

    // The old mark 2 is now mark 3: the turn is still at its arrival, and not before.
    let gaze = &project.scenes[0].plans[0].figures[0].gaze;
    let turned = gaze
        .iter()
        .find(|g| matches!(g.target, GazeTarget::Point { .. }));

    assert_eq!(turned.map(|g| g.at_s), Some(arrival_s(&project, 3)));
}

/// A shorter pause moves the `Way` after the turn up to the turn: it stays behind it.
#[test]
fn a_shorter_pause_keeps_the_turn() {
    let mut project = walker();
    let hold = |project: &mut Project, hold_s: f64| {
        run(
            project,
            PlanEdit::SetHold {
                source: mark_of(1),
                hold_s,
            },
        );
    };

    hold(&mut project, 5.0);
    turn(&mut project, 1, 270.0);
    hold(&mut project, 0.0);

    is(facing(&project, 10.0), 270.0);
}

/// A faster pace after turns: the turns keep their order and stay apart.
#[test]
fn a_faster_pace_keeps_the_turns() {
    let mut project = walker();

    turn(&mut project, 0, 90.0);
    turn(&mut project, 1, 270.0);
    run(
        &mut project,
        PlanEdit::SetPace {
            source: mark_of(1),
            pace: crate::Pace::Speed(15.0),
        },
    );

    is(facing(&project, arrival_s(&project, 1)), 270.0);
    let gaze = &project.scenes[0].plans[0].figures[0].gaze;
    assert!(gaze.windows(2).all(|w| w[1].at_s - w[0].at_s > SAME_TIME_S));
}

/// Gazes that move onto the gaze before them stay behind it, and a `Way` stays where it is (it is
/// derived again after the edit).
#[test]
fn shifted_gazes_stay_behind_the_one_they_followed() {
    let way = |at_s| Gaze {
        turned: false,
        at_s,
        target: GazeTarget::Way,
    };
    let mut gazes = vec![
        point_gaze(0.0, 1.0, 0.0),
        way(0.5),
        point_gaze(6.0, 2.0, 0.0),
    ];

    shift_between(&mut gazes, (6.0, None), -5.9);

    let times: Vec<f64> = gazes.iter().map(|g| g.at_s).collect();
    assert_eq!(times, vec![0.0, 0.1, 0.5]);
    assert_eq!(gazes[2].target, GazeTarget::Way);
}

/// The `Way` gazes are derived from the marks and the turns after every edit: a turn of mark 0,
/// then a mark before it, walks the new way as it goes.
#[test]
fn a_mark_before_a_turned_mark_walks_the_new_way() {
    let mut project = walker();

    turn(&mut project, 0, 90.0);
    run(
        &mut project,
        PlanEdit::AddMarkBefore {
            source: mark_of(0),
            at: Point::new(-14.0, 0.0),
        },
    );

    is(facing(&project, 5.0), 0.0);
}

/// A mark added after a turned last mark and removed again leaves the turn alone.
#[test]
fn a_mark_added_and_removed_leaves_the_turn() {
    let mut project = walker();

    turn(&mut project, 2, 270.0);
    add_mark(&mut project, 10.0, 24.0);
    run(&mut project, PlanEdit::Remove { source: mark_of(3) });

    is(facing(&project, 25.0), 270.0);
}

/// A copy of a turned last mark is walked to as it goes, not looking back.
#[test]
fn a_copy_of_a_turned_mark_is_walked_to_as_it_goes() {
    let mut project = walker();

    turn(&mut project, 2, 270.0);
    run(
        &mut project,
        PlanEdit::Duplicate {
            sources: vec![mark_of(2)],
            dx_m: 3.0,
            dy_m: 0.0,
        },
    );

    is(facing(&project, 21.5), 0.0);
}

/// A turn, then a pause: the `Way` after it comes where it comes for a pause, then a turn.
#[test]
fn a_turn_then_a_pause_equals_a_pause_then_a_turn() {
    let way_times = |project: &Project| -> Vec<f64> {
        let track = &project.scenes[0].plans[0].figures[0];

        track
            .gaze
            .iter()
            .filter(|g| g.target == GazeTarget::Way)
            .map(|g| g.at_s)
            .collect()
    };
    let hold = |project: &mut Project| {
        run(
            project,
            PlanEdit::SetHold {
                source: mark_of(1),
                hold_s: 3.0,
            },
        );
    };
    let mut turned_first = walker();
    let mut held_first = walker();

    turn(&mut turned_first, 1, 270.0);
    hold(&mut turned_first);
    hold(&mut held_first);
    turn(&mut held_first, 1, 270.0);

    assert_eq!(way_times(&turned_first), way_times(&held_first));
    assert!(way_times(&turned_first).contains(&13.0));
}

/// A gaze that no turn made (from a file or a template) gets no `Way` derived around it: an
/// edit of something else leaves the figure looking at its target.
#[test]
fn a_gaze_no_turn_made_gets_no_way() {
    let mut project = walker();
    project.scenes[0].plans[0].figures.push(FigureTrack {
        character: "b".into(),
        gaze: vec![Gaze {
            turned: false,
            at_s: 0.0,
            target: GazeTarget::Figure { id: "a".into() },
        }],
        marks: vec![mark(0.0, 0.0, 0.0, 5.0), mark(10.0, 0.0, 10.0, 5.0)],
    });
    let facing_b = |project: &Project| {
        let plan = &project.scenes[0].plans[0];

        figure_placed(&project.locations[0].set, plan, &plan.figures[1], 5.0)
            .unwrap()
            .facing_deg
    };
    let before = facing_b(&project);

    run(
        &mut project,
        PlanEdit::AddNote {
            at: Point::new(1.0, 1.0),
            text: "x".into(),
        },
    );

    is(facing_b(&project), before);
}

/// A turned mark dragged in the plan takes its turn along: it faces where it did.
#[test]
fn a_moved_turned_mark_keeps_its_facing() {
    let edits = [
        PlanEdit::Shift {
            source: mark_of(1),
            dx_m: 4.0,
            dy_m: 0.0,
        },
        PlanEdit::Move {
            source: mark_of(1),
            to: Point::new(14.0, 0.0),
        },
        PlanEdit::ShiftWay {
            source: mark_of(1),
            dx_m: 4.0,
            dy_m: 0.0,
        },
        PlanEdit::ShiftGroup {
            sources: vec![mark_of(1)],
            dx_m: 4.0,
            dy_m: 0.0,
        },
    ];

    for edit in edits {
        let mut project = walker();
        turn(&mut project, 1, 0.0);

        run(&mut project, edit);

        is(facing(&project, 10.0), 0.0);
    }
}
