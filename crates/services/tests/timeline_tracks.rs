//! Which row of the timeline holds what: lane, layer, and the element a track belongs to.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{track_of, PlanEdit, Point, Role, Session, TrackKind, Visibility};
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
    assert_eq!(layer(TrackKind::Cut), "cameras");
    assert_eq!(layer(TrackKind::Figure), "figures");
    assert_eq!(layer(TrackKind::Camera), "cameras");
    assert_eq!(layer(TrackKind::Light), "lights");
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
    assert_eq!(
        own(Source::Object("o".into())),
        Some((TrackKind::Object, "o".into()))
    );
    assert_eq!(
        own(Source::ObjectMark {
            object: "o".into(),
            index: 1
        }),
        Some((TrackKind::Object, "o".into()))
    );
}

/// A set object with a way has a row like a figure's (LH-24): named after the object, its
/// marks numbered, the walk between them a span, on the set's layer. Hiding the row hides
/// the way and its marks in the plan; the object stays with the set.
#[test]
fn an_object_with_a_way_has_a_row() {
    let mut s = open();
    let pillars = |s: &Session| {
        s.tracks()
            .into_iter()
            .filter(|t| t.kind == TrackKind::Object)
            .collect::<Vec<_>>()
    };
    assert!(pillars(&s).is_empty());
    s.set_time(0.0);
    s.edit_plan(PlanEdit::AddObjectMark {
        object: "saeule-1".into(),
        at: Point::new(6.0, 11.0),
    })
    .unwrap();

    let rows = pillars(&s);
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!((row.id.as_str(), row.name.as_str()), ("saeule-1", "Säule"));
    assert_eq!(row.layer, "set");
    let texts: Vec<&str> = row.markers.iter().map(|m| m.text.as_str()).collect();
    assert_eq!(texts, vec!["Säule 1", "Säule 2"]);
    assert_eq!(row.segments.len(), 1);
    assert_eq!(row.segments[0].from_s, 0.0);
    assert!(row.shown);

    let count = |s: &Session, role: Role| {
        s.display_list()
            .items
            .iter()
            .filter(|i| i.role == role)
            .filter(|i| match &i.source {
                Some(Source::Object(id) | Source::ObjectMark { object: id, .. }) => {
                    id == "saeule-1"
                }
                _ => false,
            })
            .count()
    };
    let marks = |s: &Session| {
        s.display_list()
            .items
            .iter()
            .filter(|i| matches!(&i.source, Some(Source::ObjectMark { .. })))
            .count()
    };
    assert_eq!(marks(&s), 2);
    assert_eq!(count(&s, Role::Object), 1);

    s.set_track("saeule-1", Visibility::Hidden);

    assert!(!pillars(&s)[0].shown);
    assert_eq!(marks(&s), 0);
    assert_eq!(count(&s, Role::Object), 1);
}

/// With the lamp's track hidden the lamp goes, and its grips with it.
#[test]
fn a_hidden_lamps_grips_go() {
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
    assert_eq!(count(&s, Role::Handle), 0);
}
