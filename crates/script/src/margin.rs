//! The notes of an element and where each one stands in it (K-17), for a print that shows
//! them in its margin. What a note is, the editor says (`inline.rs`): closed on its line.

use crate::inline::{all_chars, inline_notes, Seen};
use crate::{strip_notes, Element};

/// A note of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementNote {
    /// The byte of the element's text whose printed line it stands by; `None` when nothing of
    /// the element is printed there: it goes to the next printed line.
    pub at: Option<usize>,
    pub text: String,
}

/// The notes of `element` in text order; empty ones are none.
pub fn element_notes(element: &Element) -> Vec<ElementNote> {
    match element {
        Element::Note(text) => noted(None, vec![text.clone()]),
        Element::Action(text)
        | Element::Dialogue(text)
        | Element::Lyrics(text)
        | Element::Transition(text)
        | Element::Centered(text)
        | Element::SceneHeading { text, .. } => in_text(text),
        // A name is one printed line.
        Element::Character {
            name, extension, ..
        } => {
            let cue = format!("{name} {}", extension.as_deref().unwrap_or_default());

            noted(Some(0), notes_of(&cue))
        }
        Element::Parenthetical(text) => {
            let printed = !strip_notes(text).is_empty();

            noted(printed.then_some(0), notes_of(text))
        }
        // Not printed themselves.
        Element::Section { text, .. } | Element::Synopsis(text) => noted(None, notes_of(text)),
        Element::PageBreak => Vec::new(),
    }
}

fn noted(at: Option<usize>, texts: Vec<String>) -> Vec<ElementNote> {
    texts
        .into_iter()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .map(|text| ElementNote { at, text })
        .collect()
}

fn notes_of(text: &str) -> Vec<String> {
    text.split('\n').flat_map(inline_notes).collect()
}

/// The notes of a text of several lines. Each stands by the printed character before it on
/// its line, else by the first after it; a line of notes only hands them to the next line.
fn in_text(text: &str) -> Vec<ElementNote> {
    let mut out = Vec::new();
    let mut waiting = Vec::new();
    let mut start = 0;

    for line in text.split('\n') {
        let chars = all_chars(line);
        let first = chars.iter().find(|c| is_printed(c)).map(|c| start + c.at);
        if let Some(first) = first {
            out.extend(noted(Some(first), std::mem::take(&mut waiting)));
        }

        let mut before = first;
        let mut raw = String::new();
        for c in &chars {
            if c.marks.note {
                raw.push(c.ch);
                continue;
            }
            match before {
                Some(at) => out.extend(noted(Some(at), inline_notes(&raw))),
                None => waiting.extend(inline_notes(&raw)),
            }
            raw.clear();
            if is_printed(c) {
                before = Some(start + c.at);
            }
        }
        match before {
            Some(at) => out.extend(noted(Some(at), inline_notes(&raw))),
            None => waiting.extend(inline_notes(&raw)),
        }
        start += line.len() + 1;
    }
    out.extend(noted(None, waiting));

    out
}

fn is_printed(c: &Seen) -> bool {
    !c.marks.note && !c.is_mark && !c.ch.is_whitespace()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str) -> Vec<(Option<usize>, String)> {
        element_notes(&Element::Action(text.into()))
            .into_iter()
            .map(|n| (n.at, n.text))
            .collect()
    }

    fn one(at: usize, text: &str) -> (Option<usize>, String) {
        (Some(at), text.into())
    }

    #[test]
    fn a_note_stands_by_the_text_before_it_else_after_it() {
        assert_eq!(found("ab [[x]] cd"), [one(1, "x")]);
        assert_eq!(found("[[x]] cd"), [one(6, "x")]);
        assert_eq!(found("ab\n[[x]][[y]]\ncd"), [one(14, "x"), one(14, "y")]);
        assert_eq!(found("ab\n[[x]]"), [(None, "x".into())]);
        assert_eq!(found(r"\[\[x]] [[ ]]"), []);
    }
}
