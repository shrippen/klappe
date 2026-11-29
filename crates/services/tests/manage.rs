//! Projects, scenes, locations and characters (LH-01 to LH-03), on a copy of the example
//! project: scene `m4djbtj6` ("12") at `saengersaal`, characters `elisabeth` and `burgvogt`
//! (both in Plan A).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    Field, FigureColor, Language, ProjectEdit, ScriptLanguage, ServiceError, Session,
};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        std::fs::copy(entry.path(), target).unwrap();
    }
}

fn open(name: &str) -> Session {
    let dir = scratch(name);
    copy_dir(&example(), &dir);
    Session::open(&dir).unwrap()
}

fn add_scene(number: &str, location: &str) -> ProjectEdit {
    ProjectEdit::AddScene {
        number: number.into(),
        heading: "INT. HOF – NACHT".into(),
        location: Some(location.into()),
    }
}

fn add_location(name: &str) -> ProjectEdit {
    ProjectEdit::AddLocation {
        name: name.into(),
        venue: klappe_services::Venue::Indoor,
        width_m: 8.0,
        depth_m: 5.5,
        wall_height_m: 2.6,
        site: None,
    }
}

fn add_character(name: &str, short: &str) -> ProjectEdit {
    ProjectEdit::AddCharacter {
        name: name.into(),
        short: short.into(),
        color: FigureColor::Green,
        group: None,
        size_m: None,
    }
}

/// The id of the scene with `number`.
fn id_of(s: &Session, number: &str) -> String {
    let scene = s.project().scenes.iter().find(|x| x.number == number);

    scene.unwrap().id.clone()
}

fn scene_ids(s: &Session) -> Vec<String> {
    s.project().scenes.iter().map(|x| x.id.clone()).collect()
}

#[test]
fn creates_a_project_in_a_missing_folder() {
    let dir = scratch("manage-create");

    let s = Session::create(&dir, "  Neue Burg ", Language::German).unwrap();

    assert_eq!(s.project().title, "Neue Burg");
    assert!(s.project().scenes.is_empty());
    assert!(!s.is_dirty());
    assert_eq!(Session::open(&dir).unwrap().project(), s.project());
}

#[test]
fn a_new_project_takes_the_surface_language() {
    for (language, want) in [
        (Language::German, ScriptLanguage::De),
        (Language::English, ScriptLanguage::En),
    ] {
        let dir = scratch("manage-create-language");
        let s = Session::create(&dir, "Film", language).unwrap();

        assert_eq!(s.project().script.language, Some(want));
        let saved = std::fs::read_to_string(dir.join("projekt.toml")).unwrap();
        assert!(
            saved.contains(&format!("language = \"{}\"", want.name())),
            "{saved}"
        );
        assert_eq!(
            Session::open(&dir).unwrap().project().script.language,
            Some(want)
        );
    }
}

#[test]
fn creates_a_project_in_an_empty_folder() {
    let dir = scratch("manage-create-empty");
    std::fs::create_dir_all(&dir).unwrap();

    assert!(Session::create(&dir, "Film", Language::German).is_ok());
}

#[test]
fn create_refuses_a_folder_with_files() {
    let dir = scratch("manage-create-full");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("notizen.txt"), "x").unwrap();

    let err = Session::create(&dir, "Film", Language::German).unwrap_err();

    assert!(matches!(err, ServiceError::NotEmpty(p) if p == dir));
    assert!(!dir.join("projekt.toml").exists());
}

#[test]
fn create_refuses_an_empty_title() {
    let err = Session::create(&scratch("manage-create-title"), "  ", Language::German).unwrap_err();

    assert!(matches!(
        err,
        ServiceError::BadValue {
            field: Field::Title,
            ..
        }
    ));
}

#[test]
fn adds_a_scene_with_an_empty_plan() {
    let mut s = open("manage-add-scene");

    s.edit_project(add_scene("13", "saengersaal")).unwrap();

    let scene = s.project().scene(&id_of(&s, "13")).unwrap();
    assert_eq!(scene.number, "13");
    assert_eq!(scene.heading, "INT. HOF – NACHT");
    assert_eq!(scene.location, Some("saengersaal".to_owned()));
    assert_eq!(scene.plans.len(), 1);
    assert_eq!(scene.plans[0].name, "Plan A");
    assert!(scene.plans[0].figures.is_empty());
    assert!(s.is_dirty());
}

#[test]
fn a_number_is_taken_once_whatever_its_case() {
    let mut s = open("manage-number-taken");

    let err = s.edit_project(add_scene("12", "saengersaal")).unwrap_err();
    assert!(matches!(err, ServiceError::NumberTaken(n) if n == "12"));

    s.edit_project(add_scene("12A", "saengersaal")).unwrap();
    let err = s.edit_project(add_scene("12a", "saengersaal")).unwrap_err();
    assert!(matches!(err, ServiceError::NumberTaken(_)));
}

