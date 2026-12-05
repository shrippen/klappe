//! A camera coupled to a figure (LH-37), on the example project: Burgvogt's marks begin at 0 s
//! (holds 5 s, so until 5 s) and 9 s; camera B follows him and has one mark at 0 s, (18, 4)
//! facing 200°. Elisabeth's marks lie at 0, 6 and 14 s with holds of 2, 4 and 0 s; camera A
//! has marks at 0 s and 6 s.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    Bend, GazeTarget, Layer, Lock, PlanEdit, Point, ServiceError, Session, Snapping, Source,
};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn open() -> Session {
    Session::open(&example()).unwrap()
}

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

fn mark(character: &str, index: usize) -> Source {
    Source::Mark {
        character: character.into(),
        index,
    }
}

fn near(a: Point, b: Point) -> bool {
    a.distance_m(b) < 1e-9
}

/// Position and facing of every mark of camera `id`.
fn camera_marks(s: &Session, id: &str) -> Vec<(Point, f64)> {
    let camera = s.plan().unwrap().camera(id).unwrap();

    camera.marks.iter().map(|m| (m.at, m.facing_deg)).collect()
}

fn couple(s: &mut Session, camera: &str, figure: &str) {
    s.edit_plan(PlanEdit::Follow {
        camera: camera.into(),
        figure: Some(figure.into()),
    })
    .unwrap();
}

#[test]
fn moving_the_figure_carries_the_camera() {
    let mut s = open();

    s.edit_plan(PlanEdit::Move {
        source: mark("burgvogt", 0),
        to: p(15.0, 8.5),
    })
    .unwrap();

    let b = camera_marks(&s, "b");
    assert!(near(b[0].0, p(16.0, 3.0)), "{:?}", b[0].0);
    assert_eq!(b[0].1, 200.0);
}

#[test]
fn shifting_the_figure_carries_the_camera() {
    let mut s = open();
    s.set_snapping(Snapping::Off);

    s.edit_plan(PlanEdit::Shift {
        source: mark("burgvogt", 0),
        dx_m: 1.5,
        dy_m: -2.0,
    })
    .unwrap();

    assert!(near(camera_marks(&s, "b")[0].0, p(19.5, 2.0)));
}

#[test]
fn a_figure_at_the_playhead_carries_it_too() {
    let mut s = open();
    s.set_time(1.0);

    s.edit_plan(PlanEdit::Move {
        source: Source::Figure("burgvogt".into()),
        to: p(16.0, 9.5),
    })
    .unwrap();

    assert!(near(camera_marks(&s, "b")[0].0, p(17.0, 4.0)));
}

/// Burgvogt's second mark (9 s) has no mark of B in its window.
#[test]
fn a_mark_without_a_camera_mark_leaves_the_camera() {
    let mut s = open();
    let before = camera_marks(&s, "b");

    s.edit_plan(PlanEdit::Move {
        source: mark("burgvogt", 1),
        to: p(1.0, 1.0),
    })
    .unwrap();

    assert_eq!(camera_marks(&s, "b"), before);
}

/// Elisabeth's mark 1 spans 6 to 10 s: A's mark at 6 s moves, the one at 0 s does not.
#[test]
fn only_camera_marks_in_the_window_move() {
    let mut s = open();
    couple(&mut s, "a", "elisabeth");
    let before = camera_marks(&s, "a");

    s.edit_plan(PlanEdit::Move {
        source: mark("elisabeth", 1),
        to: p(12.0, 6.5),
    })
    .unwrap();

    let after = camera_marks(&s, "a");
    assert_eq!(after[0], before[0]);
    assert!(near(after[1].0, p(11.0, 8.0)));
}

/// Mark 0 spans 0 to 2 s and mark 2 (14 s) has no camera mark.
#[test]
fn the_window_starts_at_the_arrival() {
    let mut s = open();
    couple(&mut s, "a", "elisabeth");
    let before = camera_marks(&s, "a");

    s.edit_plan(PlanEdit::Move {
        source: mark("elisabeth", 2),
        to: p(1.0, 1.0),
    })
    .unwrap();
    assert_eq!(camera_marks(&s, "a"), before);

    s.edit_plan(PlanEdit::Move {
        source: mark("elisabeth", 0),
        to: p(4.0, 6.5),
    })
    .unwrap();
    let after = camera_marks(&s, "a");
    assert!(near(after[0].0, p(9.0, 11.0)));
    assert_eq!(after[1], before[1]);
}

