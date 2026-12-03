//! The tools that change the project (D-65): the plan on view and its shots. Each shows the
//! scene and plan it is asked about first, so the window follows and the user sees the change.
//! Each change is one undo step, and one the session refuses leaves the project as it was.

use klappe_services::{error_text, Language, PlanEdit, ServiceError, Session, ShotField};
use serde_json::Value;

use crate::listing::ask_for;
use crate::plan_edits;
use crate::read::{arg, plan_of};
use crate::tools::Outcome;

pub(crate) const DONE: &str = "Done.";

/// What a refused change says, in the words of the window.
pub(crate) fn refused(e: ServiceError) -> String {
    error_text(Language::English, &e)
}

/// The optional string argument `name`; absent or empty is `None`.
pub(crate) fn opt<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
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

/// What the window had on view: scene, plan, chosen shot and playhead.
pub(crate) struct View {
    scene: String,
    plan: String,
    shot: Option<String>,
    time_s: f64,
}

impl View {
    pub(crate) fn of(s: &Session) -> Self {
        let id = |id: Option<&String>| id.cloned().unwrap_or_default();

        Self {
            scene: id(s.scene().map(|x| &x.id)),
            plan: id(s.plan().map(|x| &x.id)),
            shot: s.selected_shot().map(str::to_owned),
            time_s: s.time_s(),
        }
    }

    pub(crate) fn is_on(&self, s: &Session) -> bool {
        let on = |id: Option<&String>, want: &str| id.map(String::as_str) == Some(want);

        on(s.scene().map(|x| &x.id), &self.scene) && on(s.plan().map(|x| &x.id), &self.plan)
    }

    /// Shows this view again. Scene, plan and shot were on view a moment ago, so this cannot
    /// fail; the shot is chosen first because choosing it moves the playhead to its start.
    pub(crate) fn restore(&self, s: &mut Session) {
        let _ = s
            .select_scene(&self.scene)
            .and_then(|()| s.select_plan(&self.plan));
        if let Some(shot) = &self.shot {
            let _ = s.select_shot(shot);
        }
        s.set_time(self.time_s);
    }
}

/// Shows the plan the arguments name and runs `change` on it. When the session refuses, the
/// view is shown again as it was (scene, plan, chosen shot, playhead): a refused call changes
/// nothing.
pub(crate) fn on_plan<T>(
    s: &mut Session,
    args: &Value,
    change: impl FnOnce(&mut Session) -> Result<T, ServiceError>,
) -> Result<T, String> {
    on_view(s, args, |s| change(s).map_err(refused))
}

/// As `on_plan`, for a call that words its own refusal.
pub(crate) fn on_view<T>(
    s: &mut Session,
    args: &Value,
    call: impl FnOnce(&mut Session) -> Result<T, String>,
) -> Result<T, String> {
    let view = View::of(s);

    show(s, args)?;
    let result = call(s);
    if result.is_err() && !view.is_on(s) {
        view.restore(s);
    }

    result
}

pub(crate) fn edit_plan(s: &mut Session, args: &Value) -> Outcome {
    let raw = &args["edit"];
    let edit: PlanEdit = serde_json::from_value(raw.clone())
        .map_err(|e| format!("Not an edit: {e}. `plan_edits` lists them."))?;
    let tagged = raw.as_object().and_then(|tags| tags.iter().next());
    if let Some((variant, fields)) = tagged {
        if let Some(field) = plan_edits::missing_field(variant, fields.as_object()) {
            return Err(ask_for(variant, field));
        }
    }

    on_plan(s, args, |s| s.edit_plan(edit))?;

    Ok(DONE.to_owned())
}

pub(crate) fn edit_shot(s: &mut Session, args: &Value) -> Outcome {
    let name = arg(args, "field")?;
    let field = ShotField::from_name(name).ok_or_else(|| format!("No shot field `{name}`."))?;
    let (shot, value) = (arg(args, "shot")?, arg(args, "value")?);

    on_plan(s, args, |s| s.edit_shot(shot, field, value))?;

    Ok(DONE.to_owned())
}

pub(crate) fn add_shot(s: &mut Session, args: &Value) -> Outcome {
    let short_name = opt(args, "short_name").unwrap_or_default();
    let description = opt(args, "description").unwrap_or_default();
    let camera = opt(args, "camera");
    let id = on_plan(s, args, |s| {
        s.add_shot_named(camera, short_name, description)
    })?;

    Ok(format!("Added shot `{id}`."))
}

pub(crate) fn copy_shot(s: &mut Session, args: &Value) -> Outcome {
    let shot = arg(args, "shot")?;
    let id = on_plan(s, args, |s| s.copy_shot(shot))?;

    Ok(format!("Copied to shot `{id}`."))
}

pub(crate) fn version_shot(s: &mut Session, args: &Value) -> Outcome {
    let shot = arg(args, "shot")?;
    let id = on_plan(s, args, |s| s.version_shot(shot))?;

    Ok(format!("New version is shot `{id}`."))
}

pub(crate) fn renumber_shots(s: &mut Session, args: &Value) -> Outcome {
    on_plan(s, args, Session::renumber_shots)?;

    Ok(DONE.to_owned())
}

pub(crate) fn delete_shot(s: &mut Session, args: &Value) -> Outcome {
    let shot = arg(args, "shot")?;
    on_plan(s, args, |s| s.delete_shot(shot))?;

    Ok(DONE.to_owned())
}
