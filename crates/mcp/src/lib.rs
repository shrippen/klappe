//! Klappe for an assistant such as Claude Code (D-65): the Model Context Protocol (MCP).
//! The open window serves the tools on the project it shows; `klappe mcp` is the program the
//! assistant starts, a pipe that answers the protocol and hands each tool call to the window.
//!
//! ```text
//!  assistant ──stdio, MCP──► klappe mcp ──socket, one call per line──► window ──► services
//!                            (pipe.rs)     (socket.rs)                  (tools.rs)
//! ```
//!
//! Unix only: the socket is a Unix socket. Elsewhere the crate is empty; only the window,
//! which is built for Linux, uses it.
#![cfg(unix)]

mod camera_view;
mod edit;
mod listing;
mod pipe;
mod plan_edits;
mod project;
mod project_edits;
mod read;
mod script_edit;
mod socket;
mod tools;

pub use pipe::run_pipe;
pub use script_edit::ScriptEdit;
pub use socket::{listen, socket_path};
pub use tools::{answer, Answer};
