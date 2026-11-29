//! The screenplay as the editor shows it (D-36): per source line the text without the marks
//! of Fountain, and the way back from an edited line to the source.
//!
//! Fountain stays the source; a source line is one editor line, blank ones too. Only a line
//! that is edited is written again, the others stay as they are.
//!
//! ```text
//! source line    @mcClane  says *no* [[Regie]] ^
//! shown text     mcClane  says no                 (the cue, emphasis and note are not text)
//! hidden         `@`, `*` `*`, `[[Regie]]` at 15, ` ^`
//! ```
//!
//! What a line hides is read again from the old source line on every edit, so an edit hands
//! over only the change: what was removed, what was typed and the emphasis of the new text.
//! What the user types stays Fountain: a typed `*x*` is emphasis the next time the line is
//! shown.

use std::ops::Range;

use crate::inline::{all_chars, runs};
use crate::parse::{
    boneyard_lines, split_number, CENTER_END, DUAL_MARK, FORCE_ACTION, FORCE_CHARACTER,
    FORCE_HEADING, FORCE_TRANSITION, LYRICS, NOTE_CLOSE, NOTE_OPEN, NUMBER_MARK,
};
use crate::{text_kinds, Marks, Run, TextKind};

mod edit;
mod lead;
mod read;
mod write;

#[cfg(test)]
pub(crate) use edit::edit;
use edit::Target;
pub use edit::{edit_line, splice_lines, LineEdit};
pub(crate) use edit::{edit_notes, marks_of, Notes, Untouched};
pub use write::marks_around;
use write::Part;

/// What the editor leaves out of the text of a line; what a line does not hide stays in the
/// text as typed. Step by step the editor hides more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hide {
    /// The marks of emphasis (`*`, `_`) and the backslash of `\*`.
    Emphasis,
    /// The character that forces an element (`.`, `!`, `@`, `~`, `>`) and the `^` or `<`
    /// that ends a line.
    Forcing,
    /// The scene number `#12A#` of a heading.
    Number,
    /// Notes `[[…]]` inside a line.
    Notes,
    /// The lines of the title page.
    TitlePage,
}

/// Whether the editor shows the line without its marks or as it is typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Shown,
    /// Blank lines, the title page, sections, synopses, notes, page breaks and what a
    /// boneyard touches (D-36, open question: these may show their marks for now).
    Typed,
}

/// Whether the line appears in the editor at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hidden {
    No,
    /// A line of the title page, which only the card shows (D-30).
    TitlePage,
}

/// A note of a line: it stands before the character `at` of the shown text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownNote {
    pub at: usize,
    /// The text between the brackets.
    pub text: String,
}

/// One source line as the editor shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownLine {
    pub kind: TextKind,
    pub shape: Shape,
    pub hidden: Hidden,
    pub text: String,
    /// The emphasis of the text, by character; the runs cover the text.
    pub runs: Vec<Run>,
    /// The scene number (`12A`, without the marks) of a heading.
    pub number: Option<String>,
    pub notes: Vec<ShownNote>,
    /// Per character of the text the character where it stands in the source line, and the
    /// character where the text ends as a last entry. A character after a backslash (`\*`)
    /// stands at itself.
    pub cols: Vec<usize>,
}

/// What a source line has: the part the editor shows (`start..end`, the rest is hidden), and
/// the scene number a heading ends with.
struct Split {
    start: usize,
    end: usize,
    number: Option<String>,
}

/// The shown part of a line, character by character.
#[derive(Default)]
struct Body {
    chars: Vec<char>,
    marks: Vec<Marks>,
    /// Which characters stood after a backslash.
    escaped: Vec<bool>,
    /// Per character, the byte where it stands in the source line.
    cols: Vec<usize>,
    notes: Vec<ShownNote>,
    boneyard: bool,
}

/// The lines of `source` (split at `\n`) as the editor shows them, with what `hide` names
/// left out of the text.
pub fn shown_lines(source: &str, hide: &[Hide]) -> Vec<ShownLine> {
    let kinds = text_kinds(source);
    let inside = boneyard_lines(source);

    source
        .split('\n')
        .zip(kinds)
        .enumerate()
        .map(|(at, (line, kind))| {
            let in_boneyard = inside.get(at).copied().unwrap_or(false);

            shown_line(line, kind, in_boneyard, hide)
        })
        .collect()
}

pub(crate) fn shown_line(
    line: &str,
    kind: TextKind,
    in_boneyard: bool,
    hide: &[Hide],
) -> ShownLine {
    let hidden = match kind == TextKind::Title && hide.contains(&Hide::TitlePage) {
        true => Hidden::TitlePage,
        false => Hidden::No,
    };
    let split = split_line(line, kind, hide).filter(|_| !in_boneyard);
    let body = split
        .as_ref()
        .map(|s| read_body(line, s.start..s.end, hide));

    let (Some(split), Some(body)) = (split, body.filter(|b| !b.boneyard)) else {
        return typed_line(line, kind, hidden);
    };

    ShownLine {
        kind,
        shape: Shape::Shown,
        hidden,
        text: body.chars.iter().collect(),
        runs: runs(&body.marks),
        number: split.number,
        notes: body.notes,
        cols: char_cols(line, &body.cols),
    }
}

/// The characters where the bytes `bytes` of `line` stand; the end of the line is a byte too.
fn char_cols(line: &str, bytes: &[usize]) -> Vec<usize> {
    let mut at = vec![0; line.len() + 1];
    for (n, (byte, _)) in line.char_indices().enumerate() {
        at[byte] = n;
    }
    at[line.len()] = line.chars().count();

    bytes.iter().map(|byte| at[*byte]).collect()
}

