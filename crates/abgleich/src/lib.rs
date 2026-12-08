//! The WebDAV sync's decisions (ARCHITECTURE.md, D-73). Pure: no files, no network, no clock.
//!
//! ```text
//! local files ──┐
//! server listing ├─▶ plan() ─▶ one Step per path ─▶ caller applies ─▶ next_state()
//! State (last sync) ┘
//! ```
//! Rules, per path (compared in NFC; keys of `State` are NFC):
//! - Changed on a side means: the local hash differs from the recorded one; the server's ETag
//!   differs when both are known, else its size or date differs, and with no ETag and no date
//!   the server counts as changed (a conflict at worst, never an overwrite).
//! - Changed on one side only: that side wins. Deleted on one side, unchanged on the other:
//!   deleted there. Anything else that differs is a `Conflict`. The server's content hash is
//!   unknown before a download, so two changed (or two added) sides are always a conflict; the
//!   caller compares the content then and may call it `Same`.
//! - Paths equal after case folding but not equal clash (`CaseClash`) and are never touched.
//! - A state made for another server folder (`ziel`, compared in the normal form of
//!   `State::new`) counts as none: nothing is deleted.
//! - Mass-delete guard: if a side holds none of the remembered files (`SideEmpty`), or more
//!   than half of them, at least two (`MostGone`), would be deleted on the other side, `plan`
//!   returns no `steps`, the whole plan as `held` and the `Refusal`. The caller shows it and
//!   runs `held` only on the user's confirmation; otherwise nothing changes and the next run
//!   trips again.
//! - Never synced, the one rule (`plan`): a name starting with `.` in any part of a path (`.git`,
//!   `.abgleich`, `.sicherung`) and conflict copies (`conflict_name`), on either side and in the state.

mod name;
mod plan;
mod state;

#[cfg(test)]
mod tests;

pub use name::{conflict_name, Stamp};
pub use plan::{plan, Action, ConflictKind, Local, Plan, Refusal, Remote, Side, Step};
pub use state::{address, next_state, AbgleichError, Outcome, Seen, State};
