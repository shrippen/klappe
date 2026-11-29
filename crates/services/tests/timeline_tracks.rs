//! Which row of the timeline holds what: lane, layer, and the element a track belongs to.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{track_of, Role, Session, TrackKind, Visibility};
use klappe_stellprobe::{LightGrip, Source};

fn open() -> Session {
    Session::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"))
        .unwrap()
}

/// The lanes are numbered from 1; the lock that holds a row is its layer's (a light's: the lights').
#[test]
fn tracks_name_their_lane_and_layer() {
    let tracks = open().tracks();
    let layer = |kind| tracks.iter().find(|t| t.kind == kind).unwrap().layer;
    let lanes: Vec<_> = tracks.iter().filter_map(|t| t.lane).collect();

    assert_eq!(lanes, vec![1, 2]);
    assert_eq!(layer(TrackKind::Cut), Some("cameras"));
    assert_eq!(layer(TrackKind::Figure), Some("figures"));
    assert_eq!(layer(TrackKind::Camera), Some("cameras"));
    assert_eq!(layer(TrackKind::Light), Some("lights"));
}

/// A grip or mark belongs to the track of its element; a wall to none.
#[test]
fn an_element_names_its_track() {
    let own = |source: Source| track_of(&source).map(|(k, id)| (k, id.to_owned()));

    assert_eq!(
        own(Source::Light("l".into())),
        Some((TrackKind::Light, "l".into()))
    );
    assert_eq!(
        own(Source::LightGrip {
            light: "l".into(),
            grip: LightGrip::Beam
        }),
        Some((TrackKind::Light, "l".into()))
    );
    assert_eq!(
        own(Source::Mark {
            character: "c".into(),
            index: 2
        }),
        Some((TrackKind::Figure, "c".into()))
    );
    assert_eq!(
        own(Source::Camera("a".into())),
        Some((TrackKind::Camera, "a".into()))
    );
    assert_eq!(own(Source::Wall(0)), None);
    assert_eq!(own(Source::Object("o".into())), None);
}

/// With the lamp's track hidden the lamp goes, its grips stay (as they always did).
#[test]
fn a_hidden_lamps_grips_stay() {
    let mut s = open();
    let lamp = Source::Light("led-1".into());
    let count = |s: &Session, role: Role| {
        s.display_list_for(Some(&lamp))
            .items
            .iter()
            .filter(|i| i.role == role)
            .count()
    };
    assert!(count(&s, Role::Light) > 0);
    assert!(count(&s, Role::Handle) > 0);

    s.set_track("led-1", Visibility::Hidden);

    assert_eq!(count(&s, Role::Light), 0);
    assert!(count(&s, Role::Handle) > 0);
}
