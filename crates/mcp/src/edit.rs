//! The tools that change the project (D-65): the plan on view and its shots. Each shows the
//! scene and plan it is asked about first, so the window follows and the user sees the change.
//! Each change is one undo step, and one the session refuses leaves the project as it was.

use klappe_services::{error_text, Language, PlanEdit, ServiceError, Session, ShotField};
use serde_json::Value;

use crate::read::{arg, plan_of};
use crate::tools::Outcome;

const DONE: &str = "Done.";

/// What a refused change says, in the words of the window.
fn refused(e: ServiceError) -> String {
    error_text(Language::English, &e)
}

/// The optional string argument `name`; absent or empty is `None`.
fn opt<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args[name].as_str().filter(|text| !text.is_empty())
}

/// Shows the scene and plan the arguments name, unless they are on view already. The names are
/// checked first, so an unknown one changes nothing, not even the view.
fn show(s: &mut Session, args: &Value) -> Result<(), String> {
    let plan = plan_of(s, args)?.id.clone();
    let scene = arg(args, "scene")?;

    if s.scene().map(|sc| sc.id.as_str()) != Some(scene) {
        s.select_scene(scene).map_err(refused)?;
    }
    if s.plan().map(|p| p.id.as_str()) != Some(plan.as_str()) {
        s.select_plan(&plan).map_err(refused)?;
    }

    Ok(())
}

pub(crate) fn edit_plan(s: &mut Session, args: &Value) -> Outcome {
    let edit: PlanEdit = serde_json::from_value(args["edit"].clone())
        .map_err(|e| format!("Not an edit: {e}. `plan_edits` lists them."))?;

    show(s, args)?;
    s.edit_plan(edit).map_err(refused)?;

    Ok(DONE.to_owned())
}

pub(crate) fn edit_shot(s: &mut Session, args: &Value) -> Outcome {
    let name = arg(args, "field")?;
    let field = ShotField::from_name(name).ok_or_else(|| format!("No shot field `{name}`."))?;
    let value = arg(args, "value")?;

    show(s, args)?;
    s.edit_shot(arg(args, "shot")?, field, value)
        .map_err(refused)?;

    Ok(DONE.to_owned())
}

pub(crate) fn add_shot(s: &mut Session, args: &Value) -> Outcome {
    show(s, args)?;
    let short_name = opt(args, "short_name").unwrap_or_default();
    let description = opt(args, "description").unwrap_or_default();
    let id = s
        .add_shot_named(opt(args, "camera"), short_name, description)
        .map_err(refused)?;

    Ok(format!("Added shot `{id}`."))
}

pub(crate) fn copy_shot(s: &mut Session, args: &Value) -> Outcome {
    show(s, args)?;
    let id = s.copy_shot(arg(args, "shot")?).map_err(refused)?;

    Ok(format!("Copied to shot `{id}`."))
}

pub(crate) fn version_shot(s: &mut Session, args: &Value) -> Outcome {
    show(s, args)?;
    let id = s.version_shot(arg(args, "shot")?).map_err(refused)?;

    Ok(format!("New version is shot `{id}`."))
}

pub(crate) fn renumber_shots(s: &mut Session, args: &Value) -> Outcome {
    show(s, args)?;
    s.renumber_shots().map_err(refused)?;

    Ok(DONE.to_owned())
}

pub(crate) fn delete_shot(s: &mut Session, args: &Value) -> Outcome {
    show(s, args)?;
    s.delete_shot(arg(args, "shot")?).map_err(refused)?;

    Ok(DONE.to_owned())
}
