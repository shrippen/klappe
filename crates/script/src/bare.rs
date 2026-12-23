//! The one place that takes notes `[[…]]` out of text. Every reading rule reads the result,
//! every writer changes the typed text through it, so a note disturbs nothing and stays
//! where it was.
//!
//! ```text
//! typed   INT. SAAL [[x]] - [[y]] - TAG
//! text    INT. SAAL - TAG               what parser, pages, lint and reports read
//! map     each byte of the text ─► its byte of the typed text
//! splice  "SAAL" ─► "HOF"   gives   INT. HOF [[x]] - [[y]] - TAG
//! ```

use std::borrow::Cow;
use std::ops::{Deref, Range};

use crate::parse::{heading_prefix, ESCAPE, FORCE_HEADING, NOTE_CLOSE, NOTE_OPEN};

/// The dashes that separate the parts of a heading.
const DASHES: [char; 3] = ['-', '–', '—'];
/// The marks of emphasis.
const MARKS: [char; 2] = ['*', '_'];
const BLANKS: [char; 2] = [' ', '\t'];
const OPEN_PAREN: char = '(';
const CLOSE_PAREN: char = ')';

/// What the text is, for what a note can leave empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Line,
    /// A scene heading: an emptied part goes with one separator.
    Heading,
}

/// What becomes of marks around notes on a line with nothing else: `*[[x]]*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lone {
    /// Such a line is no note line, as with any emphasis: the marks stay.
    Keep,
    /// Within the text of an element the line prints nothing.
    Drop,
}

/// Typed text without its notes, and where each byte of it stands in the typed text.
///
/// A note taken out between two blanks leaves one, none at an edge or inside a bracket.
/// Brackets or a pair of emphasis marks that hold only notes go with them.
#[derive(Debug, Clone)]
pub struct Bare<'a> {
    typed: &'a str,
    text: Cow<'a, str>,
    /// Per byte of `text` its byte of `typed`; empty while the two are the same.
    map: Vec<usize>,
    /// What was taken out: the byte of `text` it stood at and its bytes of `typed`.
    cuts: Vec<(usize, Range<usize>)>,
}

impl<'a> Bare<'a> {
    /// One line of text.
    pub fn of(typed: &'a str) -> Self {
        Self::line(typed, Shape::Line, Lone::Keep)
    }

    /// One scene heading.
    pub fn heading(typed: &'a str) -> Self {
        Self::line(typed, Shape::Heading, Lone::Keep)
    }

    /// The text of an element: line by line, a line of notes only is none.
    pub(crate) fn lines(typed: &'a str) -> Self {
        if !typed.contains(NOTE_OPEN) {
            return Self::same(typed);
        }

        let mut out = Build::default();
        let mut cuts = Vec::new();
        let mut start = 0;
        let mut kept = false;

        for line in typed.split('\n') {
            let at = start;
            start += line.len() + 1;
            let bare = Self::line(line, Shape::Line, Lone::Drop);
            let shift = out.text.len() + usize::from(kept);
            cuts.extend(
                bare.cuts
                    .iter()
                    .map(|(pos, cut)| (shift + pos, at + cut.start..at + cut.end)),
            );
            if !bare.cuts.is_empty() && bare.text.trim().is_empty() {
                continue;
            }

            if kept {
                out.push("\n", at - 1);
            }
            kept = true;
            for (i, c) in bare.text.char_indices() {
                out.push(c.encode_utf8(&mut [0; 4]), at + bare.typed_at(i));
            }
        }

        out.finish(typed, cuts)
    }

    fn same(typed: &'a str) -> Self {
        Bare {
            typed,
            text: Cow::Borrowed(typed),
            map: Vec::new(),
            cuts: Vec::new(),
        }
    }

