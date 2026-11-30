//! A location is a room or the open air (D-58): the edit carries it, undo takes it back, and a
//! location made from an `EXT.` scripted location starts outdoors.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::Project;
use klappe_services::{PlaceChoice, ProjectEdit, Session, Venue};

const BOOK: &str = "EXT. HOF - NACHT #1#\n\nEin Hund.\n\nAUSSEN HOF - TAG #2#\n\nStille.\n\n\
INT. SÄNGERSAAL - TAG #3#\n\nAnna.\n\nEXT. SÄNGERSAAL - NACHT #4#\n\nRegen.\n\n\
INT./EXT. AUTO - TAG #5#\n\nFahrt.\n\nEXT. WIESE - TAG #6#\n\nWind.\n\n";

fn open(name: &str, book: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    klappe_store::save(&dir, &Project::new("Test"), Some(book)).unwrap();

    Session::open(&dir).unwrap()
}

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn add(venue: Venue) -> ProjectEdit {
    ProjectEdit::AddLocation {
        name: "Burghof".into(),
        venue,
        width_m: 20.0,
        depth_m: 15.0,
        wall_height_m: 2.6,
        site: None,
    }
}

fn edit(id: &str, venue: Venue) -> ProjectEdit {
    ProjectEdit::EditLocation {
        id: id.into(),
        name: "Burghof".into(),
        venue,
        width_m: 20.0,
        depth_m: 15.0,
        wall_height_m: 2.6,
        site: None,
    }
}

#[test]
fn a_location_is_added_and_edited_outdoors_and_undone() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("venue-edit");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Test", klappe_services::Language::German).unwrap();

    s.edit_project(add(Venue::Outdoor)).unwrap();
    let venue = |s: &Session| s.project().location("burghof").unwrap().set.venue;
    assert_eq!(venue(&s), Venue::Outdoor);
    assert_eq!(s.overview().locations[0].venue, Venue::Outdoor);

    s.edit_project(edit("burghof", Venue::Indoor)).unwrap();
    assert_eq!(venue(&s), Venue::Indoor);
    s.edit_project(edit("burghof", Venue::Outdoor)).unwrap();
    assert_eq!(venue(&s), Venue::Outdoor);

    s.undo();
    assert_eq!(venue(&s), Venue::Indoor);
    s.undo();
    assert_eq!(venue(&s), Venue::Outdoor);
}

#[test]
fn an_example_location_is_a_room() {
    let s = Session::open(&example()).unwrap();

    assert_eq!(s.project().locations[0].set.venue, Venue::Indoor);
}

#[test]
fn a_new_location_starts_outdoors_when_every_heading_is_exterior() {
    let mut s = open("venue-preset", BOOK);
    for name in ["HOF", "SÄNGERSAAL", "AUTO", "WIESE"] {
        s.resolve_place(name, PlaceChoice::Create).unwrap();
    }
    let id = |name: &str| {
        let place = s.places().iter().find(|p| p.name == name);

        place.unwrap().id.clone()
    };

    assert_eq!(s.new_venue(&id("HOF")), Venue::Outdoor);
    assert_eq!(s.new_venue(&id("WIESE")), Venue::Outdoor);
    // INT. and EXT. mixed, INT./EXT.
    assert_eq!(s.new_venue(&id("SÄNGERSAAL")), Venue::Indoor);
    assert_eq!(s.new_venue(&id("AUTO")), Venue::Indoor);
}

#[test]
fn a_new_location_for_the_scene_on_view_follows_its_heading() {
    let mut s = open("venue-scene", BOOK);
    let scenes: Vec<(String, String)> = s
        .project()
        .scenes
        .iter()
        .map(|sc| (sc.id.clone(), sc.heading.clone()))
        .collect();

    for (id, heading) in scenes {
        s.select_scene(&id).unwrap();
        let outdoor = heading.starts_with("EXT.") || heading.starts_with("AUSSEN");

        assert_eq!(s.new_venue("") == Venue::Outdoor, outdoor, "{heading}");
    }
}

/// Outdoors the room height is not used: whatever the edit carries is neither checked nor
/// stored, so an empty form field cannot block saving and the stored height stays.
#[test]
fn an_outdoor_location_ignores_the_room_height() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("venue-height");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Test", klappe_services::Language::German).unwrap();
    let with_height = |mut edit: ProjectEdit, height_m: f64| {
        match &mut edit {
            ProjectEdit::AddLocation { wall_height_m, .. }
            | ProjectEdit::EditLocation { wall_height_m, .. } => *wall_height_m = height_m,
            _ => {}
        }

        edit
    };
    let height = |s: &Session| s.project().location("burghof").unwrap().set.wall_height_m;

    s.edit_project(with_height(add(Venue::Outdoor), f64::NAN))
        .unwrap();
    assert_eq!(height(&s), 2.6);

    s.edit_project(with_height(edit("burghof", Venue::Indoor), 3.1))
        .unwrap();
    s.edit_project(with_height(edit("burghof", Venue::Outdoor), 0.0))
        .unwrap();
    assert_eq!(height(&s), 3.1);

    // A room still checks it.
    assert!(s
        .edit_project(with_height(edit("burghof", Venue::Indoor), 0.0))
        .is_err());
}
