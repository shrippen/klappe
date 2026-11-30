//! The tools the window offers (D-65): their list for the assistant and the answer to a call.

use klappe_services::Session;
use serde_json::{json, Value};

use crate::read;

/// What a tool gives back: its text, or why it could not.
pub(crate) type Outcome = Result<String, String>;

const NO_PROJECT: &str = "No project is open in Klappe: open one in the window first.";

struct Tool {
    name: &'static str,
    description: &'static str,
    /// The arguments as (name, description); each is a string and required.
    args: &'static [(&'static str, &'static str)],
    run: fn(&Session, &Value) -> Outcome,
}

const SCENE_ARG: (&str, &str) = ("scene", "Scene id, from `overview`.");

const TOOLS: &[Tool] = &[
    Tool {
        name: "overview",
        description: "The open project: title, scenes with their plans, characters and \
            shooting locations, each with the id the other tools take.",
        args: &[],
        run: read::overview,
    },
    Tool {
        name: "script",
        description: "The whole screenplay as Fountain text.",
        args: &[],
        run: read::script,
    },
    Tool {
        name: "plan",
        description: "One floor plan of a scene as JSON, as Klappe stores it (FORMAT.md): \
            figures with their marks, cameras with marks, lights, shots, notes. Metres, \
            seconds, degrees.",
        args: &[SCENE_ARG, ("plan", "Plan id, from `overview`.")],
        run: read::plan,
    },
    Tool {
        name: "location",
        description: "One shooting location as JSON: its set (walls, openings, objects) \
            and where it lies.",
        args: &[("location", "Location id, from `overview`.")],
        run: read::location,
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

/// A JSON schema of string arguments that are all required.
fn schema(args: &[(&str, &str)]) -> Value {
    let properties: serde_json::Map<String, Value> = args
        .iter()
        .map(|(name, text)| {
            (
                name.to_string(),
                json!({ "type": "string", "description": text }),
            )
        })
        .collect();
    let required: Vec<&str> = args.iter().map(|(name, _)| *name).collect();

    json!({ "type": "object", "properties": properties, "required": required })
}

/// Answers one tool call, `{"name": …, "arguments": {…}}` as `tools/call` sends it, with what
/// `tools/call` returns: the text, and `isError` when the tool could not.
pub fn answer(session: Option<&Session>, call: &str) -> String {
    result(run(session, call)).to_string()
}

fn run(session: Option<&Session>, call: &str) -> Outcome {
    let call: Value = serde_json::from_str(call).map_err(|e| format!("Not a tool call: {e}"))?;
    let name = call["name"].as_str().unwrap_or_default();
    let tool = TOOLS
        .iter()
        .find(|tool| tool.name == name)
        .ok_or_else(|| format!("No tool named `{name}`."))?;
    let session = session.ok_or(NO_PROJECT)?;

    (tool.run)(session, &call["arguments"])
}

/// A `tools/call` result for `outcome`.
pub(crate) fn result(outcome: Outcome) -> Value {
    let (text, is_error) = match outcome {
        Ok(text) => (text, false),
        Err(text) => (text, true),
    };

    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

#[cfg(test)]
mod tests;
