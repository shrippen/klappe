use std::path::Path;

use super::*;

fn example() -> Option<Session> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");

    Session::open(&dir).ok()
}

/// Calls `name` with `args` on the example project: (text, is error).
fn call(name: &str, args: Value) -> (String, bool) {
    let session = example();
    let call = json!({ "name": name, "arguments": args }).to_string();
    let answer: Value = serde_json::from_str(&answer(session.as_ref(), &call)).unwrap_or_default();
    let text = answer["content"][0]["text"].as_str().unwrap_or_default();

    (text.to_owned(), answer["isError"] == true)
}

#[test]
fn the_overview_names_scenes_plans_and_characters() {
    let (text, failed) = call("overview", json!({}));

    assert!(!failed, "{text}");
    let overview: Value = serde_json::from_str(&text).unwrap_or_default();
    assert!(!overview["title"].as_str().unwrap_or_default().is_empty());
    assert_eq!(overview["scenes"][0]["id"], "m4djbtj6");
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
    let answer: Value = serde_json::from_str(&answer(None, &call)).unwrap_or_default();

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