    fn line(typed: &'a str, shape: Shape, lone: Lone) -> Self {
        // Without a note nothing is copied.
        if !typed.contains(NOTE_OPEN) {
            return Self::same(typed);
        }
        let groups = groups(typed);
        if groups.is_empty() {
            return Self::same(typed);
        }

        let mut out = Build::default();
        let mut cuts = Vec::new();
        let mut at = 0;

        for group in groups {
            // A blank between two notes of one group is one of the text's.
            let blank = typed[group.clone()]
                .find("]] ")
                .map(|i| group.start + i + 2);
            let cut = widened(typed, at, group, lone);
            out.keep(typed, at..cut.start);
            at = close_gap(&mut out, typed, cut.end);
            if let Some(blank) = blank.filter(|_| sits_in_word(&out, typed, at)) {
                out.push(" ", blank);
            }
            if shape == Shape::Heading {
                at = drop_part(&mut out, typed, at);
            }
            cuts.push((out.text.len(), cut));
        }
        out.keep(typed, at..typed.len());

        // Blanks dropped before the end may leave a cut behind the text.
        for (pos, _) in &mut cuts {
            *pos = (*pos).min(out.text.len());
        }

        out.finish(typed, cuts)
    }

    /// The text without notes.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The byte of the typed text the byte `at` of the text comes from.
    pub(crate) fn typed_at(&self, at: usize) -> usize {
        match self.map.is_empty() {
            true => at,
            false => self.map.get(at).copied().unwrap_or(self.typed.len()),
        }
    }

    /// The bytes of the typed text from the first to the last byte of `range`.
    pub(crate) fn typed_span(&self, range: Range<usize>) -> Range<usize> {
        let start = self.typed_at(range.start);
        let end = match range.is_empty() {
            true => start,
            false => self.typed_at(range.end - 1) + 1,
        };

        start..end
    }

    /// The typed text with `with` in place of the bytes `range` of the text. What was taken
    /// out from inside the range follows `with`, so no note is lost.
    pub fn splice(&self, range: Range<usize>, with: &str) -> String {
        let span = self.typed_span(range);
        let mut out = format!("{}{with}", &self.typed[..span.start]);

        for (_, cut) in &self.cuts {
            // The range may start or end at the blank between two notes: `SAAL[[x]] [[y]]TAG`.
            let part = cut.start.max(span.start)..cut.end.min(span.end);
            if part.is_empty() || note_spans(&self.typed[part.clone()]).is_empty() {
                continue;
            }
            if self.typed[..part.start].ends_with(BLANKS) && !out.ends_with(BLANKS) {
                out.push(' ');
            }
            out.push_str(&self.typed[part]);
        }
        out.push_str(&self.typed[span.end..]);

        out
    }

    /// The typed text with the first `from` of the text replaced by `to`; `None` without it.
    pub fn replace(&self, from: &str, to: &str) -> Option<String> {
        let at = self.text.find(from)?;

        Some(self.splice(at..at + from.len(), to))
    }

    /// The typed text with `change` applied to all but what was taken out.
    pub(crate) fn map_text(&self, change: impl Fn(&str) -> String) -> String {
        let mut out = String::new();
        let mut at = 0;

        for (_, cut) in &self.cuts {
            if cut.start < at {
                continue;
            }
            out.push_str(&change(&self.typed[at..cut.start]));
            out.push_str(&self.typed[cut.clone()]);
            at = cut.end;
        }
        out.push_str(&change(&self.typed[at..]));

        out
    }

    /// The notes, without their brackets, each with the byte of the text it stood at.
    pub(crate) fn notes(&self) -> Vec<(usize, &'a str)> {
        let typed = self.typed;

        self.cuts
            .iter()
            .flat_map(|(at, cut)| {
                let cut = &typed[cut.clone()];
                note_spans(cut).into_iter().map(move |span| {
                    let inner = span.start + NOTE_OPEN.len()..span.end - NOTE_CLOSE.len();

                    (*at, &cut[inner])
                })
            })
            .collect()
    }

    /// Whether the line holds notes and nothing else.
    pub(crate) fn is_notes_only(&self) -> bool {
        !self.cuts.is_empty() && self.text.trim().is_empty()
    }
}

