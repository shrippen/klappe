//! Where a scene is shot (DB-51, D-21): its scripted location's shooting location unless it has
//! one of its own; the list of scripted locations writes `orte.toml` at once, one undo step per
//! change; a plan stays on the set it is drawn on.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{BookState, FloorPlan, Location, Place, Project, Scene, SetPlan};
use klappe_services::{Language, LocationPlace, PlaceEdit, ProjectEdit, ServiceError, Session};

const BOOK: &str = "INT. WACHRAUM – NACHT #14#\n\nNebel.\n\n\
EXT. HAFEN – NACHT #23#\n\nWasser.\n\n";

fn location(id: &str, name: &str) -> Location {
    Location {
        id: id.into(),
        name: name.into(),
        profile: Default::default(),
        photos: Vec::new(),
        blocked: Vec::new(),
        site: None,
        set: SetPlan::default(),
    }
}

fn scene(id: &str, number: &str, heading: &str, plans: Vec<FloorPlan>) -> Scene {
    Scene {
        id: id.into(),
        number: number.into(),
        heading: heading.into(),
        state: BookState::InBook,
        plans,
        ..Scene::default()
    }
}

fn place(id: &str, name: &str, location: Option<&str>) -> Place {
    Place {
        id: id.into(),
        name: name.into(),
        variants: Vec::new(),
        location: location.map(str::to_owned),
        group: None,
    }
}

/// WACHRAUM is shot in the lighthouse, where scene 14 has its plan; HAFEN (scene 23) is shot
/// nowhere yet. An unused place SPEICHER is in the list too.
fn make(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.locations = vec![
        location("leuchtturm", "Leuchtturm"),
        location("studio", "Studio 2"),
    ];
    let plan = FloorPlan {
        location: "leuchtturm".into(),
        ..FloorPlan::new("plan-a", "Plan A")
    };
    project.scenes = vec![
        scene("aaaa", "14", "INT. WACHRAUM – NACHT", vec![plan]),
        scene("bbbb", "23", "EXT. HAFEN – NACHT", Vec::new()),
    ];
    klappe_store::save(&dir, &project, Some(BOOK)).unwrap();
    klappe_store::save_places(
        &dir,
        &[
            place("wach", "WACHRAUM", Some("leuchtturm")),
            place("hafen", "HAFEN", None),
            place("speicher", "SPEICHER", None),
        ],
    )
    .unwrap();

    dir
}

fn edit(name: &str, variants: &[&str], location: Option<&str>) -> PlaceEdit {
    PlaceEdit {
        name: name.into(),
        variants: variants.iter().map(|v| (*v).into()).collect(),
        location: location.map(str::to_owned),
        group: None,
    }
}

fn on_disk(dir: &Path, id: &str) -> Place {
    let places = klappe_store::load_places(dir).unwrap();

    places.into_iter().find(|p| p.id == id).unwrap()
}

#[test]
fn a_scene_is_shot_where_its_scripted_location_is() {
    let s = Session::open(&make("shoot-follow")).unwrap();
    let rows = s.overview().scenes;

    assert_eq!(rows[0].location, "leuchtturm");
    assert_eq!(rows[0].place, "WACHRAUM");
    assert!(!rows[0].own_location);
    assert_eq!(rows[1].location, "");
    assert_eq!(rows[1].place, "HAFEN");

    let places = s.overview().places;
    assert_eq!(places[0].location_name, "Leuchtturm");
    assert_eq!(places[0].scenes, ["14"]);
    assert_eq!(places[1].location, "");
}

#[test]
fn a_location_lists_its_scripted_locations() {
    let s = Session::open(&make("shoot-listed")).unwrap();
    let locations = s.overview().locations;

    assert_eq!(
        locations[0].places,
        [LocationPlace {
            id: "wach".into(),
            name: "WACHRAUM".into()
        }]
    );
    assert!(locations[1].places.is_empty());
}

