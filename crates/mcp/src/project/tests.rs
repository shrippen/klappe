use std::path::Path;

use klappe_services::{Layer, Lock, Session};
use serde_json::{json, Value};

use crate::tools::answer;

const SCENE: &str = "m4djbtj6";
const PLAN: &str = "plan-a";

fn open() -> Option<Session> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");

    Session::open(&dir).ok()
}

/// Calls `name` with `args` on `session`: (text, is error).
fn call(session: &mut Option<Session>, name: &str, args: Value) -> (String, bool) {
    let call = json!({ "name": name, "arguments": args }).to_string();
    let answer: Value =
        serde_json::from_str(&answer(session.as_mut(), &call).reply(None)).unwrap_or_default();
    let text = answer["content"][0]["text"].as_str().unwrap_or_default();

    (text.to_owned(), answer["isError"] == true)
}

fn edit(session: &mut Option<Session>, edit: Value) -> (String, bool) {
    call(session, "edit_project", json!({ "edit": edit }))
}

fn s(session: &Option<Session>) -> &Session {
    session.as_ref().expect("the example opens")
}

/// The scene and plan on view.
fn on_view(session: &Option<Session>) -> (String, String) {
    let s = s(session);
    let id = |id: Option<&String>| id.cloned().unwrap_or_default();

    (id(s.scene().map(|x| &x.id)), id(s.plan().map(|x| &x.id)))
}

/// The example with a second scene, the first on view: (session, the new scene's id).
fn with_second_scene() -> (Option<Session>, String) {
    let mut session = open();
    let add = json!({ "AddScene": { "number": "13", "heading": "INT. SAAL - TAG",
        "location": "saengersaal" } });
    let (text, failed) = edit(&mut session, add);
    assert!(!failed, "{text}");

    let s = session.as_mut().expect("the example opens");
    let id = s
        .project()
        .scenes
        .last()
        .map(|x| x.id.clone())
        .unwrap_or_default();
    assert!(s.select_scene(SCENE).is_ok());

    (session, id)
}

#[test]
fn an_edit_of_the_project_is_one_undo_step() {
    let mut session = open();
    let scenes = s(&session).project().scenes.len();

    let add = json!({ "AddScene": { "number": "13", "heading": "INT. SAAL - TAG",
        "location": null } });
    let (text, failed) = edit(&mut session, add);

    assert!(!failed, "{text}");
    assert_eq!(s(&session).project().scenes.len(), scenes + 1);
    assert_eq!(s(&session).undo_step(), Some("AddScene"));
    session.as_mut().map(Session::undo);
    assert_eq!(s(&session).project().scenes.len(), scenes);
}

#[test]
fn a_nested_edit_reaches_its_area() {
    let mut session = open();

    let person = json!({ "Team": { "AddPerson": { "name": "Ada", "department": "camera" } } });
    let (text, failed) = edit(&mut session, person);

    assert!(!failed, "{text}");
    assert_eq!(s(&session).undo_step(), Some("AddPerson"));
}

#[test]
fn an_edit_that_names_a_scene_shows_it_first() {
    let (mut session, other) = with_second_scene();

    let sheet = json!({ "Breakdown": { "SetSheet": { "scene": other, "story_day": "2",
        "prestop": "", "planned": "", "continuity": "", "note": "" } } });
    let (text, failed) = edit(&mut session, sheet);

    assert!(!failed, "{text}");
    assert_eq!(on_view(&session).0, other);
}

/// The first scene is on view, a second and a third follow; the second goes.
#[test]
fn removing_another_scene_keeps_the_view() {
    let (mut session, other) = with_second_scene();
    let third = json!({ "AddScene": { "number": "14", "heading": "INT. HOF - TAG",
        "location": null } });
    let (text, failed) = edit(&mut session, third);
    assert!(!failed, "{text}");
    let view = on_view(&session);

    let (text, failed) = edit(&mut session, json!({ "RemoveScene": { "id": other } }));

    assert!(!failed, "{text}");
    assert_eq!(on_view(&session), view);
}