/// The bytes of each note `[[…]]` of `line`; `\[[` opens none.
fn note_spans(line: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut chars = line.char_indices();

    while let Some((at, c)) = chars.next() {
        if c == ESCAPE {
            chars.next();
            continue;
        }
        if !line[at..].starts_with(NOTE_OPEN) {
            continue;
        }
        let body = at + NOTE_OPEN.len();
        let Some(close) = line[body..].find(NOTE_CLOSE) else {
            continue;
        };
        let end = body + close + NOTE_CLOSE.len();
        spans.push(at..end);
        while chars.as_str().len() > line.len() - end {
            chars.next();
        }
    }

    spans
}

/// The notes of `line`, those with only blanks between them as one stretch.
fn groups(line: &str) -> Vec<Range<usize>> {
    let mut groups: Vec<Range<usize>> = Vec::new();

    for span in note_spans(line) {
        match groups.last_mut() {
            Some(last) if line[last.end..span.start].trim().is_empty() => last.end = span.end,
            _ => groups.push(span),
        }
    }

    groups
}

/// `cut` with the brackets and pairs of marks around it that hold nothing else; `from` is
/// where the text not yet taken begins.
fn widened(line: &str, from: usize, mut cut: Range<usize>, lone: Lone) -> Range<usize> {
    loop {
        let before = line[from..cut.start].trim_end_matches(BLANKS);
        let after = line[cut.end..].trim_start_matches(BLANKS);
        let open = from + before.len();
        let close = line.len() - after.len();

        if before.ends_with(OPEN_PAREN) && after.starts_with(CLOSE_PAREN) {
            cut = open - 1..close + 1;
            continue;
        }
        let Some(run) = mark_pair(&line[..open], &line[close..], lone) else {
            return cut;
        };
        cut = open - run..close + run;
    }
}

/// The length of the run of marks that closes `head` and opens `tail`, if the two are a
/// pair around nothing: `*[[x]]*`, not the stars of `*[[x]]*fett**`.
fn mark_pair(head: &str, tail: &str, keep: Lone) -> Option<usize> {
    let mark = head.chars().next_back().filter(|c| MARKS.contains(c))?;
    let outer = head.trim_end_matches(mark);
    let rest = tail.trim_start_matches(mark);
    let run = head.len() - outer.len();
    let kept = keep == Lone::Keep && outer.trim().is_empty() && rest.trim().is_empty();
    let alone =
        |c: Option<char>, bracket: char| c.is_none_or(|c| c == bracket || BLANKS.contains(&c));
    let pair = !kept
        && tail.len() - rest.len() == run
        && alone(outer.chars().next_back(), OPEN_PAREN)
        && alone(rest.chars().next(), CLOSE_PAREN);

    pair.then_some(run)
}

/// Settles the blanks where something was taken out: the text so far is in `out`, the rest
/// starts at byte `at`. Returns where to go on.
fn close_gap(out: &mut Build, line: &str, at: usize) -> usize {
    let tail = &line[at..];
    let next = tail.trim_start_matches(BLANKS);
    let go_on = line.len() - next.len();

    // A mark that opens or closes around the note is not seen: `ist *[[x]] da*`.
    let before = out.text.trim_end_matches(MARKS);
    let marks = &out.text[before.len()..];
    let paired = marks.is_empty() || tail.contains(marks);
    let open = before.is_empty() || before.ends_with(BLANKS) || before.ends_with(OPEN_PAREN);
    let at = if paired && open { go_on } else { at };

    let after = next.trim_start_matches(MARKS);
    let closing = &next[..next.len() - after.len()];
    let closes = match closing.is_empty() {
        true => after.is_empty() || after.starts_with(CLOSE_PAREN),
        false => out.text.contains(closing) && (after.is_empty() || after.starts_with(BLANKS)),
    };
    if closes {
        out.trim_end();
    }

    at
}

/// Whether the text goes on right after the cut with no blank or edge on either side.
fn sits_in_word(out: &Build, line: &str, at: usize) -> bool {
    let before = out.text.chars().next_back();
    let after = line[at..].chars().next();
    let inner = |c: char, edge: char| !BLANKS.contains(&c) && c != edge;

    before.is_some_and(|c| inner(c, OPEN_PAREN)) && after.is_some_and(|c| inner(c, CLOSE_PAREN))
}

