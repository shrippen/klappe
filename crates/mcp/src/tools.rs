//! The tools the window offers (D-65): their list for the assistant and the answer to a call.

use klappe_services::{base64, Session};
use serde_json::{json, Value};

use crate::plan_edits::plan_edits;
use crate::project_edits::project_edits;
use crate::script_edit::{self, ScriptEdit};
use crate::{camera_view, edit, project, read};

/// What a tool gives back: its text, or why it could not.
pub(crate) type Outcome = Result<String, String>;

const NO_PROJECT: &str = "No project is open in Klappe: open one in the window first.";
const DONE: &str = "Done.";
const NOT_TAKEN: &str = "The screenplay did not change: the window's editor holds another text \
    than `script` showed. Read `script` again and send the lines anew.";

/// What a tool does: reading takes the session as it is, changing needs it mutable.
enum Run {
    Read(fn(&Session, &Value) -> Outcome),
    Edit(fn(&mut Session, &Value) -> Outcome),
    /// Works out a change of the screenplay, which the window's editor makes.
    Script(fn(&Session, &Value) -> Result<ScriptEdit, String>),
    /// Gives a picture, as PNG.
    Picture(fn(&mut Session, &Value) -> Result<Vec<u8>, String>),
}

struct Tool {
    name: &'static str,
    description: &'static str,
    args: &'static [Arg],
    run: Run,
}

/// The type of an argument, and whether a call may leave it out.
#[derive(PartialEq)]
enum Kind {
    Text,
    OptionalText,
    /// A JSON object.
    Object,
}

struct Arg {
    name: &'static str,
    text: &'static str,
    kind: Kind,
}

const fn text(name: &'static str, text: &'static str) -> Arg {
    Arg {
        name,
        text,
        kind: Kind::Text,
    }
}

const fn optional(name: &'static str, text: &'static str) -> Arg {
    Arg {
        name,
        text,
        kind: Kind::OptionalText,
    }
}

