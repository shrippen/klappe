//! The tools that change the project itself (D-65, stage 3): scenes, locations, characters,
//! the areas of the project view, the imports, and the names of a figure, a plan and the
//! project. Each change is one undo step. An edit that names a scene shows it first, so the
//! window follows; one the session refuses leaves the project and the view as they were.

use std::path::Path;

use klappe_services::{LibraryEdit, ProjectEdit, Session, TemplateEdit};
use serde_json::{Map, Value};

use crate::edit::{on_plan, refused, View, DONE};
use crate::project_edits::{fields_of, is_area};
use crate::read::arg;
use crate::tools::Outcome;

pub(crate) fn edit_project(s: &mut Session, args: &Value) -> Outcome {
    let raw = &args["edit"];
    let edit: ProjectEdit = serde_json::from_value(raw.clone())
        .map_err(|e| format!("Not an edit: {e}. `project_edits` lists them."))?;
    if let Some((variant, field)) = missing_field(raw) {
        return Err(format!(
            "`{variant}` needs `{field}`, null to clear it: an edit sets every field."
        ));
    }
    if let Some(tool) = import_tool(&edit) {
        return Err(format!(
            "An import reads a file: use `{tool}` with its path."
        ));
    }

    let view = View::of(s);
    show_named(s, raw);
    let result = s.edit_project(edit);
    if result.is_err() && !view.is_on(s) {
        view.restore(s);
    }
    result.map_err(refused)?;

    Ok(DONE.to_owned())
}

/// The tool that imports what `edit` would take over whole. The window imports a file, which
/// the store checks; the assistant does the same, never items it wrote itself.
fn import_tool(edit: &ProjectEdit) -> Option<&'static str> {
    match edit {
        ProjectEdit::Library(LibraryEdit::ImportLibrary { .. }) => Some("import_library"),
        ProjectEdit::Template(TemplateEdit::ImportTemplates { .. }) => Some("import_templates"),
        _ => None,
    }
}

/// The innermost variant of a tagged edit and its fields: `{"Team": {"AddPerson": {…}}}`
/// gives `AddPerson` and its object; a variant without fields has none.
fn variant(raw: &Value) -> Option<(&str, Option<&Map<String, Value>>)> {
    let (tag, inner) = raw.as_object()?.iter().next()?;

    if is_area(tag) {
        variant(inner)
    } else {
        Some((tag.as_str(), inner.as_object()))
    }
}

/// A field the edit leaves out. Serde would read a missing optional field as `None`, and an
/// edit sets every field, so leaving one out would clear it unasked.
fn missing_field(raw: &Value) -> Option<(&str, &'static str)> {
    let (name, fields) = variant(raw)?;
    let field = fields_of(name)?
        .into_iter()
        .find(|field| fields.is_none_or(|given| !given.contains_key(*field)))?;

    Some((name, field))
}

/// Shows the scene the edit names (`scene`, or `id` of `EditScene`), and its plan if it names
/// one. A name the project does not have changes nothing here; the session refuses the edit
/// then. A scene that is removed is not shown: the view stays where it is, as the session keeps
/// it when other scenes go.
fn show_named(s: &mut Session, raw: &Value) {
    let Some((_, Some(fields))) = variant(raw) else {
        return;
    };
    if raw.get("RemoveScene").is_some() {
        return;
    }
    let key = if raw.get("EditScene").is_some() {
        "id"
    } else {
        "scene"
    };
    let Some(scene) = fields.get(key).and_then(Value::as_str) else {
        return;
    };

    if s.scene().map(|sc| sc.id.as_str()) != Some(scene) && s.select_scene(scene).is_err() {
        return;
    }
    if let Some(plan) = fields.get("plan").and_then(Value::as_str) {
        if s.plan().map(|p| p.id.as_str()) != Some(plan) {
            let _ = s.select_plan(plan);
        }
    }
}

pub(crate) fn import_library(s: &mut Session, args: &Value) -> Outcome {
    let path = arg(args, "path")?;
    let added = s.import_library(Path::new(path)).map_err(refused)?;

    Ok(format!("Added {added} entries to the library."))
}

pub(crate) fn import_templates(s: &mut Session, args: &Value) -> Outcome {
    let path = arg(args, "path")?;
    let added = s.import_templates(Path::new(path)).map_err(refused)?;

    Ok(format!("Added {added} templates."))
}

pub(crate) fn rename_figure(s: &mut Session, args: &Value) -> Outcome {
    let (figure, name) = (arg(args, "figure")?, arg(args, "name")?);
    let cues = s.rename_figure(figure, name).map_err(refused)?;

    Ok(format!("Renamed; {cues} cues in the screenplay changed."))
}

pub(crate) fn rename_plan(s: &mut Session, args: &Value) -> Outcome {
    let (plan, name) = (arg(args, "plan")?, arg(args, "name")?);
    on_plan(s, args, |s| s.rename_plan(plan, name))?;

    Ok(DONE.to_owned())
}

pub(crate) fn rename_project(s: &mut Session, args: &Value) -> Outcome {
    let title = arg(args, "title")?;
    s.rename_project(title).map_err(refused)?;

    Ok(DONE.to_owned())
}

#[cfg(test)]
mod tests;
