use std::path::Path;

use klappe_services::{Layer, Lock, PersonDetails, ProjectEdit, ScheduleEdit, TeamEdit};

use super::*;

fn example() -> Option<Session> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");

    Session::open(&dir).ok()
}

/// Calls `name` with `args` on `session`: (text, is error).
fn call_on(session: &mut Option<Session>, name: &str, args: Value) -> (String, bool) {
    let call = json!({ "name": name, "arguments": args }).to_string();
    let answer: Value =
        serde_json::from_str(&answer(session.as_mut(), &call).reply(None)).unwrap_or_default();
    let text = answer["content"][0]["text"].as_str().unwrap_or_default();

    (text.to_owned(), answer["isError"] == true)
}

/// Calls `name` with `args` on the example project: (text, is error).
fn call(name: &str, args: Value) -> (String, bool) {
    call_on(&mut example(), name, args)
}

#[test]
fn the_overview_names_scenes_plans_and_characters() {
    let (text, failed) = call("overview", json!({}));

    assert!(!failed, "{text}");
    let overview: Value = serde_json::from_str(&text).unwrap_or_default();
    assert!(!overview["title"].as_str().unwrap_or_default().is_empty());
    assert_eq!(overview["scenes"][0]["id"], "m4djbtj6");
    assert_eq!(overview["scenes"][0]["printedNumber"], "12");
    assert!(overview["scenes"][0]["plans"][0]["id"].is_string());
    assert!(overview["characters"]
        .as_array()
        .is_some_and(|c| !c.is_empty()));
}

#[test]
fn a_plan_comes_as_stored() {
    let (overview, _) = call("overview", json!({}));
    let overview: Value = serde_json::from_str(&overview).unwrap_or_default();
    let plan = &overview["scenes"][0]["plans"][0]["id"];

    let (text, failed) = call("plan", json!({ "scene": "m4djbtj6", "plan": plan }));

    assert!(!failed, "{text}");
    let plan: Value = serde_json::from_str(&text).unwrap_or_default();
    assert_eq!(plan["cameras"][0]["id"], "a");
}

#[test]
fn the_script_is_fountain() {
    let (text, failed) = call("script", json!({}));

    assert!(!failed);
    assert!(text.contains("INT.") || text.contains("EXT."), "{text}");
}

#[test]
fn a_location_comes_with_its_set() {
    let (overview, _) = call("overview", json!({}));
    let overview: Value = serde_json::from_str(&overview).unwrap_or_default();
    let id = &overview["locations"][0]["id"];

    let (text, failed) = call("location", json!({ "location": id }));

    assert!(!failed, "{text}");
    assert!(text.contains("\"set\""), "{text}");
}

/// The assistant plans with what the tools give: the version's id from `overview`, the day's
/// from `schedule`.
#[test]
fn a_schedule_is_planned_with_the_ids_the_tools_give() {
    let mut session = example();
    let mut edit = |edit: Value| {
        let args = json!({ "edit": { "Schedule": edit } });
        let (text, failed) = call_on(&mut session, "edit_project", args);
        assert!(!failed, "{text}");
        let (text, _) = call_on(&mut session, "overview", json!({}));
        let overview: Value = serde_json::from_str(&text).unwrap_or_default();
        assert_eq!(overview["schedules"][0]["active"], true);
        let id = overview["schedules"][0]["id"].clone();
        let (text, failed) = call_on(&mut session, "schedule", json!({ "schedule": id }));
        assert!(!failed, "{text}");

        serde_json::from_str::<Value>(&text).unwrap_or_default()
    };

    let view = edit(json!({ "AddSchedule": { "name": "A" } }));
    let view = edit(json!({ "AddDay": { "schedule": view["id"], "date": null, "unit": 1 } }));
    let view = edit(
        json!({ "PlaceStrip": { "schedule": view["id"], "day": view["days"][0]["id"],
        "at": 0, "strip": { "kind": "scene", "scene": "m4djbtj6" } } }),
    );

    assert_eq!(view["days"][0]["strips"][0]["scene"], "m4djbtj6");
    let (text, failed) = call("schedule", json!({ "schedule": "none" }));
    assert!(failed && text.contains("none"), "{text}");
}