const SCENE_ARG: Arg = text("scene", "Scene id, from `overview`.");
const PLAN_ARG: Arg = text("plan", "Plan id, from `overview`.");
const SHOT_ARG: Arg = text("shot", "Shot id, from `plan`.");
const TOOLS: &[Tool] = &[
    Tool {
        name: "overview",
        description: "The open project: title, scenes with their plans, characters, \
            shooting locations and versions of the shooting schedule, each with the id the \
            other tools take.",
        args: &[],
        run: Run::Read(read::overview),
    },
    Tool {
        name: "script",
        description: "The whole screenplay as Fountain text.",
        args: &[],
        run: Run::Read(read::script),
    },
    Tool {
        name: "edit_script",
        description: "Changes the screenplay: lines `first_line` to `last_line` (from 1, as \
            `script` shows them) become `text`, Fountain, several lines if need be. \
            `last_line` one less than `first_line` inserts before `first_line`; an empty `text` \
            removes the lines. The window shows the screenplay and makes the change in its \
            editor: one step of its undo (Ctrl+Z there), saved with the project.",
        args: &[
            text("first_line", "First line to replace, from 1."),
            text(
                "last_line",
                "Last line to replace; first_line - 1 to insert.",
            ),
            text("text", "The new lines as Fountain; empty removes them."),
        ],
        run: Run::Script(script_edit::edit_script),
    },
    Tool {
        name: "plan",
        description: "One floor plan of a scene as JSON, as Klappe stores it (FORMAT.md): \
            figures with their marks, cameras with marks, lights, shots, notes. Metres, \
            seconds, degrees.",
        args: &[SCENE_ARG, PLAN_ARG],
        run: Run::Read(read::plan),
    },
    Tool {
        name: "location",
        description: "One shooting location as JSON: its set (walls, openings, objects), \
            where it lies, its profile (kind, address, description, contact), its photos and \
            its blocked times (`sperrzeit`).",
        args: &[text("location", "Location id, from `overview`.")],
        run: Run::Read(read::location),
    },
    Tool {
        name: "schedule",
        description: "One version of the shooting schedule as JSON: its days with id, date, \
            unit, `kind` (shoot, off, travel), `number` as a shooting day (null otherwise), \
            strips in shooting order and sums (scenes, eighths of a page, pre-stop, planned \
            minutes), the scenes on no day, the project's kept free lines (`templates`; their \
            index is what `InsertLineTemplate` and `RemoveLineTemplate` take), and the Day out \
            of Days per character (SW, W, WF, SWF, H over `dood_days`). `blocked` of a day and \
            of a strip: who and what it needs and cannot have on that date.",
        args: &[text("schedule", "Schedule id, from `overview`.")],
        run: Run::Read(read::schedule),
    },
    Tool {
        name: "camera_view",
        description: "What a camera sees at a moment, as a PNG image: the picture Klappe's \
            camera export writes, in print colours (light), 1920 px wide in the camera's \
            aspect. Shows the scene and plan in the window first.",
        args: &[
            SCENE_ARG,
            PLAN_ARG,
            optional(
                "camera",
                "Camera id, from `plan`; left out, the camera of the shot chosen in the window.",
            ),
            optional(
                "at",
                "Seconds into the scene; left out, the playhead's time.",
            ),
        ],
        run: Run::Picture(camera_view::camera_view),
    },
    Tool {
        name: "plan_edits",
        description: "The edits `edit_plan` takes: JSON shapes and every variant with its fields.",
        args: &[],
        run: Run::Read(plan_edits),
    },
    Tool {
        name: "edit_plan",
        description: concat!(
            "Changes a floor plan: moves figures, cameras, marks, lamps, objects, walls, notes. \
            `edit` is one JSON object, externally tagged, e.g. \
            {\"Shift\": {\"source\": {\"Figure\": \"id\"}, \"dx_m\": 0.5, \"dy_m\": 0}}; \
            `plan_edits` lists the variants.",
            " Shows that scene and plan in the window first; one undo step; \
            refused edits (locked layer, bad id) change nothing and say why."
        ),
        args: &[
            SCENE_ARG,
            PLAN_ARG,
            Arg {
                name: "edit",
                text: "The edit, see `plan_edits`.",
                kind: Kind::Object,
            },
        ],
        run: Run::Edit(edit::edit_plan),
    },
    Tool {
        name: "edit_shot",
        description: concat!(
            "Sets one field of a shot, as text. Fields: number, short_name, camera (camera id), \
            size, angle, movement, lens (mm, empty = camera's), description, props, gear, crew, \
            note, setup, vfx_effect. A locked camera layer refuses number, camera, lens, setup.",
            " Shows that scene and plan in the window first; one undo step."
        ),
        args: &[
            SCENE_ARG,
            PLAN_ARG,
            SHOT_ARG,
            text("field", "The field, lowercase as listed."),
            text("value", "The new value."),
        ],
        run: Run::Edit(edit::edit_shot),
    },
    Tool {
        name: "add_shot",
        description: concat!(
            "Adds a shot at the playhead and returns its id. Without `camera`: the selected \
            shot's, else the first.",
            " Shows that scene and plan in the window first; one undo step."
        ),
        args: &[
            SCENE_ARG,
            PLAN_ARG,
            optional("camera", "Camera id of the plan."),
            optional("short_name", "Short name of the shot."),
            optional("description", "Description of the shot."),
        ],
        run: Run::Edit(edit::add_shot),
    },
    Tool {
        name: "copy_shot",
        description: concat!(
            "Copies a shot with a new number and returns the copy's id.",
            " Shows that scene and plan in the window first; one undo step."
        ),
        args: &[SCENE_ARG, PLAN_ARG, SHOT_ARG],
        run: Run::Edit(edit::copy_shot),
    },
    Tool {
        name: "version_shot",
        description: concat!(
            "Copies a shot as the next version of its number (12.3 to 12.3A) and returns the \
            copy's id.",
            " Shows that scene and plan in the window first; one undo step."
        ),
        args: &[SCENE_ARG, PLAN_ARG, SHOT_ARG],
        run: Run::Edit(edit::version_shot),
    },
    Tool {
        name: "renumber_shots",
        description: concat!(
            "Numbers the shots of the plan one after the other in cut order.",
            " Shows that scene and plan in the window first; one undo step."
        ),
        args: &[SCENE_ARG, PLAN_ARG],
        run: Run::Edit(edit::renumber_shots),
    },
    Tool {
        name: "delete_shot",
        description: concat!(
            "Deletes a shot and the script links to it.",
            " Shows that scene and plan in the window first; one undo step."
        ),
        args: &[SCENE_ARG, PLAN_ARG, SHOT_ARG],
        run: Run::Edit(edit::delete_shot),
    },
    Tool {
        name: "project_edits",
        description: "The edits `edit_project` takes: JSON shapes, values and every variant \
            with its fields.",
        args: &[],
        run: Run::Read(project_edits),
    },
    Tool {
        name: "edit_project",
        description: concat!(
            "Changes the project: scenes, shooting locations, characters, shot numbering, \
            names that are no character, library, templates, breakdown (elements, scene \
            sheets, looks, marks in the text), team and cast, shooting schedule. `edit` is one JSON object, \
            externally tagged, e.g. {\"RemoveScene\": {\"id\": \"id\"}} or \
            {\"Team\": {\"AddPerson\": {\"name\": \"Ada\", \"department\": null}}}; \
            `project_edits` lists the variants.",
            " Shows the scene an edit names first; one undo step; refused edits change \
            nothing and say why."
        ),
        args: &[Arg {
            name: "edit",
            text: "The edit, see `project_edits`.",
            kind: Kind::Object,
        }],
        run: Run::Edit(project::edit_project),
    },
    Tool {
        name: "import_library",
        description: "Takes the entries of a library file (TOML, as the window exports it) \
            into the project; ones it has already are skipped. One undo step; a file with an \
            unusable entry changes nothing.",
        args: &[text("path", "Absolute path of the file.")],
        run: Run::Edit(project::import_library),
    },
    Tool {
        name: "import_templates",
        description: "Takes the templates of a template file (TOML, as the window exports \
            it) into the project; ones it has already are skipped. One undo step; a file with \
            an unusable template changes nothing.",
        args: &[text("path", "Absolute path of the file.")],
        run: Run::Edit(project::import_templates),
    },
    Tool {
        name: "rename_figure",
        description: "Renames a character in the project and every cue of it in the \
            screenplay, in one undo step. Id, short code, colour and other names stay.",
        args: &[
            text("figure", "The character's name or another name of it."),
            text("name", "The new name."),
        ],
        run: Run::Edit(project::rename_figure),
    },
    Tool {
        name: "rename_plan",
        description: concat!(
            "Renames a plan of a scene.",
            " Shows that scene and plan in the window first; one undo step."
        ),
        args: &[SCENE_ARG, PLAN_ARG, text("name", "The new name.")],
        run: Run::Edit(project::rename_plan),
    },
    Tool {
        name: "rename_project",
        description: "Gives the open project a new title; the folder keeps its name. One \
            undo step.",
        args: &[text("title", "The new title.")],
        run: Run::Edit(project::rename_project),
    },
];