// What `edit_place` would refuse, asked before: the window enables a button on it (#435).
#[test]
fn the_session_says_whether_a_place_takes_an_edit() {
    let mut s = Session::open(&make("shoot-edit-ok")).unwrap();
    s.edit_place(
        "wach",
        &edit("WACHRAUM", &["WACHRAUM 2"], Some("leuchtturm")),
    )
    .unwrap();

    assert!(s.place_edit_ok("wach", &edit("Wachturm", &["WACHRAUM 2"], None)));
    assert!(!s.place_edit_ok("wach", &edit("", &[], None)), "empty");
    assert!(
        !s.place_edit_ok("wach", &edit("hafen", &[], None)),
        "another place's"
    );
    assert!(
        !s.place_edit_ok("wach", &edit("Wachraum 2", &["WACHRAUM 2"], None)),
        "the name is a spelling too"
    );
    assert!(
        !s.place_edit_ok("wach", &edit("Wachturm", &["Wachturm"], None)),
        "a spelling typed twice"
    );
    assert!(
        !s.place_edit_ok("gone", &edit("Wachturm", &[], None)),
        "no such place"
    );
}

#[test]
fn a_scene_shot_nowhere_has_no_plan_until_its_place_gets_a_location() {
    let dir = make("shoot-nowhere");
    let mut s = Session::open(&dir).unwrap();
    s.select_scene("bbbb").unwrap();

    let shot = s.not_shot().unwrap();
    assert_eq!(shot.place_name, "HAFEN");
    assert!(matches!(s.add_plan(""), Err(ServiceError::NotShot)));

    s.edit_place("hafen", &edit("HAFEN", &[], Some("studio")))
        .unwrap();
    assert_eq!(on_disk(&dir, "hafen").location.as_deref(), Some("studio"));
    assert!(
        s.not_shot().is_none(),
        "no plan yet, but shot: Plan anlegen"
    );
    s.add_plan("").unwrap();
    assert_eq!(s.plan().unwrap().location, "studio");

    // Undo takes the step back; the surface writes its entry (`save_answer_step`).
    s.undo();
    s.undo();
    s.save_answer_step().unwrap();
    assert_eq!(on_disk(&dir, "hafen").location, None);
    assert!(s.not_shot().is_some());
}

#[test]
fn a_plan_stays_on_its_set_and_says_so() {
    let dir = make("shoot-elsewhere");
    let mut s = Session::open(&dir).unwrap();
    assert!(s.plan_elsewhere().is_none());

    s.edit_place("wach", &edit("WACHRAUM", &[], Some("studio")))
        .unwrap();
    let elsewhere = s.plan_elsewhere().unwrap();
    assert_eq!(elsewhere.drawn_on, "leuchtturm");
    assert_eq!(elsewhere.shot_at_name, "Studio 2");
    assert_eq!(s.plan().unwrap().location, "leuchtturm");

    s.shoot_scene_at(Some("leuchtturm")).unwrap();
    assert!(s.plan_elsewhere().is_none());
    assert!(s.overview().scenes[0].own_location);
}

#[test]
fn a_rename_keeps_the_name_the_headings_use() {
    let dir = make("shoot-rename");
    let mut s = Session::open(&dir).unwrap();

    s.edit_place("wach", &edit("Wachraum oben", &[], Some("leuchtturm")))
        .unwrap();

    let place = on_disk(&dir, "wach");
    assert_eq!(place.name, "Wachraum oben");
    assert_eq!(place.variants, ["WACHRAUM"]);
    assert!(s.pending_places().is_empty(), "the book asks nothing");
}

#[test]
fn a_name_of_another_place_or_a_missing_location_is_refused() {
    let dir = make("shoot-refused");
    let mut s = Session::open(&dir).unwrap();

    let err = s
        .edit_place("wach", &edit("WACHRAUM", &["hafen"], None))
        .unwrap_err();
    assert!(matches!(err, ServiceError::BadValue { .. }), "{err:?}");
    let err = s
        .edit_place("wach", &edit("WACHRAUM", &[], Some("keller")))
        .unwrap_err();
    assert!(matches!(err, ServiceError::NoLocation(_)), "{err:?}");
    assert_eq!(
        on_disk(&dir, "wach").location.as_deref(),
        Some("leuchtturm")
    );
}

