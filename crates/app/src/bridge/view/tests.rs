//! Tests of what the controller shows.

use super::*;
use crate::bridge::state::ToolState;
use crate::bridge::tests::example;
use crate::catalog::Language;
use klappe_services::{
    FieldKind, FieldLevel, Gender, LocationKind, Lock, Optics, RoleSize, TrackKind, Visibility,
};

const NONE_OPENING: &str = "const NONE = Object.freeze({";

/// The top-level keys of the `NONE` object a data module of the pages (`qml/<file>`) declares.
fn none_keys(file: &str) -> std::collections::BTreeSet<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("qml")
        .join(file);
    let source = std::fs::read_to_string(path).unwrap();
    let body = &source[source.find(NONE_OPENING).unwrap() + NONE_OPENING.len()..];

    // A key is a word before a colon outside any nested brace, bracket or parenthesis.
    let mut keys = std::collections::BTreeSet::new();
    let mut depth = 0;
    let mut word = String::new();
    for c in body.chars() {
        match c {
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' if depth == 0 => break,
            '}' | ']' | ')' => depth -= 1,
            ':' if depth == 0 => {
                keys.insert(std::mem::take(&mut word));
            }
            c if c.is_alphanumeric() || c == '_' => word.push(c),
            _ => word.clear(),
        }
    }
    // An empty set would let the subset test pass without saying anything.
    assert!(!keys.is_empty(), "no keys read from {file}");

    keys
}

fn keys_of(json: &str) -> std::collections::BTreeSet<String> {
    let value: serde_json::Value = serde_json::from_str(json).unwrap();
    value.as_object().unwrap().keys().cloned().collect()
}

/// A list the bridge adds or drops needs its default in `ChoiceData.js` (and the reverse), or a
/// page without a project reads `undefined`.
#[test]
fn choice_data_defaults_match_the_choices() {
    let s = example();

    assert_eq!(none_keys("ChoiceData.js"), keys_of(&choices_json(&s)));
}

/// The forms list venue, door swing, script setup and look categories from the model, in the
/// order of its `ALL`; `tests/qml/FormChoices.js` copies them.
#[test]
fn the_form_lists_come_from_the_model() {
    let s = example();
    let sent: serde_json::Value = serde_json::from_str(&choices_json(&s)).unwrap();

    assert_eq!(sent["venue"], serde_json::json!(["indoor", "outdoor"]));
    assert_eq!(sent["doorSide"], serde_json::json!(["left", "right"]));
    assert_eq!(sent["hinge"], serde_json::json!(["start", "end"]));
    assert_eq!(sent["language"], serde_json::json!(["de", "en"]));
    assert_eq!(sent["words"], serde_json::json!(["local", "international"]));
    assert_eq!(
        sent["numbering"],
        serde_json::json!(["automatic", "locked"])
    );
    assert_eq!(
        sent["lookCategory"],
        serde_json::json!(["costume", "makeup"])
    );
}

/// Role size, gender, location kind, lens optics and the level and kind of an own set field
/// come from the types, in the order offered, each with a text in both languages. A kind with
/// options is not offered: the window has no way to type them.
#[test]
fn the_named_lists_are_complete() {
    let s = example();
    let sent: serde_json::Value = serde_json::from_str(&choices_json(&s)).unwrap();
    let own_kinds = FieldKind::ALL
        .iter()
        .filter(|k| k.for_own_fields() && !matches!(k, FieldKind::Choice { .. }))
        .count();

    // The list, the start of its texts' keys and how many values the type has.
    let lists = [
        ("roleSize", "role.size.", RoleSize::ALL.len()),
        ("gender", "role.gender.", Gender::ALL.len()),
        ("locationKind", "locationKind.", LocationKind::ALL.len()),
        ("optics", "vfx.optics.", Optics::ALL.len()),
        ("fieldLevel", "vfx.level.", FieldLevel::ALL.len()),
        ("fieldKind", "vfx.kind.", own_kinds),
    ];
    for (list, prefix, count) in lists {
        let names = sent[list].as_array().unwrap();
        assert_eq!(names.len(), count, "{list}");
        for name in names {
            let key = format!("{prefix}{}", name.as_str().unwrap());
            for language in [Language::German, Language::English] {
                assert_ne!(language.text(&key), key, "{language:?}");
            }
        }
    }

    assert_eq!(
        sent["fieldKind"],
        json!(["check", "yes_no", "text", "number", "lens", "filter", "time"])
    );
    assert_eq!(
        sent["optics"],
        json!([
            "spherical",
            "anamorphic_133",
            "anamorphic_2",
            "custom_squeeze"
        ])
    );
}

