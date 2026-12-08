//! The tool that changes the screenplay (D-65, stage 3). The window makes the change in its
//! editor, not the session here: so it is one step of the editor's own history, and Ctrl+Z in
//! the screenplay view takes it back (the owner, 03.12.2026). This module only works out where
//! the change goes; the window reports whether it took it.
//!
//! ```text
//!  edit_script ──► ScriptEdit (from, to, put) ──► window: editor replaces, sends to the session
//!                                             ◄── Answer::reply compares the session's text
//! ```

use klappe_services::Session;
use serde_json::Value;

use crate::read::arg;

/// A change of the screenplay for the window's editor: `put` in place of the text from `from` to
/// `to`, positions in characters of the session's text; the window turns them into the units its editor counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptEdit {
    pub from: usize,
    pub to: usize,
    pub put: String,
    /// The whole screenplay once the change is made, to see that the window took it.
    after: String,
}

impl ScriptEdit {
    /// Whether `text`, the session's screenplay now, is the one this change makes.
    pub(crate) fn is_taken(&self, text: &str) -> bool {
        self.after == text
    }
}

/// A line number of the arguments, from 1.
fn line_arg(args: &Value, name: &str) -> Result<usize, String> {
    let line = args[name]
        .as_u64()
        .or_else(|| {
            args[name]
                .as_str()
                .and_then(|text| text.trim().parse().ok())
        })
        .ok_or_else(|| format!("`{name}` is no line number."))?;

    usize::try_from(line).map_err(|_| format!("`{name}` is no line number."))
}

/// Where each line of `text` starts, in bytes; one more line than line breaks.
fn line_starts(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect()
}

/// The characters of `text` before byte `at`.
fn chars(text: &str, at: usize) -> usize {
    text[..at].chars().count()
}

/// Lines `first` to `last` (from 1, as `script` shows them) become `text`. `last` one less than
/// `first` inserts `text` before line `first`; an empty `text` removes the lines.
pub(crate) fn edit_script(s: &Session, args: &Value) -> Result<ScriptEdit, String> {
    let (first, last) = (line_arg(args, "first_line")?, line_arg(args, "last_line")?);
    let text = arg(args, "text")?;
    let text = text.strip_suffix('\n').unwrap_or(text);
    let script = s.script_text();
    let starts = line_starts(script);
    let count = starts.len();

    if first == 0 || first > count || last + 1 < first || last > count {
        return Err(format!(
            "The screenplay has lines 1 to {count}: lines {first} to {last} are not in it."
        ));
    }

    let line_end = |line: usize| starts.get(line).map_or(script.len(), |next| next - 1);
    let mut from = starts[first - 1];
    let (to, put) = match (last >= first, text.is_empty()) {
        (false, _) => (from, format!("{text}\n")),
        (true, false) => (line_end(last), text.to_owned()),
        // The lines go with their line breaks: the one behind them, or before the last line.
        (true, true) if last < count => (starts[last], String::new()),
        (true, true) => {
            from = from.saturating_sub(1);
            (script.len(), String::new())
        }
    };
    let after = format!("{}{put}{}", &script[..from], &script[to..]);

    Ok(ScriptEdit {
        from: chars(script, from),
        to: chars(script, to),
        put,
        after,
    })
}

#[cfg(test)]
mod tests;
