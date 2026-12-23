//! The tools that read the project; none of them changes it or what the window shows.

use klappe_services::{FloorPlan, Session};
use serde_json::{json, Value};

use crate::tools::Outcome;

/// Title, scenes with their plans, characters, locations and the versions of the shooting
/// schedule, with ids for the other tools.
pub(crate) fn overview(s: &Session, _: &Value) -> Outcome {
    let project = s.project();
    let scenes: Vec<Value> = project
        .scenes
        .iter()
        .map(|scene| {
            let plans: Vec<Value> = scene
                .plans
                .iter()
                .map(|p| json!({ "id": p.id, "name": p.name, "location": p.location }))
                .collect();
            json!({
                "id": scene.id,
                "number": scene.number,
                // What Klappe shows and prints; an edit takes `number`.
                "printedNumber": s.shown_number(scene),
                "heading": scene.heading,
                "location": scene.location,
                "plans": plans,
                "strands": scene.sheet.strands,
                "stamp": scene.sheet.stamp,
            })
        })
        .collect();
    let characters: Vec<Value> = project
        .characters
        .iter()
        .map(|c| json!({ "id": c.id, "name": c.name, "profile": c.profile }))
        .collect();
    let locations: Vec<Value> = project
        .locations
        .iter()
        .map(|l| json!({ "id": l.id, "name": l.name }))
        .collect();
    let active = project.active_schedule.as_ref();
    let schedules: Vec<Value> = project
        .schedules
        .iter()
        .map(|v| json!({ "id": v.id, "name": v.name, "active": active == Some(&v.id) }))
        .collect();

    let strands: Vec<Value> = project
        .strands
        .iter()
        .map(|v| json!({ "id": v.id, "name": v.name, "color": v.color.name() }))
        .collect();

    pretty(&json!({
        "title": project.title,
        "strands": strands,
        "scenes": scenes,
        "characters": characters,
        "locations": locations,
        "schedules": schedules,
    }))
}

pub(crate) fn script(s: &Session, _: &Value) -> Outcome {
    Ok(s.script_text().to_owned())
}

pub(crate) fn plan(s: &Session, args: &Value) -> Outcome {
    let plan = plan_of(s, args)?;

    serde_json::to_string_pretty(plan).map_err(|e| e.to_string())
}

/// The plan the arguments `scene` and `plan` name.
pub(crate) fn plan_of<'a>(s: &'a Session, args: &Value) -> Result<&'a FloorPlan, String> {
    let scene_id = arg(args, "scene")?;
    let plan_id = arg(args, "plan")?;
    let scene = s
        .project()
        .scenes
        .iter()
        .find(|scene| scene.id == scene_id)
        .ok_or_else(|| format!("No scene `{scene_id}`."))?;

    scene
        .plans
        .iter()
        .find(|plan| plan.id == plan_id)
        .ok_or_else(|| format!("No plan `{plan_id}` in scene `{scene_id}`."))
}

/// One version of the shooting schedule with its days, strips and sums.
pub(crate) fn schedule(s: &Session, args: &Value) -> Outcome {
    let id = arg(args, "schedule")?;
    let view = s
        .schedule(id)
        .ok_or_else(|| format!("No schedule `{id}`."))?;

    serde_json::to_string_pretty(&view).map_err(|e| e.to_string())
}

pub(crate) fn location(s: &Session, args: &Value) -> Outcome {
    let id = arg(args, "location")?;
    let location = s
        .project()
        .locations
        .iter()
        .find(|location| location.id == id)
        .ok_or_else(|| format!("No location `{id}`."))?;

    serde_json::to_string_pretty(location).map_err(|e| e.to_string())
}

/// The string argument `name`.
pub(crate) fn arg<'a>(args: &'a Value, name: &str) -> Result<&'a str, String> {
    args[name]
        .as_str()
        .ok_or_else(|| format!("Missing argument `{name}`."))
}

fn pretty(value: &Value) -> Outcome {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}