#[test]
fn a_scene_needs_a_number_and_a_known_location() {
    let mut s = open("manage-scene-bad");

    let err = s.edit_project(add_scene("  ", "saengersaal")).unwrap_err();
    assert!(matches!(
        err,
        ServiceError::BadValue {
            field: Field::Number,
            ..
        }
    ));

    let err = s.edit_project(add_scene("13", "nirgends")).unwrap_err();
    assert!(matches!(err, ServiceError::NoLocation(id) if id == "nirgends"));

    assert!(!s.is_dirty());
}

#[test]
fn changing_the_heading_keeps_the_number() {
    let mut s = open("manage-heading");

    s.edit_project(ProjectEdit::EditScene {
        id: "m4djbtj6".into(),
        number: "12".into(),
        heading: " INT. SÄNGERSAAL – NACHT ".into(),
        location: Some("saengersaal".into()),
        sun: None,
    })
    .unwrap();

    let scene = s.project().scene("m4djbtj6").unwrap();
    assert_eq!(scene.number, "12");
    assert_eq!(scene.heading, "INT. SÄNGERSAAL – NACHT");
    // The script's scene 12 still finds the plan: its lines are linked.
    assert!(!s.script_lines().is_empty());
}

#[test]
fn renumbers_a_scene_but_not_onto_another() {
    let mut s = open("manage-renumber");
    s.edit_project(add_scene("13", "saengersaal")).unwrap();
    let id = id_of(&s, "13");

    let err = s
        .edit_project(ProjectEdit::EditScene {
            id: id.clone(),
            number: "12".into(),
            heading: "x".into(),
            location: Some("saengersaal".into()),
            sun: None,
        })
        .unwrap_err();
    assert!(matches!(err, ServiceError::NumberTaken(_)));

    s.edit_project(ProjectEdit::EditScene {
        id: id.clone(),
        number: "14".into(),
        heading: "x".into(),
        location: Some("saengersaal".into()),
        sun: None,
    })
    .unwrap();

    // The id stays: it is a file name.
    assert_eq!(s.project().scene(&id).unwrap().number, "14");
}

#[test]
fn edits_a_scene_and_moves_it_in_one_undo_step() {
    let mut s = open("manage-move");
    s.edit_project(add_location("Burghof")).unwrap();

    s.edit_project(ProjectEdit::EditScene {
        id: "m4djbtj6".into(),
        number: "13".into(),
        heading: "EXT. BURGHOF".into(),
        location: Some("burghof".into()),
        sun: None,
    })
    .unwrap();
    let scene = s.project().scene("m4djbtj6").unwrap();
    assert_eq!(scene.number, "13");
    assert_eq!(scene.location, Some("burghof".to_owned()));

    s.undo();
    let scene = s.project().scene("m4djbtj6").unwrap();
    assert_eq!(scene.number, "12");
    assert_eq!(scene.heading, "INT. SÄNGERSAAL – TAG");
    assert_eq!(scene.location, None);

    let err = s
        .edit_project(ProjectEdit::EditScene {
            id: "m4djbtj6".into(),
            number: "12".into(),
            heading: "x".into(),
            location: Some("nirgends".into()),
            sun: None,
        })
        .unwrap_err();
    assert!(matches!(err, ServiceError::NoLocation(_)));
    assert_eq!(
        s.project().scene("m4djbtj6").unwrap().heading,
        "INT. SÄNGERSAAL – TAG"
    );
}

#[test]
fn removes_a_scene_and_undoes() {
    let mut s = open("manage-remove-scene");

    s.edit_project(ProjectEdit::RemoveScene {
        id: "m4djbtj6".into(),
    })
    .unwrap();
    assert!(s.project().scenes.is_empty());
    assert!(s.scene().is_none());

    s.undo();
    assert_eq!(scene_ids(&s), ["m4djbtj6"]);
    assert!(s.scene().is_some());

    let err = s
        .edit_project(ProjectEdit::RemoveScene { id: "x".into() })
        .unwrap_err();
    assert!(matches!(err, ServiceError::NoScene(_)));
}

#[test]
fn the_view_stays_on_its_scene() {
    let mut s = open("manage-view");
    // Sorts before m4djbtj6: the current scene moves down the list.
    s.edit_project(add_scene("2", "saengersaal")).unwrap();
    assert_eq!(s.scene().unwrap().id, "m4djbtj6");

    s.undo();
    assert_eq!(s.scene().unwrap().id, "m4djbtj6");

    s.redo();
    assert_eq!(s.scene().unwrap().id, "m4djbtj6");
}

