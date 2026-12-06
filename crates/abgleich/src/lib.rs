//! The WebDAV sync's decisions (ARCHITECTURE.md, D-73). Pure: no files, no network, no clock.
//!
//! ```text
//! local files ──┐
//! server listing ├─▶ plan() ─▶ one Step per path ─▶ caller applies ─▶ next_state()
//! State (last sync) ┘
//! ```
//! A path counts as changed on a side when it differs from the `State`: the local hash from
//! the recorded hash, the server's ETag from the recorded ETag. The server's content hash is
//! unknown before a download, so two sides that both changed (or both added a path) are always
//! a `Conflict`; the caller compares the content then and may call it `Same`.

mod name;
mod plan;
mod state;

#[cfg(test)]
mod tests;

pub use name::{conflict_name, Stamp};
pub use plan::{plan, Action, ConflictKind, Local, Remote, Step};
pub use state::{next_state, AbgleichError, Outcome, Seen, State};
