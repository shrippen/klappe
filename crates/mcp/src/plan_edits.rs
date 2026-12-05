//! The text of the `plan_edits` tool: the `edit` argument of `edit_plan`, by variant.

use std::sync::LazyLock;

use klappe_services::{Pace, Session};
use serde_json::{Map, Value};

use crate::listing;
use crate::tools::Outcome;

/// The shapes and the variants. Every variant of `PlanEdit` has a line; a test keeps it so.
/// The paces (`@paces@`) come from `Pace::ALL`.
const TEMPLATE: &str = r#"An edit is externally tagged JSON: {"Variant": {fields}}. A variant without fields is
just {"Variant": null}. Every field listed is needed, also an optional one: null clears it.
Metres, degrees, seconds. Names are Rust's.

Point: {"x_m": 1.5, "y_m": 2.0}
Source (names the element; ids from `plan`):
  {"Figure": "id"} {"Camera": "id"} {"Light": "id"} {"Object": "id"} {"Note": "id"}
  {"Image": "id"} {"Drawing": "id"} {"Wall": 0} {"Mark": {"character": "id", "index": 1}}
  {"ObjectMark": {"object": "id", "index": 0}} {"Opening": {"wall": 0, "index": 0}}
  {"CameraMark": {"camera": "id", "index": 0}} (one camera mark; {"Camera": "id"} means its mark
  at the playhead)
Enum values (OpeningKind, Curve, Pose, Rig, ...) are spelled as in the plan JSON.

Variants:
Move { source, to: Point }
Shift { source, dx_m, dy_m }
Spin { source, by_deg }
Turn { source, facing_deg }   (not a figure's mark: a figure looks with SetGaze)
Remove { source }
ShiftGroup { sources: [Source], dx_m, dy_m }
SpinGroup { sources: [Source], by_deg }
RemoveGroup { sources: [Source] }
Duplicate { sources: [Source], dx_m, dy_m }
Straighten { source }
AddMark { character, at: Point }
AddCamera { at: Point, facing_deg }
AddCameraMark { camera, at: Point }
AddObjectMark { object, at: Point }
SetCarrier { source, figure: id or null }
AddMarkBefore { source, at: Point }
ShiftWay { source, dx_m, dy_m }
SetCurve { source, curve }
AddLight { preset, at: Point }
SetLight { light, change: {"Kind": k} | {"Preset": id} | {"Beam": deg} | {"Power": n} | {"Temp": kelvin} }
AddObject { kind, at: Point }
AddShape { points: [Point] }
Resize { source, width_m, depth_m }
SetObject { source, change: {"Kind": k} | "Mirror" | "ResetSize" | {"Label": text} | {"LabelMark": text} | "Unbind" }
SetObjectHeight { source, height_m: number or null }
SetWallHeight { source, height_m: number or null }
SetObjectBase { source, base_m: number or null }
AddWall { from: Point, to: Point }
AddRoom { from: Point, to: Point }
AddOpening { kind, at: Point }
SetOpeningWidth { source, width_m }
SetOpeningSwing { source, side: or null, hinge: or null }
SetOpeningSill { source, sill_m: number or null }
SetOpeningHead { source, head_m: number or null }
AddNote { at: Point, text }
AddImage { source: file path, at: Point }
AddImages { sources: [file path], at: Point }
SetImageOpacity { source, opacity }
ReplaceImage { source, with: file path }
EditNote { id, text }
AddDrawing { shape, color, dash, fill }
SetDrawingStyle { source, color, dash, fill }
SetBackground { source: file path }
Calibrate { from: Point, to: Point, distance_m }
MoveBackground { dx_m, dy_m }
RemoveBackground
SetPose { source, pose }
SetArrival { source, arrival }
SetDeparture { source, departure }
SetHold { source, hold_s }
SetCameraAim { source, height_m, tilt_deg }
SetGaze { character, target: {"kind": "point", "at": Point} | {"kind": "figure" | "camera" | "object", "id": id} }   (from the playhead)
SetRig { source, rig }
SetMarkLens { source, lens_mm: number or null }
SetPace { source, pace: @paces@ | {"Speed": m_per_s} }
Follow { camera, figure: id or null }
SetSensor { camera, width_mm, aspect: number or null }
SetLens { camera, lens_mm }
SetAspect { camera, aspect }
SetCameraColor { camera, color: or null }
"#;

static TEXT: LazyLock<String> = LazyLock::new(|| {
    // The tag serde reads is the variant's name, as `Debug` spells it.
    let paces: Vec<String> = Pace::ALL
        .iter()
        .map(|pace| format!("\"{pace:?}\""))
        .collect();

    TEMPLATE.replace("@paces@", &paces.join(" | "))
});

fn text() -> &'static str {
    TEXT.as_str()
}