/// Every list `ProjectData.js` defaults must be in the overview; the overview carries more
/// (e.g. `script`, `questions`, `papers`) that pages read only with a project.
#[test]
fn project_data_defaults_are_in_the_overview() {
    let s = example();

    let sent = keys_of(&crate::overview::project_json(&s, Language::German));

    let missing: Vec<_> = none_keys("ProjectData.js")
        .difference(&sent)
        .cloned()
        .collect();
    assert!(
        missing.is_empty(),
        "defaults the overview lacks: {missing:?}"
    );
}

/// The object tool lists the library: sizes in metres, built in first.
#[test]
fn the_object_list_is_the_library() {
    let s = example();

    let choices: serde_json::Value = serde_json::from_str(&choices_json(&s)).unwrap();
    let objects = choices["object"].as_array().unwrap();

    assert_eq!(objects[0]["kind"], "table");
    assert_eq!(objects[0]["width_m"], 1.6);
    assert_eq!(objects[0]["depth_m"], 0.9);
    assert_eq!(objects[0]["shape"], "rect");
    assert_eq!(objects[0]["custom"], false);
    assert_eq!(objects[0]["height_m"], 0.75);
    // The group the list shows it under, and how many objects of the example use it.
    assert_eq!(objects[0]["group"], "furniture");
    assert_eq!(objects[0]["uses"], 1);
    assert!(objects
        .iter()
        .any(|o| o["kind"] == "horse" && o["shape"] == "ellipse"));
    assert_eq!(objects.len(), s.library().len());
}

/// The template list: built in first, with what each holds (LH-07).
#[test]
fn the_template_list_is_the_built_in_templates() {
    let s = example();

    let choices: serde_json::Value = serde_json::from_str(&choices_json(&s)).unwrap();
    let templates = choices["template"].as_array().unwrap();
    let ids: Vec<_> = templates
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();

    assert_eq!(ids, ["shot-reverse", "triangle", "long-take"]);
    assert_eq!(templates[0]["figures"], 2);
    assert_eq!(templates[0]["cameras"], 3);
    assert_eq!(templates[0]["custom"], false);
}

/// The camera tool lists the cameras of the plan, to add a mark to one of them.
#[test]
fn the_camera_list_is_the_plans_cameras() {
    let s = example();

    let choices: serde_json::Value = serde_json::from_str(&choices_json(&s)).unwrap();

    assert_eq!(choices["cameras"][0], json!({ "id": "a", "label": "A" }));
    assert_eq!(
        choices["cameras"].as_array().unwrap().len(),
        s.plan().unwrap().cameras.len()
    );
}

/// The tool bar's lists, by the names the file and the catalogue use.
#[test]
fn the_tool_lists_are_the_file_names() {
    let s = example();

    let choices: serde_json::Value = serde_json::from_str(&choices_json(&s)).unwrap();

    assert_eq!(
        choices["light"],
        json!([
            "fresnel-650",
            "fresnel-1k",
            "fresnel-2k",
            "led-panel",
            "tube",
            "balloon",
            "reflector",
            "floppy",
            "flag"
        ])
    );
    assert_eq!(choices["dash"], json!(["solid", "dashed", "dotted"]));
    assert_eq!(choices["fill"], json!(["outline", "filled"]));
    assert_eq!(
        choices["rig"],
        json!(["tripod", "dolly", "track", "rickshaw", "crane", "handheld", "gimbal", "drone"])
    );
    assert_eq!(choices["size"][0], "extreme-wide");
    assert_eq!(
        choices["size"].as_array().unwrap().len(),
        ShotSize::ALL.len()
    );
    assert_eq!(choices["angle"][0], "eye-level");
    assert_eq!(choices["angle"].as_array().unwrap().len(), Angle::ALL.len());
    assert_eq!(choices["movement"][0], "static");
    assert_eq!(
        choices["movement"].as_array().unwrap().len(),
        Movement::ALL.len()
    );
    assert_eq!(
        choices["color"],
        json!(["red", "orange", "yellow", "green", "cyan", "blue", "purple"])
    );
}