#[test]
fn a_schedule_name_is_taken_once() {
    let mut session = example();
    let add = json!({ "edit": { "Schedule": { "AddSchedule": { "name": "A" } } } });
    let (text, failed) = call_on(&mut session, "edit_project", add.clone());
    assert!(!failed, "{text}");

    let (text, failed) = call_on(&mut session, "edit_project", add);

    assert!(failed && text.contains('A'), "{text}");
}

#[test]
fn wrong_calls_fail_with_a_reason() {
    assert_eq!(
        call("plan", json!({ "scene": "m4djbtj6" })),
        ("Missing argument `plan`.".into(), true)
    );
    assert_eq!(
        call("plan", json!({ "scene": "x", "plan": "y" })),
        ("No scene `x`.".into(), true)
    );
    assert_eq!(
        call("teleport", json!({})),
        ("No tool named `teleport`.".into(), true)
    );
}

#[test]
fn without_a_project_every_tool_says_so() {
    let call = json!({ "name": "overview" }).to_string();
    let answer: Value = serde_json::from_str(&answer(None, &call).reply(None)).unwrap_or_default();

    assert_eq!(answer["content"][0]["text"], NO_PROJECT);
}

#[test]
fn every_tool_lists_its_arguments_as_required() {
    let list = list();
    let plan = list["tools"]
        .as_array()
        .and_then(|tools| tools.iter().find(|t| t["name"] == "plan"))
        .cloned()
        .unwrap_or_default();

    assert_eq!(plan["inputSchema"]["required"], json!(["scene", "plan"]));
}

const SCENE: &str = "m4djbtj6";
const PLAN: &str = "plan-a";

fn open() -> Option<Session> {
    example()
}

fn shown(session: &Option<Session>) -> Value {
    let plan = session.as_ref().and_then(|s| s.plan());

    serde_json::to_value(plan).unwrap_or_default()
}

fn plan_edit(session: &mut Option<Session>, edit: Value) -> (String, bool) {
    let args = json!({ "scene": SCENE, "plan": PLAN, "edit": edit });

    call_on(session, "edit_plan", args)
}

fn move_mark() -> Value {
    json!({ "Move": {
        "source": { "Mark": { "character": "elisabeth", "index": 1 } },
        "to": { "x_m": 11.0, "y_m": 6.5 },
    } })
}

#[test]
fn an_edit_moves_a_mark_in_one_undo_step() {
    let mut session = open();
    let before = shown(&session);
    let edits = session.as_ref().map(Session::edits);

    let (text, failed) = plan_edit(&mut session, move_mark());

    assert!(!failed, "{text}");
    let after = shown(&session);
    assert_eq!(after["figures"][0]["marks"][1]["at"]["x_m"], 11.0);
    assert_ne!(session.as_ref().map(Session::edits), edits);

    if let Some(s) = session.as_mut() {
        s.undo();
    }
    assert_eq!(shown(&session), before);
}

#[test]
fn a_unit_variant_is_an_edit_too() {
    let mut session = open();

    // The example has no background, so the edit parses and is then refused.
    let (text, failed) = plan_edit(&mut session, json!({ "RemoveBackground": null }));

    assert!(failed && !text.starts_with("Not an edit"), "{text}");
}

#[test]
fn a_refused_edit_says_why_and_changes_nothing() {
    let mut session = open();
    let before = shown(&session);
    let edits = session.as_ref().map(Session::edits);

    for edit in [
        json!({ "Teleport": {} }),
        json!({ "Move": { "source": { "Figure": "nobody" }, "to": { "x_m": 1.0 } } }),
        json!({ "Remove": { "source": { "Figure": "nobody" } } }),
    ] {
        let (text, failed) = plan_edit(&mut session, edit);

        assert!(failed && !text.is_empty(), "{text}");
    }
    let (text, failed) = call_on(
        &mut session,
        "edit_plan",
        json!({ "scene": "x", "plan": PLAN, "edit": move_mark() }),
    );
    assert_eq!((text.as_str(), failed), ("No scene `x`.", true));

    assert_eq!(shown(&session), before);
    assert_eq!(session.as_ref().map(Session::edits), edits);
}