/// At 0 s Burgvogt (17, 9.5) faces 180°; a gaze on (17, 7.5) turns him to 270°. B at (18, 4)
/// lies (1, -5.5) from him and swings to (5.5, 1) from him, facing 90° further (D-64).
#[test]
fn a_gaze_swings_the_camera_about_the_figure() {
    let mut s = open();
    s.set_time(0.0);

    s.edit_plan(PlanEdit::SetGaze {
        character: "burgvogt".into(),
        target: GazeTarget::Point { at: p(17.0, 7.5) },
    })
    .unwrap();

    let b = camera_marks(&s, "b");
    assert!(near(b[0].0, p(22.5, 10.5)), "{:?}", b[0].0);
    assert!((b[0].1 - 290.0).abs() < 1e-9, "{}", b[0].1);
}

/// A gaze on another figure turns the camera as far as the figure turns; the distance stays.
#[test]
fn a_gaze_on_a_figure_keeps_the_distance() {
    let mut s = open();
    s.set_time(0.0);
    let from = p(17.0, 9.5);
    let distance_m = from.distance_m(camera_marks(&s, "b")[0].0);

    s.edit_plan(PlanEdit::SetGaze {
        character: "burgvogt".into(),
        target: GazeTarget::Figure {
            id: "elisabeth".into(),
        },
    })
    .unwrap();

    let b = camera_marks(&s, "b");
    assert!((from.distance_m(b[0].0) - distance_m).abs() < 1e-9);
    assert!((b[0].1 - 200.0).abs() > 1.0, "{}", b[0].1);
}

/// Moving Burgvogt as a whole leaves his free gaze points where they are (D-64, stage 2).
#[test]
fn a_moved_figure_leaves_the_free_point() {
    let mut s = open();
    let points = |s: &Session| -> Vec<GazeTarget> {
        let track = s.plan().unwrap().figure("burgvogt").unwrap();
        track
            .gaze
            .iter()
            .map(|g| g.target.clone())
            .filter(|t| t != &GazeTarget::Way)
            .collect()
    };
    let before = points(&s);
    assert!(!before.is_empty());

    s.edit_plan(PlanEdit::Shift {
        source: Source::Figure("burgvogt".into()),
        dx_m: 2.0,
        dy_m: 1.0,
    })
    .unwrap();

    assert_ne!(
        s.plan().unwrap().figure("burgvogt").unwrap().marks[0].at,
        p(17.0, 9.5)
    );
    assert_eq!(points(&s), before);
}

/// A second gaze at 3 s, while Burgvogt still stands at his mark (0 to 5 s), leaves B's mark
/// at 0 s: until 3 s he looks as before.
#[test]
fn a_later_gaze_leaves_the_camera_mark_before_it() {
    let mut s = open();
    s.set_time(3.0);
    let before = camera_marks(&s, "b");

    s.edit_plan(PlanEdit::SetGaze {
        character: "burgvogt".into(),
        target: GazeTarget::Point { at: p(17.0, 7.5) },
    })
    .unwrap();

    assert_eq!(camera_marks(&s, "b"), before);
}

/// Elisabeth's last mark (14 s) is never left, so a gaze after her arrival there holds to the
/// end: a camera mark of A after it turns with her, the ones before stay.
#[test]
fn a_gaze_at_the_last_mark_turns_the_later_camera_mark() {
    let mut s = open();
    couple(&mut s, "a", "elisabeth");
    for at in [p(2.0, 2.0), p(2.0, 12.0)] {
        let camera = "a".into();
        s.edit_plan(PlanEdit::AddCameraMark { camera, at }).unwrap();
    }
    let later_s = s.plan().unwrap().camera("a").unwrap().marks[3].at_s;
    assert!(later_s > 14.5, "{later_s}");
    s.set_time(14.5);
    let before = camera_marks(&s, "a");

    s.edit_plan(PlanEdit::SetGaze {
        character: "elisabeth".into(),
        target: GazeTarget::Point { at: p(0.0, 0.0) },
    })
    .unwrap();

    let after = camera_marks(&s, "a");
    assert!(!near(after[3].0, before[3].0), "{:?}", after[3].0);
    assert_eq!(after[..3], before[..3]);
}