/// QML keeps one switch per layer: `layersJson` and `locksJson` map the layer name to it.
#[test]
fn layers_and_locks_are_listed_by_name() {
    let mut s = example();
    s.set_layer(Layer::Notes, Visibility::Hidden);
    s.set_lock(Layer::Cameras, Lock::Locked);

    let shown: serde_json::Value = serde_json::from_str(&layers_json(&s)).unwrap();
    let locked: serde_json::Value = serde_json::from_str(&locks_json(&s)).unwrap();

    let names = [
        "set", "figures", "cameras", "lights", "notes", "drawings", "sketches",
    ];
    assert_eq!(shown.as_object().unwrap().len(), names.len());
    assert_eq!(locked.as_object().unwrap().len(), names.len());
    for name in names {
        assert_eq!(shown[name], name != "notes", "{name}");
        assert_eq!(locked[name], name == "cameras", "{name}");
    }
}

/// The track of the selected element is marked for the timeline, no other.
#[test]
fn the_selected_elements_track_is_marked() {
    let s = example();
    let camera = s
        .tracks()
        .into_iter()
        .find(|t| t.kind == TrackKind::Camera)
        .unwrap();
    let selected = Source::Camera(camera.id.clone());
    let marked = |source: Option<&Source>| -> Vec<String> {
        let tracks: serde_json::Value = serde_json::from_str(&tracks_json(&s, source)).unwrap();

        tracks
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["selected"] == true)
            .map(|t| t["id"].as_str().unwrap().to_owned())
            .collect()
    };

    assert_eq!(marked(Some(&selected)), vec![camera.id]);
    assert!(marked(Some(&Source::Wall(0))).is_empty());
    assert!(marked(None).is_empty());
}

#[test]
fn shift_makes_a_pick_extend_the_selection() {
    let mut c = ControllerRust::default();
    assert_eq!(c.pick_mode(), Pick::Replace);

    c.extend_selection = true;

    assert_eq!(c.pick_mode(), Pick::Extend);
}

#[test]
fn ctrl_makes_a_drag_on_empty_ground_a_lasso() {
    let mut c = ControllerRust::default();
    assert_eq!(c.reach(), Reach::Box);

    c.lasso_selection = true;

    assert_eq!(c.reach(), Reach::Lasso);
}

/// A measurement shows length and direction; one point alone shows nothing to read.
#[test]
fn the_measurement_caption_has_length_and_angle() {
    let mut c = ControllerRust {
        language: Language::German,
        ..ControllerRust::default()
    };
    let (a, b) = (Point::new(0.0, 0.0), Point::new(3.0, 3.0));

    c.tools.measure = MeasureStep::Start(a);
    assert_eq!(c.measure_view().unwrap().caption, "");

    c.tools.measure = MeasureStep::Held(a, b);
    assert_eq!(c.measure_view().unwrap().caption, "4,24 m · 45°");
}

/// Review of PR 23: area, scale and note drafts outlived a change of scene or project;
/// Enter then made an area from the old plan's points in the new one.
#[test]
fn drafts_go_with_the_plan() {
    let mut c = ControllerRust {
        tools: ToolState {
            area: AreaDraft::default().click(Point::new(1.0, 1.0)),
            scale: ScaleStep::Idle.click(Point::new(2.0, 2.0)),
            measure: MeasureStep::Idle.click(Point::new(4.0, 4.0)),
            note: NoteDraft::New(Point::new(3.0, 3.0)),
            ..ToolState::default()
        },
        selected: Selection::of(Some(Source::Wall(0))),
        ..ControllerRust::default()
    };

    c.drop_drafts();

    assert_eq!(c.tools.measure, MeasureStep::Idle);
    assert!(c.tools.area.is_empty());
    assert_eq!(c.tools.scale, ScaleStep::Idle);
    assert_eq!(c.tools.note, NoteDraft::Idle);
    assert!(c.selected.is_empty());
}

