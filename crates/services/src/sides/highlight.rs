//! Who speaks which element, for the figures a print highlights (K-15). A figure is found as
//! for its sides: by name or alias, else by a cue of the book.

use std::collections::HashMap;

use klappe_model::Project;
use klappe_script::{parse_located, unify_newlines, Element, Located};

use super::figure_cues;
use crate::error::ServiceError;
use crate::script_refs::names;

/// Per element of a layout: the place of the speaking figure in the list of highlighted ones.
pub(crate) type Speech = HashMap<usize, usize>;

/// The speeches of `figures` in `located`, the elements of the pages to print (the book, or
/// sides). A name that speaks nowhere in `book` is refused.
pub(crate) fn speech(
    located: &[Located],
    book: &str,
    project: &Project,
    figures: &[String],
) -> Result<Speech, ServiceError> {
    if figures.is_empty() {
        return Ok(Speech::new());
    }

    let book = parse_located(&unify_newlines(book));
    // One entry per figure, so a name given twice (or with its alias) takes one colour.
    let mut chosen: Vec<(String, Vec<String>)> = Vec::new();
    for figure in figures {
        let (name, cues) = figure_cues(&book, project, figure)
            .ok_or_else(|| ServiceError::NoCharacter(figure.clone()))?;
        if !has_words(&book, &name, &cues) {
            return Err(ServiceError::NoDialogue(name));
        }
        if chosen.iter().all(|(taken, _)| *taken != name) {
            chosen.push((name, cues));
        }
    }

    Ok(speeches(located, &chosen))
}

fn speaks(element: &Element, cues: &[String]) -> bool {
    cues.iter().any(|cue| names(element, cue))
}

/// Whether dialogue follows a cue of the figure: `DORA` with `(nickt)` alone says nothing.
fn has_words(book: &[Located], name: &str, cues: &[String]) -> bool {
    let figure = [(name.to_owned(), cues.to_vec())];

    speeches(book, &figure)
        .keys()
        .any(|&i| matches!(book[i].element, Element::Dialogue(_)))
}

/// A cue and the parentheticals and dialogue right after it belong to the figure it names.
fn speeches(located: &[Located], chosen: &[(String, Vec<String>)]) -> Speech {
    let mut out = Speech::new();
    let mut speaker = None;

    for (i, one) in located.iter().enumerate() {
        match &one.element {
            Element::Character { .. } => {
                speaker = chosen
                    .iter()
                    .position(|(_, cues)| speaks(&one.element, cues));
            }
            Element::Parenthetical(_) | Element::Dialogue(_) => {}
            _ => speaker = None,
        }
        if let Some(figure) = speaker {
            out.insert(i, figure);
        }
    }

    out
}
