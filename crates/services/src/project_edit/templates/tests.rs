#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_model::Gaze;

use super::*;

const PILLAR: &str = "saeule-1";

/// The example project, the pillar on a way of one mark at `at` carried by `carrier`.
fn example(at: Point, carrier: &str) -> (Project, String, String) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let mut project = klappe_store::load(&dir).unwrap().project;
    let scene = project.scenes[0].id.clone();
    let plan = &mut project.scenes[0].plans[0];
    let id = plan.id.clone();
    plan.object_tracks = vec![ObjectTrack {
        object: PILLAR.into(),
        marks: vec![ObjectMark {
            at_s: 0.0,
            at,
            rotation_deg: 0.0,
            hold_s: 0.0,
            carried_by: Some(carrier.into()),
        }],
    }];

    (project, scene, id)
}

/// A carrier that is no figure of the plan (a dangling id, which loads without error) is
/// dropped when filed, as a camera following such a figure follows none.
#[test]
fn a_carrier_off_the_plan_is_dropped() {
    let (mut project, scene, plan) = example(Point::new(6.0, 4.0), "niemand");

    save(&mut project, &scene, &plan, "Ohne Träger").unwrap();

    let way = &project.templates[0].object_tracks[0];
    assert_eq!(way.object, PILLAR);
    assert_eq!(way.marks[0].carried_by, None);
}

/// An object id of a template names nothing on the plan it is put on: dropped.
#[test]
fn a_gaze_at_an_object_is_not_placed() {
    let object = GazeTarget::Object {
        id: "saeule-1".into(),
    };

    assert_eq!(placed_target(&object, (1.0, 1.0), &[], &[]), None);
    assert_eq!(
        placed_target(&GazeTarget::Way, (1.0, 1.0), &[], &[]),
        Some(GazeTarget::Way)
    );
}

/// An object's id means nothing in another set: a gaze at the pillar is filed as the free
/// point where the pillar stands, like one on that place.
#[test]
fn a_gaze_at_an_object_is_filed_as_its_place() {
    let (mut project, scene, plan) = example(Point::new(6.0, 4.0), "burgvogt");
    let pillar = project.locations[0]
        .set
        .objects
        .iter()
        .find(|o| o.id == PILLAR)
        .unwrap()
        .at;
    let track = &mut project.scenes[0].plans[0].figures[0];
    track.gaze = vec![
        Gaze {
            at_s: 1.0,
            target: GazeTarget::Object { id: PILLAR.into() },
        },
        Gaze {
            at_s: 2.0,
            target: GazeTarget::Point { at: pillar },
        },
    ];
    project.scenes[0].plans[0].object_tracks.clear();

    save(&mut project, &scene, &plan, "Blick").unwrap();

    let gaze = &project.templates[0].figures[0].gaze;
    assert_eq!(gaze.len(), 2);
    assert_eq!(gaze[0].target, gaze[1].target);
}

/// A way that would leave the bounds of a template where it is put down is refused, like
/// a figure's mark: the pillar 500 m left of the figures, put down 495 m further left.
#[test]
fn a_way_beyond_the_bounds_is_refused() {
    let (mut project, scene, plan) = example(Point::new(-500.0, 4.0), "burgvogt");
    save(&mut project, &scene, &plan, "Säule").unwrap();
    let id = project.templates[0].id.clone();
    let far = klappe_model::MAX_SET_M;
    let way = project.templates[0].object_tracks[0].marks[0].at;
    let at = Point::new(-far - way.x_m - 1.0, 0.0);
    project.scenes[0].plans[0].object_tracks.clear();
    let before = project.clone();

    let figures_far = project.templates[0]
        .figures
        .iter()
        .flat_map(|f| &f.marks)
        .any(|m| (m.at.x_m + at.x_m).abs() > far);
    assert!(!figures_far, "only the way may be out of bounds here");
    assert!(place(&mut project, (&scene, &plan), &id, at).is_err());
    assert_eq!(project, before);
}