#[test]
fn only_a_place_no_heading_names_goes() {
    let dir = make("shoot-remove");
    let mut s = Session::open(&dir).unwrap();

    let err = s.remove_place("hafen").unwrap_err();
    assert!(
        matches!(err, ServiceError::PlaceInUse { headings: 1 }),
        "{err:?}"
    );

    s.remove_place("speicher").unwrap();
    assert_eq!(klappe_store::load_places(&dir).unwrap().len(), 2);
    s.undo();
    s.save_answer_step().unwrap();
    assert_eq!(on_disk(&dir, "speicher").name, "SPEICHER");
}

#[test]
fn a_new_scene_gets_plan_a_only_where_it_is_shot() {
    let mut s = Session::open(&make("shoot-new")).unwrap();
    let add = |number: &str, heading: &str| ProjectEdit::AddScene {
        number: number.into(),
        heading: heading.into(),
        location: None,
    };

    s.edit_project(add("15", "INT. WACHRAUM – TAG")).unwrap();
    s.edit_project(add("24", "EXT. HAFEN – TAG")).unwrap();

    let scenes = &s.project().scenes;
    assert_eq!(scenes[2].plans[0].location, "leuchtturm");
    assert!(scenes[3].plans.is_empty());
}

#[test]
fn choosing_the_place_s_own_location_keeps_none_of_its_own() {
    let mut s = Session::open(&make("shoot-same")).unwrap();

    s.shoot_scene_at(Some("studio")).unwrap();
    s.shoot_scene_at(Some("leuchtturm")).unwrap();

    assert_eq!(s.project().scenes[0].location, None);
    assert!(!s.overview().scenes[0].own_location);
}

fn remove(s: &mut Session, id: &str) {
    s.edit_project(ProjectEdit::RemoveLocation { id: id.into() })
        .unwrap();
}

/// Scene 23 (HAFEN) is shot at the lighthouse by its own choice too.
fn make_own(name: &str) -> Session {
    let mut s = Session::open(&make(name)).unwrap();
    s.select_scene("bbbb").unwrap();
    s.shoot_scene_at(Some("leuchtturm")).unwrap();
    s.select_scene("aaaa").unwrap();

    s
}

#[test]
fn a_used_location_goes_and_frees_its_places_scenes_and_plans() {
    let dir = make("shoot-remove-used");
    let mut s = Session::open(&dir).unwrap();

    remove(&mut s, "leuchtturm");

    assert!(s.project().location("leuchtturm").is_none());
    assert_eq!(on_disk(&dir, "wach").location, None);
    assert!(s.project().scenes[0].plans.is_empty());
    assert_eq!(s.overview().scenes[0].location, "");
    assert_eq!(s.places()[0].location, None);
}

#[test]
fn a_scene_loses_its_own_location_when_it_goes() {
    let mut s = make_own("shoot-remove-own");

    remove(&mut s, "leuchtturm");

    assert_eq!(s.project().scenes[1].location, None);
    assert_eq!(s.overview().scenes[1].location, "");
}

#[test]
fn a_place_pointing_elsewhere_keeps_its_location() {
    let dir = make("shoot-remove-other");
    let mut s = Session::open(&dir).unwrap();
    s.edit_place("hafen", &edit("HAFEN", &[], Some("studio")))
        .unwrap();

    remove(&mut s, "leuchtturm");

    assert_eq!(on_disk(&dir, "hafen").location.as_deref(), Some("studio"));
}

#[test]
fn undo_brings_back_the_location_its_links_and_plans() {
    let mut s = make_own("shoot-remove-undo");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("shoot-remove-undo");
    let before = s.project().clone();

    remove(&mut s, "leuchtturm");
    s.undo();
    s.save_answer_step().unwrap();

    assert_eq!(s.project(), &before);
    assert_eq!(
        on_disk(&dir, "wach").location.as_deref(),
        Some("leuchtturm")
    );
    assert_eq!(s.places()[0].location.as_deref(), Some("leuchtturm"));
    assert_eq!(s.overview().scenes[0].location, "leuchtturm");

    s.redo();
    s.save_answer_step().unwrap();

    assert!(s.project().location("leuchtturm").is_none());
    assert_eq!(on_disk(&dir, "wach").location, None);
}

