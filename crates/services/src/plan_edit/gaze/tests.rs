use super::super::apply;
use super::super::tests::empty;
use super::super::{Grid, PlanEdit, Snapping};
use super::{shift_between, SAME_TIME_S};
use klappe_model::{
    Arrival, Character, Curve, Departure, FigureColor, FigureTrack, Gaze, GazeTarget, Mark, Point,
    Pose, Project,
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
    project.characters = ["a", "b"]
        .map(|id| Character {
            id: id.into(),
            name: id.to_uppercase(),
            short: id.to_uppercase(),
            color: FigureColor::Red,
            group: None,
            size_m: None,
            aliases: Vec::new(),
        })
        .to_vec();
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

/// A turn of a middle mark on a way with a bend: the figure walks as before until it arrives
/// at the mark, shows the turn there and walks on looking where it goes (D-64), not at a fixed
/// point.
#[test]
fn a_turn_looks_where_the_figure_goes_after_it() {
    let mut project = walker();
    let mut last = mark(30.0, 0.0, 20.0, 10.0);
    last.via = vec![Point::new(10.0, 0.0)];
    project.scenes[0].plans[0].figures[0].marks =
        vec![mark(0.0, 0.0, 0.0, 0.0), mark(20.0, 0.0, 10.0, 10.0), last];
    let walked = |project: &Project, t_s: f64| {
        figure_at(&project.scenes[0].plans[0].figures[0], t_s)
            .unwrap()
            .facing_deg
    };
    let times = [5.0, 25.0, 29.0];
    let plain: Vec<f64> = times.iter().map(|t| walked(&project, *t)).collect();

    turn(&mut project, 1, 90.0);

    for (t, want) in times.iter().zip(&plain) {
        is(facing(&project, *t), *want);
    }
    is(facing(&project, 20.0), 90.0);
}

fn spin(project: &mut Project, index: usize, by_deg: f64) {
    let edit = PlanEdit::Spin {
        source: klappe_stellprobe::Source::Mark {
            character: "a".into(),
            index,
        },
        by_deg,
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

/// A mark without a pause shows its turn at its own time: the way back to the walking
/// direction only begins there.
#[test]
fn a_turned_mark_without_a_pause_faces_its_turn() {
    let mut project = walker();

    turn(&mut project, 1, 270.0);

    is(facing(&project, 10.0), 270.0);
}

#[test]
fn two_spins_of_a_mark_without_a_pause_add_up() {
    let mut project = walker();

    spin(&mut project, 1, 15.0);
    spin(&mut project, 1, 15.0);

    is(facing(&project, 10.0), 30.0);
}

#[test]
fn a_camera_follows_the_turn_of_a_mark_without_a_pause() {
    let mut project = walker();
    let edit = PlanEdit::AddCamera {
        at: Point::new(10.0, 3.0),
        facing_deg: 0.0,
    };
    apply(
        Path::new("."),
        &mut project,
        0,
        0,
        0.0,
        (Snapping::Off, Grid::default()),
        &edit,
    )
    .unwrap();
    let camera = &mut project.scenes[0].plans[0].cameras[0];
    camera.follows = Some("a".into());
    camera.marks[0].at_s = 10.0;
    let before = camera.marks[0].at;

    turn(&mut project, 1, 90.0);

    assert_ne!(project.scenes[0].plans[0].cameras[0].marks[0].at, before);
}

fn add_mark(project: &mut Project, x_m: f64, y_m: f64) {
    let edit = PlanEdit::AddMark {
        character: "a".into(),
        at: Point::new(x_m, y_m),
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

/// A figure that looks at a point (a seated speaker) and gets a mark on its way walks there
/// looking where it goes, not back at the point.
#[test]
fn a_new_mark_does_not_keep_the_old_point() {
    let mut project = walker();
    let track = &mut project.scenes[0].plans[0].figures[0];
    track.marks = vec![mark(0.0, 0.0, 0.0, 0.0)];
    track.gaze = vec![Gaze {
        turned: true,
        ..point_gaze(0.0, 0.0, -2.0)
    }];

    add_mark(&mut project, 0.0, 14.0);

    // 14 m at 1.4 m/s: 10 s; half way it walks south.
    is(facing(&project, 5.0), 90.0);
}

/// A turn of a figure that already has gazes sets the way back after the mark.
#[test]
fn a_turn_with_gazes_walks_on_afterwards() {
    let mut project = walker();
    project.scenes[0].plans[0].figures[0].gaze =
        vec![point_gaze(0.0, 5.0, -5.0), point_gaze(25.0, 0.0, 0.0)];

    turn(&mut project, 1, 270.0);

    is(facing(&project, 10.0), 270.0);
    is(facing(&project, 15.0), 90.0);
}

/// A turn of a mark shows at that mark's own time, not before: the figure walks as it did until
/// the last half second before it arrives.
#[test]
fn a_turn_shows_at_the_mark_itself() {
    let mut project = walker();

    turn(&mut project, 1, 90.0);

    is(facing(&project, 0.0), 0.0);
    is(facing(&project, 5.0), 0.0);
    is(facing(&project, 10.0), 90.0);
}

/// Neighbouring marks without a pause turn independently.
#[test]
fn neighbouring_marks_turn_apart() {
    let mut project = walker();

    turn(&mut project, 1, 90.0);
    turn(&mut project, 2, 270.0);

    is(facing(&project, 10.0), 90.0);
    is(facing(&project, 20.0), 270.0);
}

/// A mark added after a turned last mark leaves that turn in place until it was shown.
#[test]
fn a_new_mark_leaves_the_turn_of_the_last_one() {
    let mut project = walker();

    turn(&mut project, 2, 270.0);
    add_mark(&mut project, 10.0, 30.0);

    is(facing(&project, 20.0), 270.0);
}

fn run(project: &mut Project, edit: PlanEdit) {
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

fn mark_of(index: usize) -> klappe_stellprobe::Source {
    klappe_stellprobe::Source::Mark {
        character: "a".into(),
        index,
    }
}

fn arrival_s(project: &Project, index: usize) -> f64 {
    project.scenes[0].plans[0].figures[0].marks[index].at_s
}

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

/// Removing a turned mark takes its turn and the way after it along.
#[test]
fn removing_a_turned_mark_removes_its_turn() {
    let mut project = walker();

    turn(&mut project, 1, 270.0);
    run(&mut project, PlanEdit::Remove { source: mark_of(1) });

    is(facing(&project, 10.0), 45.0);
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

/// Figure "b" at (5, 5) looks at `target` at 5 s.
fn looking_at(project: &mut Project, target: GazeTarget) {
    project.scenes[0].plans[0].figures.push(FigureTrack {
        character: "b".into(),
        gaze: vec![Gaze {
            turned: false,
            at_s: 5.0,
            target,
        }],
        marks: vec![mark(0.0, 0.0, 5.0, 5.0)],
    });
}

fn remove(project: &mut Project, source: klappe_stellprobe::Source) {
    apply(
        Path::new("."),
        project,
        0,
        0,
        0.0,
        (Snapping::Off, Grid::default()),
        &PlanEdit::Remove { source },
    )
    .unwrap();
}

/// The gazes of "b" that are no derived `Way`.
fn gaze_of_b(project: &Project) -> Vec<Gaze> {
    project.scenes[0].plans[0]
        .figure("b")
        .map(|t| looks(&t.gaze))
        .unwrap_or_default()
}

/// The gazes that are no derived `Way`.
fn looks(gazes: &[Gaze]) -> Vec<Gaze> {
    gazes
        .iter()
        .filter(|g| g.target != GazeTarget::Way)
        .cloned()
        .collect()
}

fn point_gaze(at_s: f64, x_m: f64, y_m: f64) -> Gaze {
    Gaze {
        turned: false,
        at_s,
        target: GazeTarget::Point {
            at: Point::new(x_m, y_m),
        },
    }
}

/// A removed figure leaves a free point where it stood at the time of the gaze.
#[test]
fn removing_a_figure_frees_the_gaze_at_it() {
    let mut project = walker();
    looking_at(&mut project, GazeTarget::Figure { id: "a".into() });

    remove(&mut project, klappe_stellprobe::Source::Figure("a".into()));

    assert_eq!(gaze_of_b(&project), vec![point_gaze(5.0, 5.0, 0.0)]);
}

#[test]
fn removing_a_camera_frees_the_gaze_at_it() {
    let mut project = walker();
    let edit = PlanEdit::AddCamera {
        at: Point::new(1.0, 2.0),
        facing_deg: 0.0,
    };
    apply(
        Path::new("."),
        &mut project,
        0,
        0,
        0.0,
        (Snapping::Off, Grid::default()),
        &edit,
    )
    .unwrap();
    let id = project.scenes[0].plans[0].cameras[0].id.clone();
    looking_at(&mut project, GazeTarget::Camera { id: id.clone() });

    remove(&mut project, klappe_stellprobe::Source::Camera(id));

    assert_eq!(gaze_of_b(&project), vec![point_gaze(5.0, 1.0, 2.0)]);
}

#[test]
fn removing_an_object_frees_the_gaze_at_it() {
    let mut project = walker();
    let edit = PlanEdit::AddObject {
        kind: "table".into(),
        at: Point::new(3.0, 4.0),
    };
    apply(
        Path::new("."),
        &mut project,
        0,
        0,
        0.0,
        (Snapping::Off, Grid::default()),
        &edit,
    )
    .unwrap();
    let object = project.locations[0].set.objects[0].clone();
    looking_at(
        &mut project,
        GazeTarget::Object {
            id: object.id.clone(),
        },
    );

    remove(&mut project, klappe_stellprobe::Source::Object(object.id));

    assert_eq!(
        gaze_of_b(&project),
        vec![point_gaze(5.0, object.at.x_m, object.at.y_m)]
    );
}

/// The set belongs to the location: an object removed in one scene is a free point where the
/// gaze of a figure at it in another scene of that location sees it.
#[test]
fn removing_an_object_frees_the_gaze_in_other_plans() {
    let mut project = walker();
    let edit = PlanEdit::AddObject {
        kind: "table".into(),
        at: Point::new(3.0, 4.0),
    };
    apply(
        Path::new("."),
        &mut project,
        0,
        0,
        0.0,
        (Snapping::Off, Grid::default()),
        &edit,
    )
    .unwrap();
    let object = project.locations[0].set.objects[0].clone();
    let mut other = project.scenes[0].clone();
    other.id = "t".into();
    project.scenes.push(other);
    project.scenes[1].plans[0].figures.push(FigureTrack {
        character: "b".into(),
        gaze: vec![Gaze {
            turned: false,
            at_s: 5.0,
            target: GazeTarget::Object {
                id: object.id.clone(),
            },
        }],
        marks: vec![mark(0.0, 0.0, 5.0, 5.0)],
    });

    remove(&mut project, klappe_stellprobe::Source::Object(object.id));

    assert_eq!(
        project.scenes[1].plans[0].figures[1].gaze,
        vec![point_gaze(5.0, object.at.x_m, object.at.y_m)]
    );
}

fn duplicate(project: &mut Project, sources: Vec<klappe_stellprobe::Source>) {
    let edit = PlanEdit::Duplicate {
        sources,
        dx_m: 20.0,
        dy_m: 0.0,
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

/// A copy of figures that look at each other looks at the copy; one that looks at an element
/// not copied keeps looking at it.
#[test]
fn copies_look_at_the_copies() {
    use klappe_stellprobe::Source;

    let mut project = walker();
    looking_at(&mut project, GazeTarget::Figure { id: "a".into() });
    let plan = &mut project.scenes[0].plans[0];
    plan.figures[1].gaze.push(Gaze {
        turned: false,
        at_s: 8.0,
        target: GazeTarget::Point {
            at: Point::new(1.0, 1.0),
        },
    });

    duplicate(
        &mut project,
        vec![Source::Figure("a".into()), Source::Figure("b".into())],
    );
    let plan = &project.scenes[0].plans[0];
    let copy_of_b = &plan.figures[3];
    let target = looks(&copy_of_b.gaze)[0].target.clone();
    let copy_of_a = plan.figures[2].character.clone();

    assert_eq!(target, GazeTarget::Figure { id: copy_of_a });

    // Only b copied: its copy still looks at the original a.
    let mut project = walker();
    looking_at(&mut project, GazeTarget::Figure { id: "a".into() });
    duplicate(&mut project, vec![Source::Figure("b".into())]);

    let copy_of_b = &project.scenes[0].plans[0].figures[2];
    assert_eq!(
        looks(&copy_of_b.gaze)[0].target,
        GazeTarget::Figure { id: "a".into() }
    );
}
