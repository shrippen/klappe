//! Which printed row each note of the screenplay stands by (K-17).

use std::collections::HashMap;

use klappe_export::ScriptNote;
use klappe_script::element_notes;

use super::Layout;
use crate::catalog::Language;
use crate::scene_number::{printed_numbers, Printed};

/// A printed row that is text of the book, and where it is from.
struct Spot {
    /// The place of its page among the pages.
    place: usize,
    row: usize,
    element: usize,
    offset: usize,
}

/// The notes of `layout` by the place of their page, each page's by row. `words` says where a
/// note is from, in the print's language.
pub(super) fn margin_notes(layout: &Layout, words: Language) -> HashMap<usize, Vec<ScriptNote>> {
    let spots: Vec<Spot> = spots(layout);
    let numbers = printed_numbers(&layout.located);
    let mut out: HashMap<usize, Vec<ScriptNote>> = HashMap::new();

    for (element, one) in layout.located.iter().enumerate() {
        for note in element_notes(&one.element) {
            let Some(spot) = anchor(&spots, element, note.at) else {
                continue;
            };
            let page = &layout.pagination.pages[spot.place].label;

            out.entry(spot.place).or_default().push(ScriptNote {
                row: spot.row,
                text: note.text,
                from: from(words, page, &numbers, spot.element),
            });
        }
    }
    // Two voices side by side are two elements after each other, their rows are not.
    out.values_mut()
        .for_each(|notes| notes.sort_by_key(|n| n.row));

    out
}

/// A repeated name, (MORE) and the sheet of struck pages are not the book's.
fn spots(layout: &Layout) -> Vec<Spot> {
    let pages = layout.pagination.pages.iter().enumerate();

    pages
        .flat_map(|(place, page)| {
            page.lines.iter().filter(|l| !l.added).map(move |l| Spot {
                place,
                row: l.row,
                element: l.element,
                offset: l.offset,
            })
        })
        .collect()
}

/// The row of `element` that holds the byte `at`; where the element prints nothing there, the
/// next printed row, at the end of the book the last.
fn anchor(spots: &[Spot], element: usize, at: Option<usize>) -> Option<&Spot> {
    let own = || spots.iter().filter(|s| s.element == element);
    let held = at.and_then(|at| own().rfind(|s| s.offset <= at).or_else(|| own().next()));

    held.or_else(|| {
        spots
            .iter()
            .filter(|s| s.element > element)
            .min_by_key(|s| s.element)
    })
    .or_else(|| spots.last())
}

/// `Seite 3, Szene 12`; before the first scene the page alone.
fn from(words: Language, page: &str, numbers: &[Printed], element: usize) -> String {
    let scene = numbers.iter().rev().find(|n| n.element <= element);
    let key = match scene {
        Some(_) => "script.notesFrom",
        None => "script.notesFromPage",
    };

    words
        .text(key)
        .replace("{page}", page)
        .replace("{scene}", scene.map_or("", |s| s.number.as_str()))
}
