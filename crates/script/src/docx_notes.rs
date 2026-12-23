//! A book read once for Word, as the PDF reads it. The parser knows no note over several
//! lines, so the notes are taken out of each element afterwards: `[[0]]`, `[[1]]`, … stand
//! where they were.
//!
//! ```text
//! typed      Er [[lang        line 0: opens note 0
//!            und breit]] da.  line 1: starts inside
//! element    Action           "Er [[0]] da."
//! ```

use std::collections::VecDeque;
use std::ops::Range;

use crate::inline::plain_text;
use crate::parse::{
    boneyard_lines, boneyard_spans, parse, parse_located, title_page_span, ESCAPE, NOTE_CLOSE,
    NOTE_OPEN,
};
use crate::text::unify_newlines;
use crate::{Element, Located, Noted, Script};

/// The book and the notes' texts by the number that stands for each.
pub(crate) struct Book {
    pub script: Script,
    pub notes: Vec<String>,
}

/// Reads `text`; `numbers` are the scene numbers to print, one per heading in book order.
pub(crate) fn read(text: &str, numbers: &[String]) -> Book {
    let text = unify_newlines(text);
    let lines = Lines::of(&text);

    let mut title_page = parse(&text).title_page;
    lines.mark_title(&mut title_page, title_page_span(&text));

    // Numbers go to the headings before any is dropped, so none moves up.
    let mut numbers = numbers.iter();
    let mut elements = Vec::new();
    for mut located in parse_located(&text) {
        if let Element::SceneHeading { number, .. } = &mut located.element {
            *number = numbers.next().cloned();
        }
        elements.extend(lines.mark(located));
    }

    Book {
        script: Script {
            title_page,
            elements,
        },
        notes: lines.notes,
    }
}

/// What the notes do on each typed line.
struct Lines {
    notes: Vec<String>,
    /// The line starts inside a note.
    inside: Vec<bool>,
    /// The notes that open on the line.
    opens: Vec<Vec<usize>>,
    /// The line starts inside a boneyard, so the parser joins it to the one before.
    joined: Vec<bool>,
}

impl Lines {
    fn of(text: &str) -> Self {
        let bare = blank_boneyards(text);
        let found = find_notes(&bare);
        let mut next = 0;
        let mut inside = Vec::new();
        let mut opens = Vec::new();
        let mut start = 0;

        for line in bare.split('\n') {
            inside.push(next > 0 && found[next - 1].end > start);

            let end = start + line.len() + 1;
            let first = next;
            while found.get(next).is_some_and(|note| note.start < end) {
                next += 1;
            }
            opens.push((first..next).collect());
            start = end;
        }

        Lines {
            notes: found.iter().map(|note| note_text(&bare, note)).collect(),
            inside,
            opens,
            joined: boneyard_lines(text),
        }
    }

    /// A cursor for the parser's line that starts on the typed line `line`.
    fn cursor(&self, line: usize) -> Cursor {
        let joined = self.joined.iter().skip(line + 1).take_while(|&&j| j);
        let last = line + joined.count();

        Cursor {
            inside: self.inside[line],
            opens: self.opens[line..=last].iter().flatten().copied().collect(),
        }
    }

    /// The element with its notes marked; none if it stands in a note entirely, and a note
    /// if nothing but notes is left.
    fn mark(&self, located: Located) -> Option<Element> {
        let Located { element, lines } = located;
        let first = lines.first().copied().unwrap_or_default();
        let marked = |text: &str| self.mark_lines(&lines, text);

        let (element, shown) = match element {
            Element::SceneHeading { text, number } => {
                let shown = marked(text.typed());
                let text = Noted::heading(shown.clone());
                (Element::SceneHeading { text, number }, shown)
            }
            Element::Character {
                name,
                extension,
                dual,
            } => {
                let mut cursor = self.cursor(first);
                let shown = cursor.mark(name.typed());
                let extension = extension
                    .map(|e| cursor.mark(e.typed()))
                    .filter(|e| !e.is_empty());
                let element = Element::Character {
                    name: shown.as_str().into(),
                    extension: extension.map(Noted::from),
                    dual,
                };
                (element, shown)
            }
            Element::Action(text) => same(Element::Action, marked(&text)),
            Element::Dialogue(text) => same(Element::Dialogue, marked(&text)),
            Element::Parenthetical(text) => same(Element::Parenthetical, marked(&text)),
            Element::Transition(text) => same(Element::Transition, marked(&text)),
            Element::Centered(text) => same(Element::Centered, marked(&text)),
            Element::Lyrics(text) => same(Element::Lyrics, marked(&text)),
            Element::Note(inner) => {
                let text = format!("{NOTE_OPEN}{inner}{NOTE_CLOSE}");
                same(Element::Note, marked(&text))
            }
            Element::PageBreak => return (!self.inside[first]).then_some(Element::PageBreak),
            // Not on the page, as in the PDF.
            Element::Section { .. } | Element::Synopsis(_) => return None,
        };

        if shown.is_empty() {
            return None;
        }
        if plain_text(&shown).is_empty() {
            return Some(Element::Note(shown));
        }

        Some(element)
    }