/// The tools as `tools/list` returns them.
pub(crate) fn list() -> Value {
    let tools: Vec<Value> = TOOLS
        .iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": schema(tool.args),
            })
        })
        .collect();

    json!({ "tools": tools })
}

/// Whether a tool is called `name`.
pub(crate) fn exists(name: &str) -> bool {
    TOOLS.iter().any(|tool| tool.name == name)
}

/// A JSON schema of the arguments; all are required but the optional ones.
fn schema(args: &[Arg]) -> Value {
    let properties: serde_json::Map<String, Value> = args
        .iter()
        .map(|arg| {
            let kind = if arg.kind == Kind::Object {
                "object"
            } else {
                "string"
            };
            (
                arg.name.to_string(),
                json!({ "type": kind, "description": arg.text }),
            )
        })
        .collect();
    let required: Vec<&str> = args
        .iter()
        .filter(|arg| arg.kind != Kind::OptionalText)
        .map(|arg| arg.name)
        .collect();

    json!({ "type": "object", "properties": properties, "required": required })
}

/// The answer to one tool call. A change of the screenplay is the window's to make in its
/// editor (`script`); the reply then says whether it did.
#[derive(Debug)]
pub struct Answer {
    outcome: Result<Reply, String>,
    script: Option<ScriptEdit>,
}

