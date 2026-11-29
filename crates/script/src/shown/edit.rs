//! One change of a shown line, written back as a source line: what the change keeps, what
//! it reads as, and the lines of a splice.

use std::ops::Range;

use super::lead::{behind, leads, End, Lead};
use super::read::reads_right;
use super::write::{write_body, Part};
use super::{read_body, shown_lines, split_line, Body, Hide, Shape, ShownLine, ShownNote, Split};
use crate::{Marks, Run, Splice, TextKind};

/// One change of a shown line: the characters `removed` of its text are replaced by what
/// was `typed`, and `runs` is the emphasis of the whole new text. A change of the emphasis
/// alone removes and types nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineEdit {
    pub removed: Range<usize>,
    pub typed: String,
    pub runs: Vec<Run>,
}

/// The source line for one change of a line that was `old`, of `kind` and `shape` when it
/// was shown with `hide`.
///
/// - What the change does not touch stays: its backslashes (`\*`), the notes (a note stands
///   before the character it stood before; where that is gone, behind what was typed) and
///   the number.
/// - Only what was typed is read as Fountain: `*x*` is italic, `INT.` a heading.
/// - The kind follows the text: unchanged unless the visible text now reads as another kind
///   than before (or nothing old is left). If the line would read otherwise, the forcing
///   character is left out or the one of the kind put in front (without `Hide::Forcing` it
///   is visible text).
/// - The written line is read again; typed text that damages its neighbours is written
///   literally.
///
/// `typed` is one line. To remove a line, use [`splice_lines`].
pub fn edit_line(
    old: &str,
    kind: TextKind,
    shape: Shape,
    hide: &[Hide],
    change: &LineEdit,
) -> String {
    edit(old, kind, shape, hide, change, Untouched::Keep)
}

/// Whether an edit that changes nothing gives the line back as it is, or writes it again.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Untouched {
    Keep,
    /// Only the tests write a line that is not touched again.
    #[cfg_attr(not(test), allow(dead_code))]
    Rewrite,
}

/// Which of the notes of a line an edit keeps; a change over a line break shares them out.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notes {
    All,
    /// Those that stand before the character with this index.
    Before(usize),
    /// Those that stand before this character or later.
    From(usize),
}

pub(crate) fn edit(
    old: &str,
    kind: TextKind,
    shape: Shape,
    hide: &[Hide],
    change: &LineEdit,
    untouched: Untouched,
) -> String {
    edit_notes(old, kind, shape, hide, change, (untouched, Notes::All))
}

/// `edit`, keeping only the notes `keep` names.
pub(crate) fn edit_notes(
    old: &str,
    kind: TextKind,
    shape: Shape,
    hide: &[Hide],
    change: &LineEdit,
    (untouched, keep): (Untouched, Notes),
) -> String {
    let split = split_line(old, kind, hide).filter(|_| shape == Shape::Shown);
    let Some(split) = split else {
        return typed_edit(old, change);
    };

    let mut before = read_body(old, split.start..split.end, hide);
    let all = before.notes.len();
    before.notes.retain(|note| match keep {
        Notes::All => true,
        Notes::Before(at) => note.at < at,
        Notes::From(at) => note.at >= at,
    });
    let shared_out = before.notes.len() != all;
    let plan = plan(&before, change, hide.contains(&Hide::Emphasis));

    // The line is not touched: it stays as it is, even if it is not canonical.
    let same = !shared_out
        && plan.chars == before.chars
        && plan.marks == before.marks
        && plan.notes == before.notes;
    if untouched == Untouched::Keep && same {
        return old.to_owned();
    }
    if plan.chars.is_empty() && before.notes.is_empty() {
        // Marks around nothing (`__`) and a forcing mark alone have no text to write.
        return match before.chars.is_empty() {
            true => old.to_owned(),
            false => String::new(),
        };
    }

    rewrite(old, &split, &before, &plan, (kind, hide))
}

/// A line the editor shows as typed: the change applies to the line itself.
fn typed_edit(old: &str, change: &LineEdit) -> String {
    let chars: Vec<char> = old.chars().collect();
    let start = change.removed.start.min(chars.len());
    let end = change.removed.end.clamp(start, chars.len());
    let part = |range: Range<usize>| chars[range].iter().collect::<String>();

    format!(
        "{}{}{}",
        part(0..start),
        change.typed,
        part(end..chars.len())
    )
}

