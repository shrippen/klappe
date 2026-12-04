//! The project as the pages read it: the lists as JSON for QML, the open questions and the
//! VFX checklist, and where a scene or a character occurs.

use std::path::Path;

use klappe_services::{vfx_name, Language, QuestionKey, ScriptLanguage, Session};
use serde_json::{json, Value};

use crate::{fileurl, folders, recent};

/// `{ scenes, locations, characters, plans, plan }`: lists of plain objects for QML, `plans`
/// those of the scene on view and `plan` the id of the one shown. The colour is the model's
/// role name (`purple`), which Kante's `labelColor` takes as it is. `questions` holds the open
/// questions about the book as the session words them in `language`, scenes first, then the
/// names of the cues, then the place names of the headings:
/// `[{ kind, key, title, ask, answers: [{ number, text }] }]`, `kind` being `scene` (`key` the
/// entry id), `figure` (`key` the cue name) or `place` (`key` the place name), answered by
/// `answerQuestion(kind, key, index)` with the position in `answers`. `vfx` is the checklist
/// of the project, `[{ id, name }]`, each name as it reads in `language` (LH-125). Each
/// location lists its `places: [{ id, name }]` (D-57). `folder` is the project's folder:
/// `{ path, short, url, draft, matches }`, `short` with the home folder as `~`, `draft` whether
/// it lies in the program's own drafts folder, `matches` whether its name fits the title
/// (D-67).
pub fn project_json(session: &Session, language: Language) -> String {
    let mut value = serde_json::to_value(session.overview()).unwrap_or_default();
    value["questions"] = question_rows(session, language);
    value["vfx"] = vfx_rows(session, language);
    value["folder"] = folder_row(session.dir(), &session.project().title);

    // Without a chosen language the layout uses the window's: the form shows that one and
    // saves it only when something changes.
    if value["script"]["language"] == "" {
        value["script"]["language"] = json!(ScriptLanguage::from(language).name());
    }

    value.to_string()
}

fn folder_row(dir: &Path, title: &str) -> Value {
    let path = dir.to_string_lossy();
    let draft = folders::data_dir().is_some_and(|data| folders::is_draft(dir, &data));

    json!({
        "path": path,
        "short": recent::short_path(&path),
        "url": fileurl::from_path(dir),
        "draft": draft,
        "matches": klappe_services::folder_named(dir, title),
    })
}

/// The question kinds of `questions`: written by `question_rows`, read back by `question_key`.
const SCENE_KIND: &str = "scene";
const FIGURE_KIND: &str = "figure";
const PLACE_KIND: &str = "place";

/// The question `kind`/`key` of `questions` names; `None` for an unknown kind.
pub fn question_key(kind: &str, key: String) -> Option<QuestionKey> {
    match kind {
        SCENE_KIND => Some(QuestionKey::Scene(key)),
        FIGURE_KIND => Some(QuestionKey::Figure(key)),
        PLACE_KIND => Some(QuestionKey::Place(key)),
        _ => None,
    }
}

fn vfx_rows(session: &Session, language: Language) -> Value {
    let rows: Vec<_> = session
        .vfx_points()
        .iter()
        .map(|p| json!({ "id": p.id, "name": vfx_name(language, p) }))
        .collect();

    Value::Array(rows)
}

fn question_rows(session: &Session, language: Language) -> Value {
    let rows: Vec<_> = session
        .book_questions(language)
        .into_iter()
        .map(|q| {
            let (kind, key) = match q.key {
                QuestionKey::Scene(id) => (SCENE_KIND, id),
                QuestionKey::Figure(name) => (FIGURE_KIND, name),
                QuestionKey::Place(name) => (PLACE_KIND, name),
            };
            let answers: Vec<_> = q
                .answers
                .iter()
                .map(|a| json!({ "number": a.number, "text": a.text }))
                .collect();

            json!({ "kind": kind, "key": key, "title": q.title, "ask": q.ask, "answers": answers })
        })
        .collect();

    Value::Array(rows)
}

/// Where a scene or a character occurs (D-08): `kind` is `scene` or `character`.
pub fn uses_json(session: &Session, kind: &str, id: &str) -> String {
    let value = match kind {
        "scene" => serde_json::to_value(session.scene_card(id)),
        "character" => serde_json::to_value(session.character_uses(id)),
        _ => return String::from("{}"),
    };

    value.map(|v| v.to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests;