/// The start with a project shows what the first refresh would: every value from the
/// session, none of the tool or draft state.
#[test]
fn the_start_fills_every_value() {
    let mut c = ControllerRust {
        session: Some(example()),
        ..ControllerRust::default()
    };
    c.fill();

    assert!(c.loaded);
    assert_eq!(c.title.to_string(), "Die Wartburg-Szene");
    assert_eq!(c.scene_id.to_string(), "m4djbtj6");
    assert_eq!(c.duration, 20.0);
    assert_eq!(c.time, 0.0);
    assert_eq!(c.selected_shot.to_string(), "");
    assert!(c.snapping_on);
    assert_eq!(c.grid_name.to_string(), "cm25");
    assert!(!c.has_background);
    assert_eq!(c.backup_state.to_string(), "none");
    assert_eq!(c.backup_message.to_string(), "");
    assert!(!c.can_undo && !c.can_redo && !c.dirty);
    assert_eq!(c.selected_key.to_string(), "");
    assert_eq!(c.selected_count, 0);
    assert_eq!((c.scale_points, c.area_points), (0, 0));
    assert!(!c.asks_note && !c.measuring);
    for json in [
        &c.plan_json,
        &c.tracks_json,
        &c.shots_json,
        &c.shots_shooting_json,
        &c.script_json,
        &c.layers_json,
        &c.locks_json,
        &c.choices_json,
        &c.project_json,
    ] {
        assert!(!json.to_string().is_empty());
    }
}

/// Review of PR 23, round 4: after a start with `--open` the view on screen was not
/// noted, so the first refresh dropped the selection or draft it was to show.
#[test]
fn the_first_refresh_keeps_its_draft() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let mut c = ControllerRust {
        session: Some(Session::open(&dir).unwrap()),
        ..ControllerRust::default()
    };
    c.fill();
    c.tools.area = AreaDraft::default().click(Point::new(1.0, 1.0));

    let shown = shown_view(c.session.as_ref().unwrap());
    c.follow_view(shown);

    assert!(!c.tools.area.is_empty());
}

/// LH-04: choosing, adding or copying a plan changes the plan on screen; a draft made on
/// the old plan must not be finished on the new one.
#[test]
fn drafts_go_when_another_plan_is_shown() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let mut session = Session::open(&dir).unwrap();
    let mut c = ControllerRust {
        shown: shown_view(&session),
        tools: ToolState {
            area: AreaDraft::default().click(Point::new(1.0, 1.0)),
            ..ToolState::default()
        },
        ..ControllerRust::default()
    };
    c.follow_view(shown_view(&session));
    assert!(!c.tools.area.is_empty());

    session.copy_plan("Stand 1").unwrap();
    c.follow_view(shown_view(&session));

    assert!(c.tools.area.is_empty());
    assert_eq!(c.shown, "m4djbtj6/stand-1");
}

/// Review of PR 23, round 3: undo, redo or deleting the scene on view changed the scene
/// without a click; the drafts stayed and Enter drew in the other scene. Here only the
/// comparison; `refresh` calls it with `shown_view`.
#[test]
fn drafts_go_when_the_view_changes() {
    let mut c = ControllerRust {
        shown: "m4djbtj6/a".into(),
        tools: ToolState {
            area: AreaDraft::default().click(Point::new(1.0, 1.0)),
            ..ToolState::default()
        },
        ..ControllerRust::default()
    };

    c.follow_view("m4djbtj6/a".into());
    assert!(!c.tools.area.is_empty());

    c.follow_view("szene-013/a".into());
    assert!(c.tools.area.is_empty());
    assert_eq!(c.shown, "szene-013/a");
}

/// Review of PR 47, round 2: undo across a plan, or removing the plan on view, showed
/// another plan while play went on. Every change of the view is a switch.
#[test]
fn undo_across_a_plan_is_a_switch() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let mut session = Session::open(&dir).unwrap();
    session.copy_plan("Stand 1").unwrap();
    let mut c = ControllerRust {
        shown: shown_view(&session),
        ..ControllerRust::default()
    };

    assert_eq!(c.follow_view(shown_view(&session)), View::Same);
    session.undo();
    assert_eq!(c.follow_view(shown_view(&session)), View::Switched);
}

/// The project view carries the VFX checklist (LH-125): the standard points, each named in the
/// language of the window, and the project's own names after a change.
#[test]
fn the_overview_lists_the_vfx_points_in_the_language() {
    let mut s = example();
    let name_of = |s: &Session, language, id: &str| {
        let json = crate::overview::project_json(s, language);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        let point = v["vfx"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == id)
            .unwrap()
            .clone();

        point["name"].as_str().unwrap().to_owned()
    };

    assert_eq!(
        name_of(&s, Language::German, "balls"),
        "Grau- und Chromkugel"
    );
    assert_eq!(
        name_of(&s, Language::English, "balls"),
        "Grey and chrome ball"
    );

    s.rename_vfx_point("balls", "Kugeln").unwrap();

    assert_eq!(name_of(&s, Language::German, "balls"), "Kugeln");
    assert_eq!(name_of(&s, Language::English, "balls"), "Kugeln");
}