#[test]
fn removing_the_scene_on_view_leaves_a_valid_view() {
    let mut s = open("manage-view-gone");
    s.edit_project(add_scene("13", "saengersaal")).unwrap();

    s.edit_project(ProjectEdit::RemoveScene {
        id: "m4djbtj6".into(),
    })
    .unwrap();

    assert_eq!(s.scene().unwrap().number, "13");
    assert!(s.plan().is_some());
}

#[test]
fn adds_a_location_with_an_id_from_its_name() {
    let mut s = open("manage-add-location");

    s.edit_project(add_location("Große Halle")).unwrap();
    s.edit_project(add_location("Grosse Halle")).unwrap();

    let ids: Vec<_> = s
        .project()
        .locations
        .iter()
        .map(|l| l.id.as_str())
        .collect();
    assert_eq!(ids, ["grosse-halle", "grosse-halle-2", "saengersaal"]);

    let hall = s.project().location("grosse-halle").unwrap();
    assert_eq!(hall.name, "Große Halle");
    assert_eq!((hall.set.width_m, hall.set.depth_m), (8.0, 5.5));
    assert!(hall.set.walls.is_empty());
}

#[test]
fn a_location_gets_a_name_and_a_size() {
    let mut s = open("manage-location-bad");

    let err = s.edit_project(add_location(" ")).unwrap_err();
    assert!(matches!(
        err,
        ServiceError::BadValue {
            field: Field::Name,
            ..
        }
    ));

    for (width_m, depth_m, field) in [
        (0.0, 5.0, Field::Width),
        (5.0, -1.0, Field::Depth),
        (f64::NAN, 5.0, Field::Width),
        (5.0, f64::INFINITY, Field::Depth),
        (5000.0, 5.0, Field::Width),
    ] {
        let err = s
            .edit_project(ProjectEdit::AddLocation {
                name: "Halle".into(),
                venue: klappe_services::Venue::Indoor,
                width_m,
                depth_m,
                wall_height_m: 2.6,
                site: None,
            })
            .unwrap_err();
        assert!(matches!(err, ServiceError::BadValue { field: f, .. } if f == field));
    }

    assert_eq!(s.project().locations.len(), 1);
}

#[test]
fn renames_and_resizes_a_location_keeping_id_and_set() {
    let mut s = open("manage-edit-location");
    let walls = s.project().location("saengersaal").unwrap().set.walls.len();

    s.edit_project(ProjectEdit::EditLocation {
        id: "saengersaal".into(),
        name: "Rittersaal".into(),
        venue: klappe_services::Venue::Indoor,
        width_m: 22.0,
        depth_m: 14.0,
        wall_height_m: 3.2,
        site: None,
    })
    .unwrap();

    let l = s.project().location("saengersaal").unwrap();
    assert_eq!(l.name, "Rittersaal");
    assert_eq!((l.set.width_m, l.set.depth_m), (22.0, 14.0));
    assert_eq!(l.set.wall_height_m, 3.2);
    assert_eq!(l.set.walls.len(), walls);

    s.undo();
    assert_eq!(
        s.project().location("saengersaal").unwrap().name,
        "Sängersaal"
    );
}

#[test]
fn a_location_in_use_goes_and_comes_back_with_undo() {
    let mut s = open("manage-location-in-use");
    let before = s.project().clone();

    s.edit_project(ProjectEdit::RemoveLocation {
        id: "saengersaal".into(),
    })
    .unwrap();
    assert!(s.project().location("saengersaal").is_none());

    s.undo();
    assert_eq!(s.project(), &before);
}

#[test]
fn an_unused_location_goes_and_comes_back_with_undo() {
    let mut s = open("manage-location-remove");
    s.edit_project(add_location("Burghof")).unwrap();

    s.edit_project(ProjectEdit::RemoveLocation {
        id: "burghof".into(),
    })
    .unwrap();
    assert!(s.project().location("burghof").is_none());

    s.undo();
    assert!(s.project().location("burghof").is_some());

    s.redo();
    assert!(s.project().location("burghof").is_none());
}

#[test]
fn every_change_undoes_redoes_and_marks_dirty() {
    let mut s = open("manage-undo");
    assert!(!s.can_undo());

    s.edit_project(add_location("Burghof")).unwrap();
    s.edit_project(add_character("Graf", "G")).unwrap();
    s.edit_project(add_scene("13", "burghof")).unwrap();
    assert!(s.is_dirty());

    for _ in 0..3 {
        s.undo();
    }
    assert!(!s.can_undo());
    assert_eq!(s.project().locations.len(), 1);
    assert_eq!(s.project().characters.len(), 2);
    assert_eq!(s.project().scenes.len(), 1);

    for _ in 0..3 {
        s.redo();
    }
    assert!(!s.can_redo());
    assert_eq!(s.project().scenes.len(), 2);
    assert_eq!(s.project().scenes[1].number, "13");
}