/// A gaze on a point further along the way Burgvogt already looks turns him by nothing; a
/// locked camera layer lets it through.
#[test]
fn a_gaze_along_the_same_line_leaves_a_locked_camera() {
    let mut s = open();
    s.set_time(0.0);
    let looked = s.plan().unwrap().figure("burgvogt").unwrap().gaze[0]
        .target
        .clone();
    let GazeTarget::Point { at } = looked else {
        panic!("Burgvogt's first gaze is no point: {looked:?}");
    };
    let from = p(17.0, 9.5);
    let further = p(
        from.x_m + 3.7 * (at.x_m - from.x_m),
        from.y_m + 3.7 * (at.y_m - from.y_m),
    );
    s.set_lock(Layer::Cameras, Lock::Locked);

    let set = s.edit_plan(PlanEdit::SetGaze {
        character: "burgvogt".into(),
        target: GazeTarget::Point { at: further },
    });

    assert!(set.is_ok(), "{set:?}");
}

/// Elisabeth arrives at mark 1 at 6 s; a gaze then turns camera A's mark at 6 s as far with a
/// pause of 0.6 s as with her pause of 4 s: at 6 s she looks at the target either way, the
/// turn back to her way comes later.
#[test]
fn a_short_pause_turns_the_camera_as_far() {
    let turned = |hold_s: f64| {
        let mut s = open();
        couple(&mut s, "a", "elisabeth");
        let source = mark("elisabeth", 1);
        s.edit_plan(PlanEdit::SetHold { source, hold_s }).unwrap();
        s.set_time(6.0);
        s.edit_plan(PlanEdit::SetGaze {
            character: "elisabeth".into(),
            target: GazeTarget::Point { at: p(0.0, 0.0) },
        })
        .unwrap();

        camera_marks(&s, "a")[1]
    };

    let before = camera_marks(&open(), "a")[1];
    let (short, long) = (turned(0.6), turned(4.0));
    assert!(!near(long.0, before.0), "the gaze did not turn camera A");
    assert!(near(short.0, long.0), "{:?} against {:?}", short.0, long.0);
}

/// A look into the camera that follows him leaves that camera where it is: it is the target.
#[test]
fn a_gaze_into_the_following_camera_leaves_it() {
    let mut s = open();
    s.set_time(0.0);
    let before = camera_marks(&s, "b");

    s.edit_plan(PlanEdit::SetGaze {
        character: "burgvogt".into(),
        target: GazeTarget::Camera { id: "b".into() },
    })
    .unwrap();

    assert_eq!(camera_marks(&s, "b"), before);
}

/// Elisabeth's gaze at 6 s turns camera mark 1 about her mark 1; the bend from camera mark 0
/// keeps its shape: its distances to both ends stay in proportion to the leg.
#[test]
fn the_bend_to_a_turned_camera_mark_keeps_its_shape() {
    let mut s = bent_camera();
    s.set_time(6.0);
    let shape = |s: &Session| {
        let marks = camera_marks(s, "a");
        let (a, b, via) = (marks[0].0, marks[1].0, camera_via(s));
        let leg_m = a.distance_m(b);

        (
            a.distance_m(via) / leg_m,
            b.distance_m(via) / leg_m,
            marks[1].0,
        )
    };
    let before = shape(&s);

    s.edit_plan(PlanEdit::SetGaze {
        character: "elisabeth".into(),
        target: GazeTarget::Point { at: p(0.0, 0.0) },
    })
    .unwrap();

    let after = shape(&s);
    assert!(!near(after.2, before.2), "camera mark 1 did not turn");
    assert!((after.0 - before.0).abs() < 1e-9 && (after.1 - before.1).abs() < 1e-9);
}

/// A gaze that would turn a locked camera is refused, as a move that would carry it.
#[test]
fn locked_cameras_refuse_the_gaze_that_would_turn_them() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);
    s.set_time(0.0);
    let before = s.project().clone();

    let turned = s.edit_plan(PlanEdit::SetGaze {
        character: "burgvogt".into(),
        target: GazeTarget::Point { at: p(17.0, 7.5) },
    });

    assert!(matches!(turned, Err(ServiceError::Locked(Layer::Cameras))));
    assert_eq!(*s.project(), before);
}

#[test]
fn figure_and_camera_undo_together() {
    let mut s = open();
    let before = s.project().clone();

    s.edit_plan(PlanEdit::Move {
        source: mark("burgvogt", 0),
        to: p(15.0, 8.5),
    })
    .unwrap();
    let after = s.project().clone();
    assert_ne!(after, before);

    s.undo();
    assert_eq!(*s.project(), before);

    s.redo();
    assert_eq!(*s.project(), after);
}