pub(crate) fn plan_edits(_: &Session, _: &Value) -> Outcome {
    Ok(text().to_owned())
}

/// The field the variant `name` is listed with that `given` leaves out.
pub(crate) fn missing_field(
    name: &str,
    given: Option<&Map<String, Value>>,
) -> Option<&'static str> {
    listing::missing_field(text(), name, given)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The variants of `PlanEdit` with their fields, read from its source.
    fn variants() -> Vec<(String, Vec<String>)> {
        let source = include_str!("../../services/src/plan_edit/edit.rs");
        let body = source
            .split("pub enum PlanEdit {")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .unwrap_or_default();
        let mut found: Vec<(String, Vec<String>)> = Vec::new();

        for line in body.lines() {
            let indent = line.len() - line.trim_start().len();
            let word = line.trim_start();
            if indent == 4 && word.starts_with(|c: char| c.is_ascii_uppercase()) {
                let name = word.split([' ', ',', '{']).next().unwrap_or_default();
                found.push((name.to_owned(), Vec::new()));
            }
            if indent == 8 && word.contains(": ") && !word.starts_with("//") {
                let field = word.split(':').next().unwrap_or_default();
                if let Some(last) = found.last_mut() {
                    last.1.push(field.to_owned());
                }
            }
        }

        found
    }

    fn listed(name: &str) -> Option<&'static str> {
        TEXT.lines()
            .skip_while(|l| *l != "Variants:")
            .find(|l| l.split([' ', '{']).next() == Some(name))
    }

    #[test]
    fn the_list_names_every_variant_and_field() {
        let found = variants();

        assert!(!text().contains('@'), "a list is not filled in");
        assert!(found.len() > 50, "parsed {} variants", found.len());
        for (name, fields) in found {
            let line = listed(&name).unwrap_or_else(|| panic!("`{name}` is not listed"));
            for field in fields {
                assert!(
                    line.contains(field.as_str()),
                    "`{name}`: field `{field}` missing in `{line}`"
                );
            }
        }
    }

    /// `edit_plan` asks for the fields as the list names them, so the list names exactly the
    /// fields of each variant, no other word.
    #[test]
    fn the_listed_fields_are_the_fields() {
        for (name, mut fields) in variants() {
            let mut listed = listing::fields_of(text(), &name).unwrap_or_default();
            fields.sort();
            listed.sort_unstable();
            assert_eq!(listed, fields, "`{name}`");
        }
    }

    #[test]
    fn the_list_names_no_variant_that_is_gone() {
        let names: Vec<String> = variants().into_iter().map(|(n, _)| n).collect();
        let lines = TEXT.lines().skip_while(|l| *l != "Variants:").skip(1);

        for line in lines {
            let name = line.split([' ', '{']).next().unwrap_or_default();
            assert!(names.iter().any(|n| n == name), "`{name}` is not a variant");
        }
    }

    /// The tags of the variants of `pub enum <name>` in `source`.
    fn tags(source: &str, name: &str) -> Vec<String> {
        let body = source
            .split(&format!("pub enum {name} {{"))
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .unwrap_or_default();

        body.lines()
            .filter(|line| line.len() - line.trim_start().len() == 4)
            .filter(|line| {
                line.trim_start()
                    .starts_with(|c: char| c.is_ascii_uppercase())
            })
            .filter_map(|line| line.trim_start().split(['(', ',']).next())
            .map(str::to_owned)
            .collect()
    }

    /// What a lamp or an object can change and how fast a figure goes: the line of the edit
    /// shows every inner variant, so a new one cannot stay unknown to the assistant.
    #[test]
    fn the_inner_choices_are_all_listed() {
        let inner = [
            (
                include_str!("../../services/src/light_edit.rs"),
                "LightChange",
                "SetLight",
            ),
            (
                include_str!("../../services/src/plan_edit/object.rs"),
                "ObjectChange",
                "SetObject",
            ),
            (
                include_str!("../../services/src/plan_edit/marks.rs"),
                "Pace",
                "SetPace",
            ),
        ];

        for (source, name, edit) in inner {
            let found = tags(source, name);
            let line = listed(edit).unwrap_or_else(|| panic!("`{edit}` is not listed"));

            assert!(found.len() >= 3, "parsed {} tags of {name}", found.len());
            for tag in found {
                let quoted = format!("\"{tag}\"");
                assert!(
                    line.contains(&quoted),
                    "`{edit}` lacks {name}::{tag}: `{line}`"
                );
            }
        }
    }

    /// One example edit for every form the text shows of the nested enums.
    fn nested_examples() -> Vec<serde_json::Value> {
        use serde_json::json;

        let at = json!({ "x_m": 1.0, "y_m": 2.0 });
        let mark = json!({ "Mark": { "character": "id", "index": 1 } });
        let sources = [
            json!({ "Figure": "id" }),
            json!({ "Camera": "id" }),
            json!({ "Light": "id" }),
            json!({ "Object": "id" }),
            json!({ "Note": "id" }),
            json!({ "Image": "id" }),
            json!({ "Drawing": "id" }),
            json!({ "Wall": 0 }),
            mark.clone(),
            json!({ "ObjectMark": { "object": "id", "index": 0 } }),
            json!({ "CameraMark": { "camera": "id", "index": 0 } }),
            json!({ "Opening": { "wall": 0, "index": 0 } }),
        ];
        let lights = [
            json!({ "Kind": "fresnel" }),
            json!({ "Preset": "id" }),
            json!({ "Beam": 40.0 }),
            json!({ "Power": 100.0 }),
            json!({ "Temp": 5600.0 }),
        ];
        let objects = [
            json!({ "Kind": "table" }),
            json!("Mirror"),
            json!("ResetSize"),
            json!({ "Label": "text" }),
            json!({ "LabelMark": "text" }),
            json!("Unbind"),
        ];
        let paces = [json!("Walk"), json!("Run"), json!({ "Speed": 2.0 })];
        let mut edits = vec![json!({ "RemoveBackground": null })];

        for source in &sources {
            edits.push(json!({ "Move": { "source": source, "to": at } }));
        }
        for change in &lights {
            edits.push(json!({ "SetLight": { "light": "id", "change": change } }));
        }
        for change in &objects {
            let source = &sources[3];
            edits.push(json!({ "SetObject": { "source": source, "change": change } }));
        }
        for pace in &paces {
            edits.push(json!({ "SetPace": { "source": mark, "pace": pace } }));
        }

        edits
    }

    /// Every form the text shows for a nested enum is one serde reads as a `PlanEdit`, so
    /// renaming an inner variant breaks this test.
    #[test]
    fn the_nested_forms_parse() {
        use klappe_services::PlanEdit;

        for edit in nested_examples() {
            let parsed = serde_json::from_value::<PlanEdit>(edit.clone());

            assert!(parsed.is_ok(), "{edit}: {:?}", parsed.err());
        }
        // The text shows each tag.
        for tag in [
            "Figure",
            "Camera",
            "Light",
            "Object",
            "Note",
            "Image",
            "Drawing",
            "Wall",
            "Mark",
            "ObjectMark",
            "Opening",
            "Kind",
            "Preset",
            "Beam",
            "Power",
            "Temp",
            "Mirror",
            "ResetSize",
            "Label",
            "LabelMark",
            "Unbind",
            "Walk",
            "Run",
            "Speed",
        ] {
            assert!(TEXT.contains(tag), "`{tag}` is not in the text");
        }
        // `CameraMark` also hides in `AddCameraMark`: the source form itself must show.
        assert!(
            TEXT.contains(r#"{"CameraMark":"#),
            "the camera mark source is not in the text"
        );
    }
}
