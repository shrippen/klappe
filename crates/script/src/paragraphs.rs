//! What the screenplay formats made of XML paragraphs (FDX, Fade In) share: the emphasis of
//! a text run, notes taken out of a line, and the rules for reading a speech block.

use crate::inline::{inline_runs, visible_runs, Marks};
use crate::title::TITLE_KEYS;
use crate::Element;

/// The `TITLE_KEYS` spellings the readers and writers place by name.
pub(crate) const TITLE: &str = TITLE_KEYS[0];
pub(crate) const CREDIT: &str = TITLE_KEYS[1];
pub(crate) const AUTHOR: &str = TITLE_KEYS[2];
pub(crate) const SOURCE: &str = TITLE_KEYS[3];
pub(crate) const DRAFT_DATE: &str = TITLE_KEYS[4];
pub(crate) const CONTACT: &str = TITLE_KEYS[5];
/// The keys a sheet centers, in its order.
pub(crate) const CENTERED_KEYS: [&str; 4] = [TITLE, CREDIT, AUTHOR, SOURCE];

/// The emphasis of a text run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

/// A centered paragraph as Fountain says it: `> text <` holds one line, so each line of the
/// paragraph is one element.
pub(crate) fn centered_lines(text: &str) -> impl Iterator<Item = Element> + '_ {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| Element::Centered(line.to_owned()))
}

/// `ELISABETH (V.O.)` is the name and its extension.
pub(crate) fn cue(text: &str, dual: bool) -> Element {
    let split = text
        .strip_suffix(')')
        .and_then(|head| head.rsplit_once('('))
        .map(|(name, ext)| (name.trim(), ext.trim()))
        .filter(|(name, ext)| !name.is_empty() && !ext.is_empty());

    let (name, extension) = match split {
        Some((name, ext)) => (name, Some(ext.to_owned())),
        None => (text, None),
    };

    Element::Character {
        name: name.to_owned(),
        extension,
        dual,
    }
}

/// A blank line ends a dialogue in Fountain, so a dialogue with one would split; the blank
/// lines are dropped.
pub(crate) fn no_blank_lines(text: &str) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();

    lines.join("\n")
}

pub(crate) fn unwrap_parens(text: &str) -> String {
    let inner = text.strip_prefix('(').unwrap_or(text);

    inner.strip_suffix(')').unwrap_or(inner).trim().to_owned()
}

/// The index after the cue at `start` and its parentheticals and dialogue.
pub(crate) fn block_end(elements: &[Element], start: usize) -> usize {
    let lines = elements[start + 1..]
        .iter()
        .take_while(|el| matches!(el, Element::Parenthetical(_) | Element::Dialogue(_)))
        .count();

    start + 1 + lines
}

/// The text as runs of one style each: the marks of Fountain's emphasis become the style,
/// notes inside the text are left out and counted in `notes`.
pub(crate) fn style_runs(text: &str, notes: &mut usize) -> Vec<(Style, String)> {
    let mut texts = Vec::new();
    let pieces = note_runs(text, &mut texts);
    *notes += texts.len();

    pieces
}

/// Like `style_runs`, but the notes inside the text are handed over, without their brackets,
/// in text order.
pub(crate) fn note_runs(text: &str, notes: &mut Vec<String>) -> Vec<(Style, String)> {
    let mut pieces: Vec<(Style, String)> = Vec::new();

    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            push_piece(&mut pieces, Style::default(), "\n");
        }
        for (marks, part) in without_notes(visible_runs(line), notes) {
            push_piece(&mut pieces, style_of(marks), &part);
        }
    }

    pieces
}

/// The parts of a line without its notes, which go to `notes` in text order, without their
/// brackets. A note taken out leaves no double space (`a [[x]] b` gives `a b`) and none at
/// the start or end of the line; notes with only spaces between them count as one.
fn without_notes(parts: Vec<(Marks, String)>, notes: &mut Vec<String>) -> Vec<(Marks, String)> {
    let mut kept = Vec::new();
    for (marks, part) in gapless(parts) {
        if !marks.note {
            kept.push((marks, part));
            continue;
        }

        // Neighbouring notes are one run: `[[a]][[b]]`.
        let inner = part.trim_start_matches("[[").trim_end_matches("]]");
        notes.extend(inner.split("]][[").map(str::to_owned));
    }

    kept
}

/// The parts of a line with its notes still in place (brackets included), each a part of its
/// own, and no gap left where one will be taken out.
pub(crate) fn gapless(parts: Vec<(Marks, String)>) -> Vec<(Marks, String)> {
    let mut joined: Vec<(Marks, String)> = Vec::new();
    for (n, (marks, part)) in parts.iter().enumerate() {
        let between = n > 0
            && !marks.note
            && part.trim().is_empty()
            && parts[n - 1].0.note
            && parts.get(n + 1).is_some_and(|next| next.0.note);
        if between {
            continue;
        }

        match joined.last_mut() {
            Some((last, text)) if last.note && marks.note => text.push_str(part),
            _ => joined.push((*marks, part.clone())),
        }
    }

    for at in 0..joined.len() {
        close_gap(&mut joined, at);
    }

    joined
}

/// The text of a line that is no inline Fountain (heading, name, transition) without its
/// notes, which go to `notes`; its marks of emphasis stay.
pub(crate) fn text_without_notes(text: &str, notes: &mut Vec<String>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let (runs, _) = inline_runs(text, false);
    let parts = runs
        .iter()
        .map(|run| (run.marks, chars[run.start..run.end].iter().collect()))
        .collect();

    without_notes(parts, notes)
        .into_iter()
        .map(|(_, part)| part)
        .collect()
}

/// A note taken out between two spaces, or at the start or end of the line next to one, would
/// leave a double or a stray space: the one after it (or before it, at the end) goes.
fn close_gap(parts: &mut [(Marks, String)], at: usize) {
    if !parts[at].0.note {
        return;
    }

    let spaced = at == 0 || parts[at - 1].1.ends_with(' ');
    if !spaced {
        return;
    }

    match parts.get_mut(at + 1) {
        Some((_, next)) => {
            if next.starts_with(' ') {
                next.remove(0);
            }
        }
        None if at > 0 => {
            parts[at - 1].1.pop();
        }
        None => {}
    }
}

/// Neighbours of one style join into one run.
fn push_piece(pieces: &mut Vec<(Style, String)>, style: Style, text: &str) {
    if text.is_empty() {
        return;
    }

    match pieces.last_mut() {
        Some((last, joined)) if *last == style => joined.push_str(text),
        _ => pieces.push((style, text.to_owned())),
    }
}

fn style_of(marks: Marks) -> Style {
    Style {
        bold: marks.bold,
        italic: marks.italic,
        underline: marks.underline,
    }
}