#[test]
fn a_refused_edit_says_why_and_leaves_project_and_view() {
    let (mut session, other) = with_second_scene();
    let view = on_view(&session);
    let before = s(&session).project().clone();

    // A time that is no time, on the scene not on view.
    let sheet = json!({ "Breakdown": { "SetSheet": { "scene": other, "story_day": "",
        "prestop": "lang", "planned": "", "continuity": "", "note": "" } } });
    let (text, failed) = edit(&mut session, sheet);
    assert!(failed, "{text}");
    assert_eq!(on_view(&session), view);

    // Elisabeth stands on the plan.
    let remove = json!({ "RemoveCharacter": { "id": "elisabeth" } });
    let (text, failed) = edit(&mut session, remove);
    assert!(failed, "{text}");

    assert_eq!(s(&session).project(), &before);
}

#[test]
fn wrong_json_and_imports_are_refused_with_a_hint() {
    let mut session = open();

    let (text, failed) = edit(&mut session, json!({ "Nope": {} }));
    assert!(failed);
    assert!(text.contains("project_edits"), "{text}");

    let import = json!({ "Library": { "ImportLibrary": { "items": [] } } });
    let (text, failed) = edit(&mut session, import);
    assert!(failed);
    assert!(text.contains("import_library"), "{text}");

    let import = json!({ "Template": { "ImportTemplates": { "items": [] } } });
    let (text, failed) = edit(&mut session, import);
    assert!(failed);
    assert!(text.contains("import_templates"), "{text}");
    assert!(!s(&session).can_undo());
}

#[test]
fn a_locked_camera_layer_refuses_a_template() {
    let mut session = open();
    if let Some(s) = session.as_mut() {
        s.set_lock(Layer::Cameras, Lock::Locked);
    }

    let place = json!({ "Template": { "PlaceTemplate": { "scene": SCENE, "plan": PLAN,
        "template": "shot-reverse", "at": { "x_m": 10.0, "y_m": 5.0 } } } });
    let (text, failed) = edit(&mut session, place);

    assert!(failed, "{text}");
    assert!(text.to_lowercase().contains("lock"), "{text}");
    assert!(!s(&session).can_undo());
}

#[test]
fn a_file_that_is_no_library_changes_nothing() {
    let mut session = open();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");

    let (text, failed) = call(&mut session, "import_library", json!({ "path": file }));

    assert!(failed, "{text}");
    assert!(!s(&session).can_undo());
}

#[test]
fn a_figure_is_renamed_with_its_cues() {
    let mut session = open();

    let args = json!({ "figure": "Elisabeth", "name": "Gisela" });
    let (text, failed) = call(&mut session, "rename_figure", args);

    assert!(!failed, "{text}");
    assert!(s(&session).script_text().contains("GISELA"), "{text}");
    session.as_mut().map(Session::undo);
    assert!(!s(&session).script_text().contains("GISELA"));
}

#[test]
fn a_plan_is_renamed_where_it_is_shown() {
    let mut session = open();

    let args = json!({ "scene": SCENE, "plan": PLAN, "name": "Totale" });
    let (text, failed) = call(&mut session, "rename_plan", args);

    assert!(!failed, "{text}");
    assert_eq!(s(&session).plan().map(|p| p.name.as_str()), Some("Totale"));
    assert_eq!(s(&session).undo_step(), Some("RenamePlan"));
}

#[test]
fn the_project_takes_a_new_title_but_not_an_empty_one() {
    let mut session = open();

    let (text, failed) = call(&mut session, "rename_project", json!({ "title": "Neu" }));
    assert!(!failed, "{text}");
    assert_eq!(s(&session).project().title, "Neu");

    let (text, failed) = call(&mut session, "rename_project", json!({ "title": " " }));
    assert!(failed, "{text}");
    assert_eq!(s(&session).project().title, "Neu");
}

