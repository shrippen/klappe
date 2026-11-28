//! A new shot beside the others (Q3-07, Q3-12), on the example project: lanes of the cut,
//! the dialog's check and one undo step for a named shot.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{Layer, Lock, ServiceError, Session, TrackKind, Visibility};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn open() -> Session {
    Session::open(&example()).unwrap()
}

/// Q3-12: a shot over another one is on a lane of its own, so none is hidden (LH-61).
#[test]
fn overlapping_shots_have_a_lane_each_in_the_timeline() {
    let mut s = open();
    s.set_time(0.0);
    s.add_shot_named(None, "", "").unwrap();

    let lanes: Vec<_> = s
        .tracks()
        .into_iter()
        .filter(|t| t.kind == TrackKind::Cut)
        .collect();

    let shown: usize = lanes.iter().map(|t| t.segments.len()).sum();
    assert_eq!(shown, 6);
    for lane in &lanes {
        for (i, a) in lane.segments.iter().enumerate() {
            for b in &lane.segments[i + 1..] {
                assert!(a.to_s <= b.from_s || b.to_s <= a.from_s, "{lane:?}");
            }
        }
    }
}

/// Q3-07: the shot and its names are one undo step; nothing is made before.
#[test]
fn a_named_shot_is_one_undo_step() {
    let mut s = open();

    let id = s.add_shot_named(None, "Auftritt", "Sie kommt").unwrap();

    let row = s.shots().into_iter().find(|r| r.id == id).unwrap();
    assert_eq!(
        (row.short_name.as_str(), row.description.as_str()),
        ("Auftritt", "Sie kommt")
    );

    s.undo();
    assert_eq!(s.shots().len(), 5);
    assert!(!s.can_undo());
}

/// The dialog asks before it opens: a shot that will be refused is known beforehand.
#[test]
fn a_refused_new_shot_is_known_before_it_is_made() {
    let mut s = open();
    assert!(s.can_add_shot(None).is_ok());

    s.set_lock(Layer::Cameras, Lock::Locked);

    assert!(matches!(
        s.can_add_shot(None),
        Err(ServiceError::Locked(Layer::Cameras))
    ));
    assert!(!s.can_undo());
}

/// The eye of a cut lane works like the others' (Kante offers no row without one).
#[test]
fn a_cut_lane_can_be_hidden() {
    let mut s = open();
    let cut = |s: &Session| -> Vec<bool> {
        s.tracks()
            .into_iter()
            .filter(|t| t.kind == TrackKind::Cut)
            .map(|t| t.shown)
            .collect()
    };
    assert_eq!(cut(&s), vec![true, true]);

    s.set_track("cut-2", Visibility::Hidden);

    assert_eq!(cut(&s), vec![true, false]);
}

/// A hidden lane is forgotten with the lane: a later overlap makes a new, shown `cut-2`.
#[test]
fn a_new_lane_is_not_hidden_by_an_old_one() {
    let mut s = open();
    let lanes = |s: &Session| -> Vec<bool> {
        s.tracks()
            .into_iter()
            .filter(|t| t.kind == TrackKind::Cut)
            .map(|t| t.shown)
            .collect()
    };
    s.set_track("cut-2", Visibility::Hidden);
    let overlapping = s.shots().into_iter().find(|r| r.id == "s12-2").unwrap().id;
    s.delete_shot(&overlapping).unwrap();
    assert_eq!(lanes(&s).len(), 1);

    s.undo();

    assert_eq!(lanes(&s), vec![true, true]);
}