#[test]
fn a_locked_layer_refuses_a_plan_edit() {
    let mut session = open();
    if let Some(s) = session.as_mut() {
        s.set_lock(Layer::Figures, Lock::Locked);
    }
    let before = shown(&session);

    let (text, failed) = plan_edit(&mut session, move_mark());

    assert!(failed, "{text}");
    assert!(text.to_lowercase().contains("lock"), "{text}");
    assert_eq!(shown(&session), before);
}

fn shot_args(extra: Value) -> Value {
    let mut args = json!({ "scene": SCENE, "plan": PLAN });
    if let (Some(args), Some(extra)) = (args.as_object_mut(), extra.as_object()) {
        args.extend(extra.clone());
    }

    args
}

fn shot_field(session: &Option<Session>, id: &str, field: &str) -> Value {
    shown(session)["shots"]
        .as_array()
        .and_then(|shots| shots.iter().find(|s| s["id"] == id))
        .map(|shot| shot[field].clone())
        .unwrap_or_default()
}

#[test]
fn a_locked_camera_layer_lets_the_shot_list_through_but_not_the_plan() {
    let mut session = open();
    if let Some(s) = session.as_mut() {
        s.set_lock(Layer::Cameras, Lock::Locked);
    }

    let name = shot_args(json!({ "shot": "s12-1", "field": "short_name", "value": "Totale" }));
    let (text, failed) = call_on(&mut session, "edit_shot", name);
    assert!(!failed, "{text}");
    assert_eq!(shot_field(&session, "s12-1", "short_name"), "Totale");

    let camera = shot_args(json!({ "shot": "s12-1", "field": "camera", "value": "b" }));
    let (text, failed) = call_on(&mut session, "edit_shot", camera);
    assert!(failed, "{text}");
    assert_eq!(shot_field(&session, "s12-1", "camera"), "a");

    let unknown = shot_args(json!({ "shot": "s12-1", "field": "colour", "value": "b" }));
    assert_eq!(
        call_on(&mut session, "edit_shot", unknown),
        ("No shot field `colour`.".into(), true)
    );
}

#[test]
fn shots_come_and_go() {
    let mut session = open();
    let count = |s: &Option<Session>| shown(s)["shots"].as_array().map_or(0, Vec::len);

    let (text, failed) = call_on(&mut session, "add_shot", shot_args(json!({})));
    assert!(!failed, "{text}");
    let id = text.split('`').nth(1).unwrap_or_default().to_owned();
    assert_eq!(count(&session), 6);

    let copy = shot_args(json!({ "shot": id }));
    let (text, failed) = call_on(&mut session, "copy_shot", copy.clone());
    assert!(!failed && text.contains('`'), "{text}");
    let (text, failed) = call_on(&mut session, "version_shot", copy.clone());
    assert!(!failed && text.contains('`'), "{text}");
    assert_eq!(count(&session), 8);

    let (text, failed) = call_on(&mut session, "renumber_shots", shot_args(json!({})));
    assert!(!failed, "{text}");

    let (text, failed) = call_on(&mut session, "delete_shot", copy);
    assert!(!failed, "{text}");
    assert_eq!(count(&session), 7);

    let gone = shot_args(json!({ "shot": "nope" }));
    assert!(call_on(&mut session, "delete_shot", gone).1);
}