#[test]
fn a_refused_edit_takes_no_undo_step() {
    let mut s = open("manage-refused");

    s.edit_project(add_scene("12", "saengersaal")).unwrap_err();

    assert!(!s.can_undo());
    assert!(!s.is_dirty());
}

#[test]
fn saves_and_loads_again() {
    // No book: with one, the removed scene 12 would come back from it (the register follows
    // the book) and 13 would be one it does not hold.
    let dir = open("manage-save").dir().to_owned();
    std::fs::remove_file(dir.join("drehbuch.fountain")).unwrap();
    let mut s = Session::open(&dir).unwrap();
    s.edit_project(add_location("Burghof")).unwrap();
    s.edit_project(add_character("Graf", "G")).unwrap();
    s.edit_project(add_scene("13", "burghof")).unwrap();
    s.edit_project(ProjectEdit::RemoveScene {
        id: "m4djbtj6".into(),
    })
    .unwrap();

    s.save(klappe_services::OnOutside::Overwrite).unwrap();

    let again = Session::open(s.dir()).unwrap();
    assert_eq!(again.project(), s.project());
    assert_eq!(again.project().scenes.len(), 1);
    assert_eq!(again.project().scenes[0].number, "13");
    assert!(!s.dir().join("szenen/m4djbtj6.json").exists());
}

#[test]
fn a_new_project_fills_up_and_reloads() {
    let dir = scratch("manage-from-scratch");
    let mut s = Session::create(&dir, "Film", Language::German).unwrap();

    s.edit_project(add_location("Halle")).unwrap();
    s.edit_project(add_scene("1", "halle")).unwrap();
    s.edit_project(add_character("Anna", "A")).unwrap();
    s.save(klappe_services::OnOutside::Overwrite).unwrap();

    let again = Session::open(&dir).unwrap();
    assert_eq!(again.project(), s.project());
    assert_eq!(again.scene().unwrap().number, "1");
}

/// The example project plus a location `Hof` (an id that differs from the generated one only
/// in case).
fn open_with_capitals(name: &str) -> Session {
    let dir = scratch(name);
    copy_dir(&example(), &dir);

    let location = std::fs::read_to_string(dir.join("drehorte/saengersaal.toml")).unwrap();
    let location = location.replace("id = \"saengersaal\"", "id = \"Hof\"");
    std::fs::write(dir.join("drehorte/Hof.toml"), location).unwrap();

    Session::open(&dir).unwrap()
}

#[test]
fn a_new_location_id_differs_from_others_in_more_than_case() {
    let mut s = open_with_capitals("manage-case-location");

    s.edit_project(add_location("Hof")).unwrap();

    let ids: Vec<_> = s
        .project()
        .locations
        .iter()
        .map(|l| l.id.to_lowercase())
        .collect();
    assert_eq!(ids, ["hof", "hof-2", "saengersaal"]);
    s.save(klappe_services::OnOutside::Overwrite).unwrap();
    assert_eq!(s.autosave().unwrap(), klappe_services::Autosave::Clean);
}

#[test]
fn a_blank_project_takes_the_first_free_number() {
    let folder = scratch("blank-numbers");

    let german = Session::create_blank(&folder, Language::German).unwrap();
    let english = Session::create_blank(&folder, Language::English).unwrap();
    let third = Session::create_blank(&folder, Language::German).unwrap();

    assert!(german.dir().ends_with("unbenannt-1.klappe"));
    assert!(english.dir().ends_with("untitled-1.klappe"));
    assert!(third.dir().ends_with("unbenannt-2.klappe"));
    assert_eq!(german.project().title, "Unbenannt");
    assert_eq!(third.project().title, "Unbenannt 2");
}

#[test]
fn a_blank_project_has_one_scene_and_a_plain_set_and_is_saved() {
    let folder = scratch("blank-content");

    let session = Session::create_blank(&folder, Language::German).unwrap();

    let set = &session.project().locations[0];
    assert_eq!(session.project().locations.len(), 1);
    assert_eq!(session.project().scenes.len(), 1);
    assert_eq!(session.project().scenes[0].location.as_ref(), Some(&set.id));
    assert_eq!(
        (set.set.width_m, set.set.depth_m, set.set.wall_height_m),
        (8.0, 5.0, 2.6)
    );
    assert!(session.plan().is_some());
    assert!(!session.is_dirty());
    assert!(!session.can_undo());
}
