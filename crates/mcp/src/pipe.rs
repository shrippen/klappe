//! `klappe mcp`: the program the assistant starts. It answers the protocol itself (JSON-RPC,
//! one message per line on stdin and stdout) and hands each tool call to the open window, one
//! line over the socket. Without a window the call fails with a hint; the next one tries again.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use crate::tools;

/// The protocol versions this pipe speaks, newest first.
const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];
const JSON_RPC: &str = "2.0";
/// JSON-RPC 2.0 error codes.
const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const SERVER_NAME: &str = "klappe";
/// How long a tool call may take in the window; reading a project is far quicker.
const ANSWER_WAIT: Duration = Duration::from_secs(60);
const NOT_OPEN: &str = "Klappe is not open: start Klappe and open a project, then try again.";

/// Serves the assistant on stdin and stdout until stdin ends; tool calls go to the window
/// listening at `socket`.
pub fn run_pipe(socket: Option<&Path>) -> io::Result<()> {
    let mut out = io::stdout().lock();

    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let Some(reply) = reply(&line, &mut |call| ask_window(socket, call)) else {
            continue;
        };
        writeln!(out, "{reply}")?;
        out.flush()?;
    }

    Ok(())
}

/// The answer to one message; `None` for a notification or a client's answer, which get none.
fn reply(line: &str, window: &mut dyn FnMut(&Value) -> Value) -> Option<Value> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Some(error(Value::Null, PARSE_ERROR, "Parse error"));
    };
    let id = message.get("id")?.clone();
    let method = message["method"].as_str()?;
    let params = &message["params"];

    let result = match method {
        "initialize" => initialize(params),
        "ping" => json!({}),
        "tools/list" => tools::list(),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            if !tools::exists(name) {
                let text = format!("Unknown tool `{name}`");
                return Some(error(id, INVALID_PARAMS, &text));
            }
            window(params)
        }
        method => {
            let text = format!("Unknown method `{method}`");
            return Some(error(id, METHOD_NOT_FOUND, &text));
        }
    };

    Some(json!({ "jsonrpc": JSON_RPC, "id": id, "result": result }))
}

/// The version the client asks for if this pipe speaks it, else the newest.
fn initialize(params: &Value) -> Value {
    let asked = params["protocolVersion"].as_str().unwrap_or_default();
    let version = PROTOCOL_VERSIONS
        .into_iter()
        .find(|v| *v == asked)
        .unwrap_or(PROTOCOL_VERSIONS[0]);

    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION") },
    })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": JSON_RPC, "id": id, "error": { "code": code, "message": message } })
}

/// The window's answer to `call`, or a failed result that says why there is none.
fn ask_window(socket: Option<&Path>, call: &Value) -> Value {
    let Some(stream) = socket.and_then(|path| UnixStream::connect(path).ok()) else {
        return tools::result(Err(NOT_OPEN.to_owned()));
    };

    exchange(stream, call)
        .unwrap_or_else(|e| tools::result(Err(format!("Klappe did not answer: {e}"))))
}

fn exchange(mut stream: UnixStream, call: &Value) -> io::Result<Value> {
    stream.set_read_timeout(Some(ANSWER_WAIT))?;
    writeln!(stream, "{call}")?;

    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;

    serde_json::from_str(&line).map_err(io::Error::other)
}

#[cfg(test)]
mod tests;