    /// The lines of an element's text with their notes marked. A line that stood in a note
    /// entirely goes; what follows a note's end stays on the line the note began on.
    fn mark_lines(&self, typed: &[usize], text: &str) -> String {
        let mut out: Vec<String> = Vec::new();

        for (&line, part) in typed.iter().zip(text.split('\n')) {
            let mut cursor = self.cursor(line);
            let goes_on = cursor.inside;
            let marked = cursor.mark(part);
            if marked.is_empty() {
                continue;
            }

            match out.last_mut() {
                Some(last) if goes_on => {
                    last.push(' ');
                    last.push_str(&marked);
                }
                _ => out.push(marked),
            }
        }

        out.join("\n")
    }

    /// Marks the notes of the title values, which stand in the typed lines `span`.
    fn mark_title(&self, pairs: &mut [(String, String)], span: Option<(usize, usize)>) {
        let Some((start, end)) = span else {
            return;
        };
        let opens = self.opens.iter().take(end).skip(start);
        let mut cursor = Cursor {
            inside: false,
            opens: opens.flatten().copied().collect(),
        };

        for (_, value) in pairs {
            *value = cursor.mark(value);
        }
    }
}

/// An element of one text, and that text.
fn same(element: fn(String) -> Element, text: String) -> (Element, String) {
    (element(text.clone()), text)
}

/// Where a walk through the lines stands.
struct Cursor {
    inside: bool,
    /// The notes still to open.
    opens: VecDeque<usize>,
}

impl Cursor {
    /// `text` with its part of each note as `[[n]]`: `b]] c [[d` gives `c [[1]]`.
    fn mark(&mut self, text: &str) -> String {
        let mut text = text;
        if self.inside {
            let Some(at) = text.find(NOTE_CLOSE) else {
                return String::new();
            };
            text = text[at + NOTE_CLOSE.len()..].trim_start();
            self.inside = false;
        }

        let mut out = String::new();
        let (mut done, mut from) = (0, 0);
        while let Some(found) = text[from..].find(NOTE_OPEN) {
            let start = from + found;
            from = start + NOTE_OPEN.len();
            if is_escaped(text, start) {
                continue;
            }
            // No note left to open: the brackets are text.
            let Some(id) = self.opens.pop_front() else {
                break;
            };

            out.push_str(&text[done..start]);
            out.push_str(&format!("{NOTE_OPEN}{id}{NOTE_CLOSE}"));
            let Some(close) = text[from..].find(NOTE_CLOSE) else {
                self.inside = true;
                return out;
            };
            from += close + NOTE_CLOSE.len();
            done = from;
        }
        out.push_str(&text[done..]);

        out
    }
}

/// The text with each character of a boneyard blank: its lines stay, and none of it can get
/// into a note.
fn blank_boneyards(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut done = 0;

    for span in boneyard_spans(text) {
        out.push_str(&text[done..span.start]);
        let blank = text[span.clone()]
            .chars()
            .map(|c| if c == '\n' { '\n' } else { ' ' });
        out.extend(blank);
        done = span.end;
    }
    out.push_str(&text[done..]);

    out
}

/// The notes of `text`, brackets included, in order.
fn find_notes(text: &str) -> Vec<Range<usize>> {
    let mut notes = Vec::new();
    let mut from = 0;

    while let Some(found) = text[from..].find(NOTE_OPEN) {
        let start = from + found;
        from = start + NOTE_OPEN.len();
        if is_escaped(text, start) {
            continue;
        }
        let Some(close) = note_close(text, from) else {
            continue;
        };

        from = close + NOTE_CLOSE.len();
        notes.push(start..from);
    }

    notes
}

/// What the note says, each of its lines trimmed.
fn note_text(text: &str, note: &Range<usize>) -> String {
    let inner = &text[note.start + NOTE_OPEN.len()..note.end - NOTE_CLOSE.len()];
    let lines: Vec<&str> = inner.lines().map(str::trim).collect();

    lines.join("\n").trim().to_owned()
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