/// A heading part the notes left empty goes with one separator: `SAAL - [[x]] - TAG`.
fn drop_part(out: &mut Build, line: &str, at: usize) -> usize {
    let head = out.text.trim_end_matches(BLANKS);
    let after_dash = head
        .strip_suffix(DASHES)
        .is_some_and(|h| h.ends_with(BLANKS) && !is_prefix_only(h));
    let open = head
        .strip_suffix(DASHES)
        .is_some_and(|h| h.ends_with(BLANKS));
    let next = line[at..].trim_start_matches(BLANKS);

    // Nothing follows: the separator before the part goes.
    if next.is_empty() && open {
        let keep = head.strip_suffix(DASHES).unwrap_or(head).trim_end().len();
        out.truncate(keep);
        return at;
    }

    // Separators on both sides: the second goes. `INT. - TAG` keeps the one it has.
    let separated = next
        .strip_prefix(DASHES)
        .filter(|rest| rest.is_empty() || rest.starts_with(BLANKS));
    match separated {
        Some(rest) if after_dash => line.len() - rest.trim_start_matches(BLANKS).len(),
        _ => at,
    }
}

/// Whether `head` is just the prefix of a heading: `INT.`, `.`.
fn is_prefix_only(head: &str) -> bool {
    let word = head.trim().trim_end_matches(FORCE_HEADING);
    let prefix = heading_prefix(head.trim_start()).unwrap_or(0);

    word.chars().count() <= prefix
}

/// The text being built, with the place of each byte.
#[derive(Default)]
struct Build {
    text: String,
    map: Vec<usize>,
}

impl Build {
    /// Appends `piece`, which stands at byte `at` of the typed text.
    fn push(&mut self, piece: &str, at: usize) {
        self.text.push_str(piece);
        self.map.extend(at..at + piece.len());
    }

    fn keep(&mut self, typed: &str, range: Range<usize>) {
        if range.is_empty() {
            return;
        }

        self.push(&typed[range.clone()], range.start);
    }

    fn truncate(&mut self, len: usize) {
        self.text.truncate(len);
        self.map.truncate(len);
    }

    fn trim_end(&mut self) {
        let len = self.text.trim_end_matches(BLANKS).len();
        // Blanks before closing marks: `*da [[x]]*`.
        let marks = self.text.trim_end_matches(MARKS).len();
        if len == self.text.len() && marks < len {
            return;
        }

        self.truncate(len);
    }

    fn finish(self, typed: &str, cuts: Vec<(usize, Range<usize>)>) -> Bare<'_> {
        Bare {
            typed,
            text: Cow::Owned(self.text),
            map: self.map,
            cuts,
        }
    }
}

/// Text of the screenplay that rules read: it derefs to the text without notes, `typed` is
/// the text as it stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Noted {
    typed: String,
    /// `None` while there is no note.
    bare: Option<String>,
}

impl Noted {
    /// The text of a scene heading.
    pub fn heading(typed: impl Into<String>) -> Self {
        Self::read(typed.into(), Shape::Heading)
    }

    fn read(typed: String, shape: Shape) -> Self {
        let bare = match Bare::line(&typed, shape, Lone::Keep).text {
            Cow::Borrowed(_) => None,
            Cow::Owned(text) => Some(text.trim().to_owned()),
        };

        Noted { typed, bare }
    }

    /// The text with its notes.
    pub fn typed(&self) -> &str {
        &self.typed
    }
}

impl Deref for Noted {
    type Target = str;

    fn deref(&self) -> &str {
        self.bare.as_deref().unwrap_or(&self.typed)
    }
}

impl From<String> for Noted {
    fn from(typed: String) -> Self {
        Self::read(typed, Shape::Line)
    }
}

impl From<&str> for Noted {
    fn from(typed: &str) -> Self {
        Self::read(typed.to_owned(), Shape::Line)
    }
}

impl PartialEq<str> for Noted {
    fn eq(&self, other: &str) -> bool {
        &**self == other
    }
}

impl PartialEq<&str> for Noted {
    fn eq(&self, other: &&str) -> bool {
        &**self == *other
    }
}

impl PartialEq<String> for Noted {
    fn eq(&self, other: &String) -> bool {
        &**self == other
    }
}
