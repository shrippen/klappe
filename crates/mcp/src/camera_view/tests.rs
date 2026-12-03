use std::path::{Path, PathBuf};

use klappe_services::Session;
use serde_json::{json, Value};

use crate::answer;

const SCENE: &str = "m4djbtj6";
const PLAN: &str = "plan-a";
/// A PNG's signature, `\x89PNG\r\n\x1a\n`, as Base64 begins it.
const PNG_BASE64: &str = "iVBORw0KGgo";

fn example_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn open() -> Session {
    Session::open(&example_dir()).expect("the example opens")
}

/// Calls `camera_view` with `args`: the answer as `tools/call` returns it.
fn look(session: &mut Session, args: Value) -> Value {
    let call = json!({ "name": "camera_view", "arguments": args }).to_string();

    serde_json::from_str(&answer(Some(session), &call).reply(None)).unwrap_or_default()
}

fn png(answer: &Value) -> Option<&str> {
    let content = &answer["content"][0];
    let is_png = answer["isError"] == false
        && content["type"] == "image"
        && content["mimeType"] == "image/png";

    content["data"].as_str().filter(|_| is_png)
}

fn refusal(answer: &Value) -> &str {
    assert_eq!(answer["isError"], true, "{answer}");

    answer["content"][0]["text"].as_str().unwrap_or_default()
}

fn on_view(s: &Session) -> (Option<String>, Option<String>) {
    (
        s.scene().map(|x| x.id.clone()),
        s.plan().map(|x| x.id.clone()),
    )
}

#[test]
fn a_named_camera_comes_as_png() {
    let mut s = open();

    let answer = look(
        &mut s,
        json!({ "scene": SCENE, "plan": PLAN, "camera": "a", "at": "2" }),
    );

    let data = png(&answer).unwrap_or_else(|| panic!("no PNG: {answer}"));
    assert!(
        data.starts_with(PNG_BASE64),
        "{}",
        &data[..20.min(data.len())]
    );
}

#[test]
fn without_a_camera_the_chosen_shot_s_is_taken_at_the_playhead() {
    let mut s = open();
    assert!(s.select_shot("s12-3").is_ok());
    let at = s.time_s().to_string();

    let chosen = look(&mut s, json!({ "scene": SCENE, "plan": PLAN }));
    let named = look(
        &mut s,
        json!({ "scene": SCENE, "plan": PLAN, "camera": "b", "at": at }),
    );

    assert!(png(&chosen).is_some(), "{chosen}");
    assert_eq!(png(&chosen), png(&named));
}

#[test]
fn without_a_chosen_shot_a_camera_is_asked_for() {
    let mut s = open();

    let answer = look(&mut s, json!({ "scene": SCENE, "plan": PLAN }));

    assert!(refusal(&answer).starts_with("Name a camera"), "{answer}");
}

#[test]
fn an_unknown_camera_or_time_is_refused() {
    let mut s = open();
    let args = |camera: &str, at: Value| json!({ "scene": SCENE, "plan": PLAN, "camera": camera, "at": at });

    let nobody = look(&mut s, args("z", Value::Null));
    assert!(refusal(&nobody).contains("no camera `z`"), "{nobody}");
    for at in [json!("-1"), json!("soon"), json!(1e6)] {
        let late = look(&mut s, args("a", at));
        assert!(refusal(&late).contains("not a time in the scene"), "{late}");
    }
}

#[test]
fn the_plan_is_shown_first() {
    let mut s = open();
    let other = s.add_plan("B").expect("a second plan");
    assert_eq!(on_view(&s).1.as_deref(), Some(other.as_str()));

    let answer = look(
        &mut s,
        json!({ "scene": SCENE, "plan": PLAN, "camera": "a" }),
    );

    assert!(png(&answer).is_some(), "{answer}");
    assert_eq!(on_view(&s).1.as_deref(), Some(PLAN));
}

/// The example with camera `b` of plan A without marks, in a folder of its own.
fn without_marks(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("klappe-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy(&example_dir(), &dir);

    let file = dir.join("szenen").join(format!("{SCENE}.json"));
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let mut scene: Value = serde_json::from_str(&text).unwrap_or_default();
    scene["plans"][0]["cameras"][1]["marks"] = json!([]);
    assert!(std::fs::write(&file, scene.to_string()).is_ok());

    dir
}

fn copy(from: &Path, to: &Path) {
    assert!(std::fs::create_dir_all(to).is_ok());
    for entry in std::fs::read_dir(from).into_iter().flatten().flatten() {
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            copy(&path, &target);
        } else {
            assert!(std::fs::copy(&path, &target).is_ok());
        }
    }
}

#[test]
fn a_camera_without_marks_is_refused_and_the_view_stays() {
    let dir = without_marks("camera-view-marks");
    let opened = Session::open(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = opened.expect("the copy opens");
    let other = s.add_plan("B").expect("a second plan");

    let answer = look(
        &mut s,
        json!({ "scene": SCENE, "plan": PLAN, "camera": "b" }),
    );

    assert!(refusal(&answer).contains("has no marks"), "{answer}");
    assert_eq!(on_view(&s).1.as_deref(), Some(other.as_str()));
}