#[test]
fn every_tool_has_a_valid_schema() {
    let list = list();
    let tools = list["tools"].as_array().cloned().unwrap_or_default();
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();

    for name in [
        "plan_edits",
        "edit_plan",
        "edit_shot",
        "add_shot",
        "copy_shot",
        "version_shot",
        "renumber_shots",
        "delete_shot",
    ] {
        assert!(names.contains(&name), "{name} is not listed");
    }
    for tool in &tools {
        let schema = &tool["inputSchema"];
        let properties = schema["properties"]
            .as_object()
            .cloned()
            .unwrap_or_default();

        assert_eq!(schema["type"], "object");
        assert!(tool["description"].as_str().is_some_and(|d| !d.is_empty()));
        for required in schema["required"].as_array().cloned().unwrap_or_default() {
            let name = required.as_str().unwrap_or_default();
            assert!(properties.contains_key(name), "{tool}: {name}");
        }
        for property in properties.values() {
            assert!(matches!(
                property["type"].as_str(),
                Some("string" | "object")
            ));
        }
    }
    let edit = tools.iter().find(|t| t["name"] == "edit_plan").cloned();
    assert_eq!(
        edit.map(|t| t["inputSchema"]["properties"]["edit"]["type"].clone()),
        Some(json!("object"))
    );
    let add = tools.iter().find(|t| t["name"] == "add_shot").cloned();
    assert_eq!(
        add.map(|t| t["inputSchema"]["required"].clone()),
        Some(json!(["scene", "plan"]))
    );
}

#[test]
fn the_plan_edits_are_listed() {
    let (text, failed) = call("plan_edits", json!({}));

    assert!(!failed);
    assert!(text.contains("Shift {"), "{text}");
}

/// The example with a second plan beside `plan-a`, which stays on view: (session, new plan id).
fn with_second_plan() -> (Option<Session>, String) {
    let mut session = open();
    let id = session
        .as_mut()
        .and_then(|s| {
            let id = s.add_plan("B").ok()?;
            s.select_plan(PLAN).ok()?;
            Some(id)
        })
        .unwrap_or_default();

    (session, id)
}

fn on_view(session: &Option<Session>) -> (String, String) {
    let id = |s: &Session| {
        (
            s.scene().map(|x| x.id.clone()).unwrap_or_default(),
            s.plan().map(|x| x.id.clone()).unwrap_or_default(),
        )
    };

    session.as_ref().map(id).unwrap_or_default()
}

#[test]
fn a_refused_edit_leaves_the_view_where_it_was() {
    let (mut session, other) = with_second_plan();
    assert!(!other.is_empty());
    let view = on_view(&session);

    let gone = json!({ "Remove": { "source": { "Figure": "nobody" } } });
    let args = json!({ "scene": SCENE, "plan": other, "edit": gone });
    let (text, failed) = call_on(&mut session, "edit_plan", args);

    assert!(failed, "{text}");
    assert_eq!(on_view(&session), view);
}

#[test]
fn a_refused_call_keeps_the_playhead_and_the_chosen_shot() {
    let (mut session, other) = with_second_plan();
    let chosen = session.as_mut().and_then(|s| {
        let shot = s.shots().into_iter().next()?.id;
        s.select_shot(&shot).ok()?;
        s.set_time(s.time_s() + 0.5);
        Some((shot, s.time_s()))
    });
    let Some((shot, time)) = chosen else {
        panic!("the example has a shot on plan A");
    };

    let args = json!({ "scene": SCENE, "plan": other, "shot": "nope" });
    let (text, failed) = call_on(&mut session, "delete_shot", args);
    assert!(failed, "{text}");

    let s = session.as_ref().expect("the example opens");
    assert_eq!(s.selected_shot(), Some(shot.as_str()));
    assert!((s.time_s() - time).abs() < 1e-9, "{} != {time}", s.time_s());
}

#[test]
fn a_refused_shot_call_leaves_the_view_where_it_was() {
    let (mut session, other) = with_second_plan();
    let view = on_view(&session);

    let args = json!({ "scene": SCENE, "plan": other, "shot": "nope" });
    let (text, failed) = call_on(&mut session, "delete_shot", args);
    assert!(failed, "{text}");
    assert_eq!(on_view(&session), view);

    let args = json!({ "scene": SCENE, "plan": other });
    let (text, failed) = call_on(&mut session, "delete_shot", args);
    assert_eq!(text, "Missing argument `shot`.");
    assert!(failed);
    assert_eq!(on_view(&session), view);
}

#[test]
fn an_add_shot_without_a_camera_leaves_the_view_where_it_was() {
    let (mut session, other) = with_second_plan();
    let view = on_view(&session);

    // The new plan has no camera, so the shot is refused.
    let args = json!({ "scene": SCENE, "plan": other, "short_name": "Neu" });
    let (text, failed) = call_on(&mut session, "add_shot", args);

    assert!(failed, "{text}");
    assert_eq!(on_view(&session), view);
}