/// A line the editor shows as typed: all of it is the text.
fn typed_line(line: &str, kind: TextKind, hidden: Hidden) -> ShownLine {
    let count = line.chars().count();
    let cols: Vec<usize> = (0..=count).collect();
    let marks = vec![Marks::default(); count];

    ShownLine {
        kind,
        shape: Shape::Typed,
        hidden,
        text: line.to_owned(),
        runs: runs(&marks),
        number: None,
        notes: Vec::new(),
        cols,
    }
}

/// The character that forces an element of `kind` when it opens a line, as `split_line` hides it.
pub(crate) fn lead_mark(kind: TextKind) -> Option<char> {
    match kind {
        TextKind::Heading => Some(FORCE_HEADING),
        TextKind::Action => Some(FORCE_ACTION),
        TextKind::Character => Some(FORCE_CHARACTER),
        TextKind::Transition | TextKind::Centered => Some(FORCE_TRANSITION),
        TextKind::Lyrics => Some(LYRICS),
        _ => None,
    }
}

/// Where the shown part of `line` lies; `None` for a kind the editor shows as typed.
///
/// A forcing character and a mark at the end with the one blank before it are hidden; every
/// other blank is text, so a blank the user types is not lost when the line is shown again.
///
/// ```text
/// forced heading   .INT. KÜCHE - TAG #12A#      hidden: `.` and ` #12A#`
/// forced cue       @mcClane ^                   hidden: `@` and ` ^`
/// centered         >ENDE<                       hidden: `>` and `<`
/// ```
fn split_line(line: &str, kind: TextKind, hide: &[Hide]) -> Option<Split> {
    let end = line.trim_end().len();
    let lead = (line.len() - line.trim_start().len()).min(end);
    let text = &line[lead..end];
    // The byte behind `mark` when it opens the line, else 0.
    let forcing = hide.contains(&Hide::Forcing);
    let after = |mark: char| match forcing && text.starts_with(mark) {
        true => lead + mark.len_utf8(),
        false => 0,
    };
    let mut split = Split {
        start: 0,
        end: line.len(),
        number: None,
    };

    match kind {
        TextKind::Heading => {
            if !text.starts_with("..") {
                split.start = after(FORCE_HEADING);
            }
            if let (_, Some(number)) = split_number(&line[split.start..end]) {
                let token = number.len() + 2 * NUMBER_MARK.len_utf8();
                if hide.contains(&Hide::Number) {
                    split.end = gap_start(line, split.start, end - token);
                }
                split.number = Some(number.to_owned());
            }
        }
        TextKind::Action => split.start = after(FORCE_ACTION),
        TextKind::Character => {
            split.start = after(FORCE_CHARACTER);
            split.end = before_mark(line, split.start, end, DUAL_MARK, forcing);
        }
        TextKind::Transition => split.start = after(FORCE_TRANSITION),
        TextKind::Centered => {
            split.start = after(FORCE_TRANSITION);
            split.end = before_mark(line, split.start, end, CENTER_END, forcing);
        }
        TextKind::Lyrics => split.start = after(LYRICS),
        TextKind::Parenthetical | TextKind::Dialogue => {}
        TextKind::Blank
        | TextKind::Title
        | TextKind::Section
        | TextKind::Synopsis
        | TextKind::Note
        | TextKind::PageBreak => return None,
    }

    Some(split)
}

/// Where the text ends before something that stands at byte `at` of the line: one blank
/// that leads up to it belongs to it.
fn gap_start(line: &str, start: usize, at: usize) -> usize {
    match line[start..at].chars().next_back() {
        Some(blank) if blank.is_whitespace() => at - blank.len_utf8(),
        _ => at,
    }
}

/// Where the text ends when `mark` closes the line (`ANNA ^`); the end of the line without it.
fn before_mark(line: &str, start: usize, end: usize, mark: char, forcing: bool) -> usize {
    match forcing && line[start..end].ends_with(mark) {
        true => gap_start(line, start, end - mark.len_utf8()),
        false => line.len(),
    }
}

/// The characters of `line[range]` as a reader sees them, with what `hide` names taken out.
fn read_body(line: &str, range: Range<usize>, hide: &[Hide]) -> Body {
    let base = range.start;
    let (emphasis_hidden, notes_hidden) =
        (hide.contains(&Hide::Emphasis), hide.contains(&Hide::Notes));
    let mut body = Body::default();
    let mut note = String::new();

    for seen in all_chars(&line[range.clone()]) {
        if seen.marks.boneyard {
            body.boneyard = true;
        }
        if seen.marks.note && notes_hidden {
            note.push(seen.ch);
            continue;
        }
        take_notes(&mut note, body.chars.len(), &mut body.notes);
        if seen.is_mark && emphasis_hidden {
            continue;
        }

        body.chars.push(seen.ch);
        body.marks.push(match emphasis_hidden {
            true => seen.marks.emphasis_only(),
            false => Marks::default(),
        });
        body.escaped.push(emphasis_hidden && seen.escaped);
        body.cols.push(base + seen.at);
    }
    take_notes(&mut note, body.chars.len(), &mut body.notes);
    body.cols.push(range.end);

    body
}

/// The notes in `raw` (`[[a]][[b]]`), put before character `at`; empties `raw`.
fn take_notes(raw: &mut String, at: usize, notes: &mut Vec<ShownNote>) {
    let mut rest = raw.as_str();

    while let Some(inner) = rest.strip_prefix(NOTE_OPEN) {
        let Some(end) = inner.find(NOTE_CLOSE) else {
            break;
        };
        notes.push(ShownNote {
            at,
            text: inner[..end].to_owned(),
        });
        rest = &inner[end + NOTE_CLOSE.len()..];
    }
    raw.clear();
}