/// The new shown text of a line, what each character brings along, and where the change is.
struct Plan {
    chars: Vec<char>,
    marks: Vec<Marks>,
    escaped: Vec<bool>,
    notes: Vec<ShownNote>,
    /// Where the typed characters stand in `chars`.
    typed: Range<usize>,
    /// How many characters of the old text are left.
    kept: usize,
}

impl Plan {
    /// The same, with what was typed protected by backslashes.
    fn literal(&self) -> Plan {
        let mut escaped = self.escaped.clone();
        escaped[self.typed.clone()].fill(true);

        Plan {
            escaped,
            ..self.copy()
        }
    }

    /// The same with every character protected (a typed `_` can turn an earlier one into
    /// emphasis).
    fn guarded(&self) -> Plan {
        Plan {
            escaped: vec![true; self.chars.len()],
            ..self.copy()
        }
    }

    /// The same without emphasis and with every character protected.
    fn plain(&self) -> Plan {
        Plan {
            marks: vec![Marks::default(); self.chars.len()],
            escaped: vec![true; self.chars.len()],
            ..self.copy()
        }
    }

    fn copy(&self) -> Plan {
        Plan {
            chars: self.chars.clone(),
            marks: self.marks.clone(),
            escaped: self.escaped.clone(),
            notes: self.notes.clone(),
            typed: self.typed.clone(),
            kept: self.kept,
        }
    }
}

/// `old` with `cut` replaced by `new`.
fn spliced<T: Clone>(old: &[T], cut: &Range<usize>, new: &[T]) -> Vec<T> {
    [&old[..cut.start], new, &old[cut.end..]].concat()
}

/// The text after `change`, with the notes and backslashes of the old text carried along.
fn plan(before: &Body, change: &LineEdit, emphasis_hidden: bool) -> Plan {
    let len = before.chars.len();
    let start = change.removed.start.min(len);
    let cut = start..change.removed.end.clamp(start, len);
    let typed: Vec<char> = change.typed.chars().collect();

    let chars = spliced(&before.chars, &cut, &typed);
    let marks = match emphasis_hidden {
        true => marks_of(&change.runs, chars.len()),
        false => vec![Marks::default(); chars.len()],
    };
    // A note stays before its character; where that is gone, it moves behind the typed text.
    let notes = before
        .notes
        .iter()
        .map(|note| ShownNote {
            at: match note.at < cut.start {
                true => note.at,
                false => note.at.max(cut.end) - cut.len() + typed.len(),
            },
            text: note.text.clone(),
        })
        .collect();

    Plan {
        escaped: spliced(&before.escaped, &cut, &vec![false; typed.len()]),
        typed: start..start + typed.len(),
        kept: len - cut.len(),
        chars,
        marks,
        notes,
    }
}

/// What the line is written from.
pub(super) struct Target<'a> {
    pub(super) old: &'a str,
    pub(super) split: &'a Split,
    pub(super) kind: TextKind,
    hide: &'a [Hide],
    /// The kind the written line has to read as.
    pub(super) reads: TextKind,
    above: Above,
}

/// The line `old` written again for `plan`.
fn rewrite(
    old: &str,
    split: &Split,
    before: &Body,
    plan: &Plan,
    (kind, hide): (TextKind, &[Hide]),
) -> String {
    let (reads, above) = target_kind(old, (kind, hide), before, plan);
    let target = Target {
        old,
        split,
        kind,
        hide,
        reads,
        above,
    };

    // Typed text may damage its neighbours (`*` behind italic text): then it is literal; then
    // every character is protected; when even that fails, nothing is emphasis.
    let mut result = written(&target, plan);
    if result.is_err() && !plan.typed.is_empty() {
        result = written(&target, &plan.literal());
    }
    if result.is_err() {
        result = written(&target, &plan.guarded());
    }
    if result.is_err() {
        result = written(&target, &plan.plain());
    }

    result.unwrap_or_else(|line| line)
}

/// What stands above a line: a blank, or text (which makes `INT. KÜCHE` action).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Above {
    Blank,
    Text,
}

/// A shown text as a source line, as `kind` reads it: a cue has speech below it, speech a
/// cue above it, anything else stands alone.
fn read_in(line: &str, kind: TextKind, above: Above, hide: &[Hide]) -> ShownLine {
    let (source, at) = match (kind, above) {
        (TextKind::Character, _) => (format!("{line}\nx"), 0),
        (TextKind::Parenthetical | TextKind::Dialogue, _) => (format!("ANNA\n{line}"), 1),
        (TextKind::Action, Above::Text) => (format!("x\n{line}"), 1),
        _ => (line.to_owned(), 0),
    };

    shown_lines(&source, hide).swap_remove(at)
}