#[test]
fn a_file_that_is_no_image_is_refused() {
    let mut session = open();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");

    let edit = json!({ "SetBackground": { "source": file } });
    let (text, failed) = plan_edit(&mut session, edit);

    assert!(failed, "{text}");
}

fn camera_color(session: &Option<Session>) -> Value {
    shown(session)["cameras"][0]["color"].clone()
}

/// An edit sets every field, so one left out would clear it: it is asked for instead.
#[test]
fn a_plan_edit_field_left_out_is_asked_for() {
    let mut session = open();
    let red = json!({ "SetCameraColor": { "camera": "a", "color": "red" } });
    let (text, failed) = plan_edit(&mut session, red);
    assert!(!failed, "{text}");

    let (text, failed) = plan_edit(&mut session, json!({ "SetCameraColor": { "camera": "a" } }));
    assert!(failed, "{text}");
    assert!(text.contains("`color`"), "{text}");
    assert_eq!(camera_color(&session), json!("red"));

    let swing = json!({ "SetOpeningSwing": { "source": { "Opening": { "wall": 0, "index": 0 } },
        "hinge": null } });
    let (text, failed) = plan_edit(&mut session, swing);
    assert!(failed);
    assert!(text.contains("`side`"), "{text}");

    let clear = json!({ "SetCameraColor": { "camera": "a", "color": null } });
    let (text, failed) = plan_edit(&mut session, clear);
    assert!(!failed, "{text}");
    assert_eq!(camera_color(&session), Value::Null);
}

/// N-52: sizes, diet, allergies and the emergency contact reach no tool's answer.
#[test]
fn no_tool_tells_the_confidential_details() {
    const SECRET: &str = "GEHEIMWORT";
    let mut session = example();
    let s = session.as_mut().expect("the example opens");
    let id = s.add_person("Ines", None).expect("a person");
    let secret = || SECRET.to_owned();
    s.edit_project(ProjectEdit::Team(TeamEdit::EditPerson {
        id: id.clone(),
        name: "Ines".into(),
        department: None,
        function: String::new(),
        agency: secret(),
        contact: Default::default(),
        details: Some(Box::new(PersonDetails {
            clothing_size: secret(),
            height: secret(),
            shoe_size: secret(),
            diet: secret(),
            allergies: secret(),
            emergency_name: secret(),
            emergency_phone: secret(),
        })),
    }))
    .expect("the edit");
    s.edit_project(ProjectEdit::Schedule(ScheduleEdit::AddSchedule {
        name: "Plan".into(),
    }))
    .expect("a version");
    let (overview, _) = call_on(&mut session, "overview", json!({}));
    let overview_value: Value = serde_json::from_str(&overview).unwrap_or_default();
    let scene = &overview_value["scenes"][0];
    let calls = [
        ("script", json!({})),
        (
            "plan",
            json!({ "scene": scene["id"], "plan": scene["plans"][0]["id"] }),
        ),
        (
            "location",
            json!({ "location": overview_value["locations"][0]["id"] }),
        ),
        ("plan_edits", json!({})),
        (
            "schedule",
            json!({ "schedule": overview_value["schedules"][0]["id"] }),
        ),
    ];

    assert!(!overview.contains(SECRET), "{overview}");
    for (name, args) in calls {
        let (text, failed) = call_on(&mut session, name, args);
        assert!(!failed, "{name}: {text}");
        assert!(!text.contains(SECRET), "{name}: {text}");
    }
}

/// `InsertLineTemplate` takes an index into the view's `templates`: the tool names them, and
/// what a day is.
#[test]
fn the_schedule_tool_names_kinds_numbers_and_templates() {
    let tool = TOOLS.iter().find(|t| t.name == "schedule");
    let description = tool.map(|t| t.description).unwrap_or_default();

    for word in ["`kind`", "`number`", "`templates`", "index"] {
        assert!(description.contains(word), "{word} missing: {description}");
    }
}
