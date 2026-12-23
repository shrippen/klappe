//! What the screenplay formats made of XML paragraphs (FDX, Fade In) share: the emphasis of
//! a text run, notes taken out of a line, and the rules for reading a speech block.

use crate::inline::{visible_runs, Marks};
use crate::title::TITLE_KEYS;
use crate::{Bare, Element, Noted};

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
    let bare = Bare::of(text);
    let split = bare
        .text()
        .trim_end()
        .strip_suffix(')')
        .and_then(|head| head.rsplit_once('('))
        .filter(|(name, ext)| !name.trim().is_empty() && !ext.trim().is_empty());

    let (name, extension) = match split {
        Some((head, ext)) => {
            let open = bare.typed_at(head.len());
            let close = bare.typed_at(head.len() + ext.len() + 1);
            let after = text[close + 1..].trim();
            let gap = if after.is_empty() { "" } else { " " };
            let ext = format!("{}{gap}{after}", text[open + 1..close].trim());

            (text[..open].trim(), Some(Noted::from(ext)))
        }
        None => (text, None),
    };

    Element::Character {
        name: name.into(),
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
        let bare = Bare::of(line);
        notes.extend(bare.notes().iter().map(|(_, note)| (*note).to_owned()));
        for (marks, part) in visible_runs(bare.text()) {
            push_piece(&mut pieces, style_of(marks), &part);
        }
    }

    pieces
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
