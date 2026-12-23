//! The format check (K-23): the places of a screenplay's text that Fountain reads other than
//! meant, or that only disturb. It reads the lines as `parse_located` does and finds what the
//! parser's rules give away; no second reading of Fountain.

use std::collections::HashSet;
use std::ops::Range;

use klappe_model::{character_key, FormatCheck, FormatChecks};

use crate::assist::heading_time;
use crate::bare::Bare;
use crate::parse::{
    boneyard_spans, heading_prefix, FORCE_ACTION, FORCE_HEADING, NOTE_CLOSE, NOTE_OPEN,
};
use crate::text::unify_newlines;
use crate::{located_kinds, parse_located, split_number, TextKind};

/// A cue longer than this is mostly an action line.
const CUE_MAX_CHARS: usize = 30;
/// A line that ends like this is a sentence, no cue.
const SENTENCE_END: [char; 4] = ['.', '!', '?', ':'];
/// A cue is at most this many words.
const CUE_MAX_WORDS: usize = 3;
const OPEN_PAREN: char = '(';
const CLOSE_PAREN: char = ')';
const BLANKS: [char; 2] = [' ', '\t'];
/// The typographic apostrophe, as in `O’BRIEN`.
const APOSTROPHE: char = '\u{2019}';

/// A place of the text: line `line` from byte `start` to just before byte `end`, counted from 0
/// (the whole line when `start` is 0 and `end` its length).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub start: usize,
    pub end: usize,
    pub problem: FormatCheck,
}

/// What each line of the text is, and which lines the check leaves alone.
struct Doc<'a> {
    lines: Vec<&'a str>,
    /// Each line as the rules read it.
    bare: Vec<Bare<'a>>,
    kinds: Vec<TextKind>,
    /// Lines of a boneyard.
    boneyard: Vec<bool>,
    /// Lines that start inside a `[[note]]` of an earlier line.
    in_note: Vec<bool>,
    /// The names the text uses as cues somewhere, as `cue_key` writes them: only these count
    /// as a cue in lower case, else a short action line (`Stille`) would.
    cues: HashSet<String>,
}

/// The problems of `text`, in text order, all checks on.
pub fn check(text: &str) -> Vec<Finding> {
    check_with(text, &FormatChecks::default())
}

/// The problems of `text` that `checks` asks for, in text order. Notes, boneyards and the
/// title page are never reported.
pub fn check_with(text: &str, checks: &FormatChecks) -> Vec<Finding> {
    let text = unify_newlines(text);
    let read = parse_located(&text);
    let kinds = located_kinds(&text, &read);
    let cues = read
        .iter()
        .filter_map(|l| match &l.element {
            crate::Element::Character { name, .. } => Some(cue_key(name)),
            _ => None,
        })
        .collect();
    let mut lines: Vec<&str> = text.split('\n').collect();
    // The break after the last line starts no line.
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }

    let doc = Doc {
        boneyard: boneyard_flags(&text, lines.len()),
        in_note: note_flags(&lines),
        bare: lines.iter().map(|l| Bare::of(l)).collect(),
        lines,
        kinds,
        cues,
    };
    let mut found = Vec::new();

    for line in 0..doc.lines.len() {
        if doc.boneyard[line] {
            continue;
        }

        if checks.is_on(FormatCheck::EdgeSpace) {
            edge_space(&doc, line, &mut found);
        }
        if checks.is_on(FormatCheck::DoubleBlank) {
            double_blank(&doc, line, &mut found);
        }
        if checks.is_on(FormatCheck::LowercaseCharacter) {
            lowercase_cue(&doc, line, &mut found);
        }
        if checks.is_on(FormatCheck::OrphanParenthetical) {
            orphan_paren(&doc, line, &mut found);
        }
        if checks.is_on(FormatCheck::HeadingWithoutTime) {
            no_time(&doc, line, &mut found);
        }
    }

    found.sort_by_key(|f| (f.line, f.start));

    found
}

/// Per line: the line holds a part of a `/* … */`.
fn boneyard_flags(text: &str, count: usize) -> Vec<bool> {
    let mut flags = vec![false; count];

    for span in boneyard_spans(text) {
        let first = text[..span.start].matches('\n').count();
        let last = text[..span.end].matches('\n').count();
        for flag in flags.iter_mut().take(last + 1).skip(first) {
            *flag = true;
        }
    }

    flags
}

/// Per line: it starts inside a note that an earlier line opened. A blank line ends a note.
fn note_flags(lines: &[&str]) -> Vec<bool> {
    let mut open = false;
    let mut flags = Vec::with_capacity(lines.len());

    for line in lines {
        if line.trim().is_empty() {
            open = false;
        }
        flags.push(open);

        let mut rest = *line;
        loop {
            let mark = if open { NOTE_CLOSE } else { NOTE_OPEN };
            let Some(at) = rest.find(mark) else {
                break;
            };
            open = !open;
            rest = &rest[at + mark.len()..];
        }
    }

    flags
}

/// A cue name as the text's names are compared: as cues are (`ß` with `SS`, any case) and
/// with either apostrophe, so `GROßMUTTER` is `GROSSMUTTER`.
fn cue_key(name: &str) -> String {
    character_key(&name.replace(APOSTROPHE, "'"))
}