/// The kind the new line has to read as, and what stands above it when it is read: the old
/// kind while the visible text reads as before (the hidden marks held it), else the kind
/// the new text reads as. One rule, also when the whole text is replaced: a cue renamed
/// stays a cue.
///
/// A line that does not read as its kind by itself is action because of the line above it
/// (`>Text` under a line of action); it stays so.
///
/// Example: `*INT.* KÜCHE` is action; without the emphasis it stays action.
fn target_kind(
    old: &str,
    (kind, hide): (TextKind, &[Hide]),
    before: &Body,
    plan: &Plan,
) -> (TextKind, Above) {
    let reads =
        |chars: &[char]| read_in(&chars.iter().collect::<String>(), kind, Above::Blank, &[]).kind;
    if read_in(old, kind, Above::Blank, hide).kind != kind {
        return (kind, Above::Text);
    }

    let new = reads(&plan.chars);
    // A note line shows its marks: with emphasis in the text it cannot be one.
    let emphasized = plan.marks.iter().any(Marks::has_emphasis);
    match new != reads(&before.chars) && !(new == TextKind::Note && emphasized) {
        true => (new, Above::Blank),
        false => (kind, Above::Blank),
    }
}

/// The line for `plan` that reads as the target kind, with the text and emphasis the change
/// left alone as written; the first line it tried if none does.
fn written(target: &Target, plan: &Plan) -> Result<String, String> {
    let part = Part {
        chars: &plan.chars,
        marks: &plan.marks,
        escaped: &plan.escaped,
        notes: &plan.notes,
    };
    let (body, effective) = write_body(&part);
    let old_tail = &target.old[target.split.end..];
    let mut first = None;
    let mut kind_held = false;
    let forcing_hidden = target.hide.contains(&Hide::Forcing);

    for (lead, how, end) in leads(target, old_tail) {
        // A character put in front is only for a kind that was read wrong, or, when it hides,
        // for text that it would show.
        if how == Lead::Added && kind_held && !forcing_hidden {
            continue;
        }

        let tail = behind(old_tail, end, target.kind);
        // A blank typed at the end must not become the blank that leads up to a mark behind it.
        let apart = end != End::Guarded
            && body.ends_with(char::is_whitespace)
            && tail.starts_with(|c: char| !c.is_whitespace());
        let gap = if apart { " " } else { "" };
        let line = format!("{lead}{body}{gap}{tail}");
        let read = read_in(&line, target.kind, target.above, target.hide);
        kind_held |= read.kind == target.reads;

        // A forcing character that shows is not part of the text. A line that shows its marks
        // (a section) has no hidden text to compare.
        let skip = usize::from(how == Lead::Added && !forcing_hidden);
        let right = read.kind == target.reads
            && (is_typed_kind(read.kind)
                || reads_right(&read, skip, &part, (&effective, &plan.typed)));
        if right {
            return Ok(line);
        }

        first.get_or_insert(line);
    }

    Err(first.unwrap_or_default())
}

/// The kinds the editor shows with their marks.
fn is_typed_kind(kind: TextKind) -> bool {
    matches!(
        kind,
        TextKind::Blank
            | TextKind::Title
            | TextKind::Section
            | TextKind::Synopsis
            | TextKind::Note
            | TextKind::PageBreak
    )
}

/// The emphasis of each of `len` characters; what no run covers is plain.
pub(crate) fn marks_of(runs: &[Run], len: usize) -> Vec<Marks> {
    let mut marks = vec![Marks::default(); len];

    for run in runs {
        for mark in marks.iter_mut().take(run.end).skip(run.start) {
            *mark = run.marks.emphasis_only();
        }
    }

    marks
}
/// `source` with the lines `lines` replaced by `new`, as the lines that change: the lines
/// both sides share at the start and the end are left out, so a line that stays is never
/// part of the splice. An empty range inserts, an empty `new` deletes. A range past the end
/// is cut to the lines there are.
pub fn splice_lines(source: &str, lines: Range<usize>, new: &[String]) -> Splice {
    let old: Vec<&str> = source.split('\n').collect();
    let from = lines.start.min(old.len());
    let to = lines.end.clamp(from, old.len());
    let old = &old[from..to];

    let head = old
        .iter()
        .zip(new)
        .take_while(|(a, b)| **a == b.as_str())
        .count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| **a == b.as_str())
        .count();

    Splice {
        from: from + head,
        to: to - tail,
        lines: new[head..new.len() - tail].to_vec(),
    }
}