#[test]
fn one_undo_step_takes_the_whole_removal_back() {
    let mut s = make_own("shoot-remove-step");
    let steps = s.undo_step().map(str::to_owned);

    remove(&mut s, "leuchtturm");
    assert_eq!(s.undo_step(), Some("RemoveLocation"));

    s.undo();
    assert_eq!(s.undo_step().map(str::to_owned), steps);
}

#[test]
fn the_question_counts_what_changes() {
    let s = make_own("shoot-question");

    let removal = s.location_removal("leuchtturm").unwrap();

    assert_eq!(removal.places, 1);
    assert_eq!(removal.scenes, 2);
    assert_eq!(removal.plans.len(), 1);
    assert_eq!(removal.plans[0].scene, "14");
    assert_eq!(removal.plans[0].plan, "Plan A");
}

#[test]
fn the_question_of_an_unused_location_counts_nothing() {
    let s = Session::open(&make("shoot-question-none")).unwrap();

    let removal = s.location_removal("studio").unwrap();

    assert_eq!((removal.places, removal.scenes), (0, 0));
    assert!(removal.plans.is_empty());
    assert!(s.location_removal("nirgends").is_none());
}

#[test]
fn the_question_names_the_changes_in_words() {
    let s = make_own("shoot-question-text");
    let removal = s.location_removal("leuchtturm").unwrap();

    assert_eq!(
        removal.question(Language::German, "Leuchtturm"),
        "Drehort Leuchtturm löschen? 1 Spielort und 2 Szenen verlieren ihren Drehort. \
         1 Plan (Szene 14, Plan A) wird mit gelöscht. Rückgängig mit Strg+Z."
    );
    assert_eq!(
        removal.question(Language::English, "Leuchtturm"),
        "Delete location Leuchtturm? 1 scripted location and 2 scenes lose their location. \
         1 plan (scene 14, Plan A) is deleted too. Undo with Ctrl+Z."
    );

    let one_scene = klappe_services::LocationRemoval {
        scenes: 1,
        ..Default::default()
    };
    assert_eq!(
        one_scene.question(Language::German, "Studio 2"),
        "Drehort Studio 2 löschen? 1 Szene verliert ihren Drehort. Rückgängig mit Strg+Z."
    );
    let one_place = klappe_services::LocationRemoval {
        places: 1,
        ..Default::default()
    };
    assert_eq!(
        one_place.question(Language::German, "Studio 2"),
        "Drehort Studio 2 löschen? 1 Spielort verliert seinen Drehort. Rückgängig mit Strg+Z."
    );

    let none = s.location_removal("studio").unwrap();
    assert_eq!(
        none.question(Language::German, "Studio 2"),
        "Drehort Studio 2 löschen?"
    );
}

#[test]
fn a_group_is_derived_from_the_name_and_can_be_set_by_hand() {
    let dir = make("shoot-group");
    let mut s = Session::open(&dir).unwrap();
    let with_group = |group: &str| PlaceEdit {
        group: Some(group.into()),
        ..edit("WACHRAUM – OG", &[], Some("leuchtturm"))
    };

    s.edit_place("wach", &with_group("")).unwrap();
    let row = &s.overview().places[0];
    assert_eq!(
        (row.derived_group.as_str(), row.group.as_str()),
        ("WACHRAUM", "")
    );
    assert_eq!(on_disk(&dir, "wach").group, None);

    s.edit_place("wach", &with_group(" Turm  Wache ")).unwrap();
    let row = &s.overview().places[0];
    assert_eq!(
        (row.derived_group.as_str(), row.group.as_str()),
        ("WACHRAUM", "Turm Wache")
    );
    assert_eq!(on_disk(&dir, "wach").group.as_deref(), Some("Turm Wache"));

    s.edit_place("wach", &with_group("")).unwrap();
    assert_eq!(on_disk(&dir, "wach").group, None);
    assert_eq!(s.overview().places[0].group, "");
}