#[test]
fn moving_the_camera_alone_changes_only_it() {
    let mut s = open();
    let figures = s.plan().unwrap().figures.clone();
    s.set_time(0.0);

    s.edit_plan(PlanEdit::Move {
        source: Source::Camera("b".into()),
        to: p(1.0, 1.0),
    })
    .unwrap();

    assert_eq!(s.plan().unwrap().figures, figures);
    assert_eq!(camera_marks(&s, "b")[0].0, p(1.0, 1.0));
}

#[test]
fn a_camera_follows_and_lets_go() {
    let mut s = open();
    let follows = |s: &Session| s.plan().unwrap().camera("a").unwrap().follows.clone();

    couple(&mut s, "a", "elisabeth");
    assert_eq!(follows(&s), Some("elisabeth".to_owned()));

    s.edit_plan(PlanEdit::Follow {
        camera: "a".into(),
        figure: None,
    })
    .unwrap();
    assert_eq!(follows(&s), None);

    s.undo();
    assert_eq!(follows(&s), Some("elisabeth".to_owned()));
}

#[test]
fn following_needs_a_camera_and_a_figure_of_the_plan() {
    let mut s = open();

    let no_camera = s.edit_plan(PlanEdit::Follow {
        camera: "z".into(),
        figure: Some("elisabeth".into()),
    });
    assert!(matches!(no_camera, Err(ServiceError::Gone)));

    let no_figure = s.edit_plan(PlanEdit::Follow {
        camera: "a".into(),
        figure: Some("nobody".into()),
    });
    assert!(matches!(no_figure, Err(ServiceError::BadValue { .. })));
}

#[test]
fn coupling_is_refused_on_locked_cameras() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);

    let result = s.edit_plan(PlanEdit::Follow {
        camera: "a".into(),
        figure: Some("elisabeth".into()),
    });

    assert!(matches!(result, Err(ServiceError::Locked(Layer::Cameras))));
}

/// A figure edit that would move a locked camera is refused whole; one that leaves every
/// camera mark alone goes through.
#[test]
fn locked_cameras_refuse_the_figure_that_would_carry_them() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);
    let before = s.project().clone();

    let carried = s.edit_plan(PlanEdit::Move {
        source: mark("burgvogt", 0),
        to: p(15.0, 8.5),
    });
    assert!(matches!(carried, Err(ServiceError::Locked(Layer::Cameras))));
    assert_eq!(*s.project(), before);

    let free = s.edit_plan(PlanEdit::Move {
        source: mark("burgvogt", 1),
        to: p(1.0, 1.0),
    });
    assert!(free.is_ok());
    assert!(s
        .preview(&PlanEdit::Move {
            source: mark("burgvogt", 0),
            to: p(15.0, 8.5),
        })
        .is_err());
}

/// What the menu offers is what `edit_plan` would do: the move that would carry a locked
/// camera is refused, so it is not offered.
#[test]
fn changes_agrees_with_edit_plan_on_a_locked_camera() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);
    let shift = |index| PlanEdit::Shift {
        source: mark("burgvogt", index),
        dx_m: 1.0,
        dy_m: 0.0,
    };

    assert!(s.edit_plan(shift(0)).is_err());
    assert!(!s.changes(&shift(0)));
    assert!(s.changes(&shift(1)));
}

#[test]
fn removing_the_figure_works_under_a_camera_lock() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);

    let result = s.edit_plan(PlanEdit::Remove {
        source: Source::Figure("burgvogt".into()),
    });

    assert!(result.is_ok());
    assert_eq!(s.plan().unwrap().camera("b").unwrap().follows, None);
}

/// The bend of a following camera keeps its shape to the leg, as when the camera mark itself is
/// moved. Camera A walks (8, 11) to (9, 8); its grip pulled to (10, 6) makes a bend there.
fn bent_camera() -> Session {
    let mut s = open();
    couple(&mut s, "a", "elisabeth");
    s.edit_plan(PlanEdit::Move {
        source: Source::CameraVia {
            camera: "a".into(),
            index: 1,
            bend: Bend::New(0),
        },
        to: p(10.0, 6.0),
    })
    .unwrap();

    s
}

fn camera_via(s: &Session) -> Point {
    s.plan().unwrap().camera("a").unwrap().marks[1].via[0]
}

