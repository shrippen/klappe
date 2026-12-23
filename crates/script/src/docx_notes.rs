//! The notes of a book set aside before it is read for Word: a note may run over several
//! lines, which the parser does not know, so each becomes `[[0]]`, `[[1]]`, … in one line.

use crate::parse::{boneyard_spans, ESCAPE, NOTE_CLOSE, NOTE_OPEN};
use crate::text::unify_newlines;

/// The book with each note replaced by its number, and the notes' texts in that order.
///
/// Example: `a [[two\nlines]] b` gives `a [[0]] b` and `two\nlines`.
pub(crate) fn set_aside(text: &str) -> (String, Vec<String>) {
    let text = unify_newlines(text);
    let boneyards = boneyard_spans(&text);
    let mut out = String::with_capacity(text.len());
    let mut notes = Vec::new();
    let (mut done, mut from) = (0, 0);

    while let Some(found) = text[from..].find(NOTE_OPEN) {
        let start = from + found;
        from = start + NOTE_OPEN.len();

        let Some(end) = note_close(&text, from) else {
            continue;
        };
        if is_escaped(&text, start) || boneyards.iter().any(|b| b.contains(&start)) {
            continue;
        }

        out.push_str(&text[done..start]);
        out.push_str(&format!("{NOTE_OPEN}{}{NOTE_CLOSE}", notes.len()));
        let lines: Vec<&str> = text[from..end].lines().map(str::trim).collect();
        notes.push(lines.join("\n").trim().to_owned());
        from = end + NOTE_CLOSE.len();
        done = from;
    }
    out.push_str(&text[done..]);

    (out, notes)
}

/// Where the note opened before `from` closes. An empty line ends a paragraph and with it the
/// chance to close; a line of blanks does not (Fountain's way to keep a gap in a note).
fn note_close(text: &str, from: usize) -> Option<usize> {
    let rest = &text[from..];
    let paragraph = &rest[..rest.find("\n\n").unwrap_or(rest.len())];

    paragraph.find(NOTE_CLOSE).map(|at| from + at)
}

/// Whether an odd run of backslashes stands before `at`: `\[[` is text.
fn is_escaped(text: &str, at: usize) -> bool {
    let run = text[..at].chars().rev().take_while(|&c| c == ESCAPE);

    run.count() % 2 == 1
}