impl Doc<'_> {
    /// The text uses `name` as a cue somewhere.
    fn knows(&self, name: &str) -> bool {
        self.cues.contains(&cue_key(name))
    }

    fn is_blank(&self, line: usize) -> bool {
        self.kinds[line] == TextKind::Blank
    }

    /// The line before is blank (or there is none).
    fn after_blank(&self, line: usize) -> bool {
        let before = (0..line).rev().find(|&i| !self.bare[i].is_notes_only());

        before.is_none_or(|i| self.is_blank(i))
    }

    /// A line of text follows.
    fn text_follows(&self, line: usize) -> bool {
        let next = (line + 1..self.lines.len()).find(|&i| !self.bare[i].is_notes_only());

        next.is_some_and(|i| !self.is_blank(i))
    }

    /// The line as the rules read it.
    fn read(&self, line: usize) -> &str {
        self.bare[line].text().trim()
    }

    /// The bytes of the line that `read` stands on.
    fn trimmed(&self, line: usize) -> Range<usize> {
        let bare = &self.bare[line];
        let start = bare.text().len() - bare.text().trim_start().len();

        bare.typed_span(start..start + self.read(line).len())
    }

    /// The line reads no note: none runs into it, none stays open on it.
    fn is_plain(&self, line: usize) -> bool {
        !self.in_note[line] && !self.read(line).contains(NOTE_OPEN)
    }

    fn found(&self, line: usize, span: Range<usize>, problem: FormatCheck) -> Finding {
        Finding {
            line,
            start: span.start,
            end: span.end,
            problem,
        }
    }
}

/// Blanks at the end, and at the start of a heading, cue or transition: an action may be
/// indented in Fountain, dialogue and centered text are indented by habit.
fn edge_space(doc: &Doc, line: usize, found: &mut Vec<Finding>) {
    let text = doc.lines[line];
    if doc.kinds[line] == TextKind::Title || !doc.is_plain(line) || text.is_empty() {
        return;
    }

    let end = text.trim_end_matches(BLANKS).len();
    if end < text.len() {
        found.push(doc.found(line, end..text.len(), FormatCheck::EdgeSpace));
    }

    let start = text.len() - text.trim_start_matches(BLANKS).len();
    let marked = matches!(
        doc.kinds[line],
        TextKind::Heading | TextKind::Character | TextKind::Transition
    );
    if start > 0 && start < text.len() && marked {
        found.push(doc.found(line, 0..start, FormatCheck::EdgeSpace));
    }
}

/// The second blank line of a row, not on the title page and not before the first element.
fn double_blank(doc: &Doc, line: usize, found: &mut Vec<Finding>) {
    if line == 0 || !doc.is_blank(line) || !doc.is_blank(line - 1) || doc.boneyard[line - 1] {
        return;
    }

    let started =
        (0..line).any(|i| !doc.is_blank(i) && doc.kinds[i] != TextKind::Title && !doc.boneyard[i]);
    if started {
        found.push(doc.found(line, 0..0, FormatCheck::DoubleBlank));
    }
}

/// A line alone after a blank, text right below, that would be a cue in capitals.
fn lowercase_cue(doc: &Doc, line: usize, found: &mut Vec<Finding>) {
    let text = doc.read(line);
    let plain = doc.kinds[line] == TextKind::Action && doc.is_plain(line);
    if !plain || !doc.after_blank(line) || !doc.text_follows(line) {
        return;
    }
    if text.chars().count() > CUE_MAX_CHARS || text.ends_with(SENTENCE_END) {
        return;
    }
    if text.starts_with(FORCE_ACTION) || heading_prefix(text).is_some() || !is_name(text) {
        return;
    }

    // Only a line with lowercase letters is read as action; its capitals are a cue.
    let capitals = text.to_uppercase();
    if capitals == text {
        return;
    }
    let read = parse_located(&format!("{capitals}\nx"));
    let cue = read.first().is_some_and(
        |l| matches!(&l.element, crate::Element::Character { name, .. } if doc.knows(name)),
    );
    if cue {
        found.push(doc.found(line, doc.trimmed(line), FormatCheck::LowercaseCharacter));
    }
}

/// One to three words of letters, hyphens and apostrophes (also `’`) (a full stop after a word that is no
/// last one: `Dr.`), and at most one extension `(…)` at the end: `anna (off)`.
fn is_name(text: &str) -> bool {
    let name = match text
        .strip_suffix(CLOSE_PAREN)
        .and_then(|t| t.rsplit_once(OPEN_PAREN))
    {
        Some((name, extension)) if !extension.contains(OPEN_PAREN) => name,
        Some(_) => return false,
        None => text,
    };
    let words: Vec<&str> = name.split_whitespace().collect();
    let last = words.len().saturating_sub(1);
    let word = |(at, w): (usize, &&str)| {
        let w = if at < last {
            w.strip_suffix('.').unwrap_or(w)
        } else {
            w
        };
        !w.is_empty()
            && w.chars()
                .all(|c| c.is_alphabetic() || c == '-' || c == '\'' || c == APOSTROPHE)
    };

    (1..=CUE_MAX_WORDS).contains(&words.len()) && words.iter().enumerate().all(word)
}

/// A `(…)` line after a blank line: no cue or dialogue stands before it.
fn orphan_paren(doc: &Doc, line: usize, found: &mut Vec<Finding>) {
    let text = doc.read(line);
    let plain = doc.kinds[line] == TextKind::Action && doc.is_plain(line);
    let paren = text.starts_with(OPEN_PAREN) && text.ends_with(CLOSE_PAREN);
    if plain && paren && doc.after_blank(line) {
        found.push(doc.found(line, doc.trimmed(line), FormatCheck::OrphanParenthetical));
    }
}

/// A heading with no time of day; one forced with `.` is the author's choice.
fn no_time(doc: &Doc, line: usize, found: &mut Vec<Finding>) {
    let text = doc.read(line);
    if doc.kinds[line] != TextKind::Heading || text.starts_with(FORCE_HEADING) {
        return;
    }

    if heading_time(split_number(text).0).is_none() {
        found.push(doc.found(line, doc.trimmed(line), FormatCheck::HeadingWithoutTime));
    }
}