/// Review of PR 27 and 100. Elisabeth's mark 1 carries camera mark 1 by (1, 2) to (9, 8) +
/// (1, 2) = (10, 10); the mark before stays at (8, 11). Leg (1, -3) becomes (2, -1), the bend's
/// offset (1.5, -3.5) from the middle (8.5, 9.5) becomes (2.5, -1) about the new middle
/// (9, 10.5): (11.5, 9.5).
#[test]
fn the_bend_to_a_carried_camera_mark_keeps_its_shape() {
    let mut s = bent_camera();
    let at = s.plan().unwrap().figure("elisabeth").unwrap().marks[1].at;

    s.edit_plan(PlanEdit::Move {
        source: mark("elisabeth", 1),
        to: p(at.x_m + 1.0, at.y_m + 2.0),
    })
    .unwrap();

    assert!(near(camera_via(&s), p(11.5, 9.5)), "{:?}", camera_via(&s));
}

/// Elisabeth's mark 0 carries camera mark 0 by (1, 2) to (9, 13); camera mark 1 stays, and the
/// way to it keeps its shape: leg (1, -3) becomes (0, -5), the offset (1.5, -3.5) becomes
/// (0.5, -6) about the new middle (9, 10.5): (9.5, 4.5).
#[test]
fn the_bend_from_a_carried_camera_mark_keeps_its_shape() {
    let mut s = bent_camera();
    let at = s.plan().unwrap().figure("elisabeth").unwrap().marks[0].at;

    s.edit_plan(PlanEdit::Move {
        source: mark("elisabeth", 0),
        to: p(at.x_m + 1.0, at.y_m + 2.0),
    })
    .unwrap();

    assert!(near(camera_via(&s), p(9.5, 4.5)), "{:?}", camera_via(&s));
}

fn shift_way(character: &str, index: usize, (dx_m, dy_m): (f64, f64)) -> PlanEdit {
    PlanEdit::ShiftWay {
        source: mark(character, index),
        dx_m,
        dy_m,
    }
}

/// Elisabeth's way to mark 1 takes marks 0 (0 to 2 s) and 1 (6 to 10 s) by (1, 2); camera A's
/// marks at 0 s and 6 s lie in those windows and go along, and the bend between them with
/// them: (8, 11) to (9, 13), (9, 8) to (10, 10), the bend (10, 6) to (11, 8).
#[test]
fn shifting_a_way_carries_the_camera() {
    let mut s = bent_camera();
    s.set_snapping(Snapping::Off);
    let before = camera_marks(&s, "a");

    s.edit_plan(shift_way("elisabeth", 1, (1.0, 2.0))).unwrap();

    let after = camera_marks(&s, "a");
    assert!(near(after[0].0, p(9.0, 13.0)), "{:?}", after[0].0);
    assert!(near(after[1].0, p(10.0, 10.0)), "{:?}", after[1].0);
    assert_eq!((after[0].1, after[1].1), (before[0].1, before[1].1));
    assert!(near(camera_via(&s), p(11.0, 8.0)), "{:?}", camera_via(&s));
}

/// Burgvogt's way to mark 1 moves his mark 0 too, which carries camera B.
#[test]
fn shifting_the_way_from_a_mark_carries_its_camera() {
    let mut s = open();
    s.set_snapping(Snapping::Off);

    s.edit_plan(shift_way("burgvogt", 1, (1.5, -2.0))).unwrap();

    assert!(near(camera_marks(&s, "b")[0].0, p(19.5, 2.0)));
}

#[test]
fn a_shifted_way_and_its_camera_undo_together() {
    let mut s = open();
    let before = s.project().clone();

    s.edit_plan(shift_way("burgvogt", 1, (1.0, 1.0))).unwrap();
    let after = s.project().clone();
    assert_ne!(
        after.scenes[0].plans[0].cameras,
        before.scenes[0].plans[0].cameras
    );

    s.undo();
    assert_eq!(*s.project(), before);

    s.redo();
    assert_eq!(*s.project(), after);
}

#[test]
fn locked_cameras_refuse_the_way_that_would_carry_them() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);
    let before = s.project().clone();

    let carried = s.edit_plan(shift_way("burgvogt", 1, (1.0, 1.0)));

    assert!(matches!(carried, Err(ServiceError::Locked(Layer::Cameras))));
    assert_eq!(*s.project(), before);
}