/// The values a form would refuse are refused in the edit too: a place that cannot exist, a
/// date that does not, a set without size.
#[test]
fn values_out_of_range_are_refused() {
    let mut session = open();
    let before = s(&session).project().clone();
    let site = json!({ "latitude_deg": 200.0, "longitude_deg": 13.4, "north_deg": 0 });
    let sun = json!({ "year": 2026, "month": 13, "day": 1, "hour": 12, "minute": 0 });

    for bad in [
        json!({ "AddLocation": { "name": "Weit", "venue": "indoor", "width_m": 5.0,
            "depth_m": 4.0, "wall_height_m": 2.5, "site": site } }),
        json!({ "AddLocation": { "name": "Klein", "venue": "indoor", "width_m": 0.0,
            "depth_m": 4.0, "wall_height_m": 2.5, "site": null } }),
        json!({ "EditScene": { "id": SCENE, "number": "12", "heading": "INT. SÄNGERSAAL – TAG",
            "location": null, "sun": sun } }),
        json!({ "AddCharacter": { "name": "Riese", "short": "R", "color": "red",
            "group": null, "size_m": -1.0 } }),
    ] {
        let (text, failed) = edit(&mut session, bad.clone());
        assert!(failed, "{bad}: {text}");
    }

    assert_eq!(s(&session).project(), &before);
}

/// A file the window's export wrote from the example, in a folder of its own beside the other
/// test folders of the repository (`klappe-*` in the temp folder); `forget` removes it.
fn exported(name: &str, export: impl FnOnce(&mut Session, &Path)) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("klappe-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok());
    let path = dir.join("export.toml");
    let mut session = open();
    export(session.as_mut().expect("the example opens"), &path);

    path
}

fn forget(path: &Path) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn a_library_file_is_taken_over_once() {
    let path = exported("mcp-import-library", |s, path| {
        let own = json!({ "Library": { "LibraryFromObject": {
            "location": "saengersaal", "object": "tisch", "name": "Lange Tafel" } } });
        let edit = serde_json::from_value(own).expect("an edit");
        assert!(s.edit_project(edit).is_ok());
        assert_eq!(s.export_library(path).ok(), Some(1));
    });
    let mut session = open();
    let args = json!({ "path": path });

    let (text, failed) = call(&mut session, "import_library", args.clone());
    assert!(!failed, "{text}");
    assert_eq!(text, "Added 1 entries to the library.");
    assert_eq!(s(&session).undo_step(), Some("ImportLibrary"));

    let (text, _) = call(&mut session, "import_library", args);
    assert_eq!(text, "Added 0 entries to the library.");
    forget(&path);
}

#[test]
fn a_template_file_is_taken_over_once() {
    let path = exported("mcp-import-templates", |s, path| {
        assert!(s.save_template("Gespräch").is_ok());
        assert_eq!(s.export_templates(path).ok(), Some(1));
    });
    let mut session = open();
    let args = json!({ "path": path });

    let (text, failed) = call(&mut session, "import_templates", args.clone());
    assert!(!failed, "{text}");
    assert_eq!(text, "Added 1 templates.");
    assert_eq!(s(&session).undo_step(), Some("ImportTemplates"));

    let (text, _) = call(&mut session, "import_templates", args);
    assert_eq!(text, "Added 0 templates.");
    forget(&path);
}

/// An edit sets every field, so one left out would clear it: it is asked for instead.
#[test]
fn a_field_left_out_is_asked_for() {
    let mut session = open();
    let before = s(&session).project().clone();

    let location = json!({ "EditLocation": { "id": "saengersaal", "name": "Saal",
        "venue": "indoor", "width_m": 12.0, "depth_m": 8.0, "wall_height_m": 4.0 } });
    let (text, failed) = edit(&mut session, location);
    assert!(failed);
    assert!(text.contains("`site`"), "{text}");

    let unit = json!({ "Team": { "LockCastNumbers": null } });
    let (text, failed) = edit(&mut session, unit);
    assert!(!failed, "{text}");
    let person = json!({ "Team": { "AddPerson": null } });
    let (text, failed) = edit(&mut session, person);
    assert!(failed, "{text}");

    assert_eq!(s(&session).project().locations, before.locations);
}