/// What a tool that could gives back: text, or a picture as PNG.
#[derive(Debug)]
enum Reply {
    Text(String),
    Png(Vec<u8>),
}

impl Answer {
    /// The change of the screenplay the window's editor makes before it replies.
    pub fn script(&self) -> Option<&ScriptEdit> {
        self.script.as_ref()
    }

    /// What `tools/call` returns: the text or picture, and `isError` when the tool could not.
    /// `script_now`
    /// is the session's screenplay after the window made the change of `script`; one it did
    /// not take, or no window, is an error.
    pub fn reply(self, script_now: Option<&str>) -> String {
        let taken = self
            .script
            .as_ref()
            .is_none_or(|edit| script_now.is_some_and(|now| edit.is_taken(now)));
        let outcome = if taken {
            self.outcome
        } else {
            Err(NOT_TAKEN.to_owned())
        };

        match outcome {
            Ok(Reply::Png(png)) => picture(&png),
            Ok(Reply::Text(text)) => result(Ok(text)),
            Err(text) => result(Err(text)),
        }
        .to_string()
    }
}

/// Answers one tool call, `{"name": …, "arguments": {…}}` as `tools/call` sends it. A tool that
/// changes the project does it on `session`; a change of the screenplay comes back as a request
/// (`Answer::script`).
pub fn answer(session: Option<&mut Session>, call: &str) -> Answer {
    match run(session, call) {
        Ok(Done::Text(text)) => Answer {
            outcome: Ok(Reply::Text(text)),
            script: None,
        },
        Ok(Done::Png(png)) => Answer {
            outcome: Ok(Reply::Png(png)),
            script: None,
        },
        Ok(Done::Script(edit)) => Answer {
            outcome: Ok(Reply::Text(DONE.to_owned())),
            script: Some(edit),
        },
        Err(text) => Answer {
            outcome: Err(text),
            script: None,
        },
    }
}

/// What a tool did: answered, gave a picture, or asks the window to change the screenplay.
enum Done {
    Text(String),
    Png(Vec<u8>),
    Script(ScriptEdit),
}

fn run(session: Option<&mut Session>, call: &str) -> Result<Done, String> {
    let call: Value = serde_json::from_str(call).map_err(|e| format!("Not a tool call: {e}"))?;
    let name = call["name"].as_str().unwrap_or_default();
    let tool = TOOLS
        .iter()
        .find(|tool| tool.name == name)
        .ok_or_else(|| format!("No tool named `{name}`."))?;
    let session = session.ok_or(NO_PROJECT)?;
    let args = &call["arguments"];

    match tool.run {
        Run::Read(read) => read(session, args).map(Done::Text),
        Run::Edit(edit) => edit(session, args).map(Done::Text),
        Run::Script(script) => script(session, args).map(Done::Script),
        Run::Picture(picture) => picture(session, args).map(Done::Png),
    }
}

/// A `tools/call` result for `outcome`.
pub(crate) fn result(outcome: Outcome) -> Value {
    let (text, is_error) = match outcome {
        Ok(text) => (text, false),
        Err(text) => (text, true),
    };

    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

/// A `tools/call` result with the picture `png` (MCP image content).
fn picture(png: &[u8]) -> Value {
    json!({
        "content": [{ "type": "image", "data": base64(png), "mimeType": "image/png" }],
        "isError": false,
    })
}

#[cfg(test)]
mod tests;
