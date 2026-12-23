//! The notes and synopses report (K-80): every `[[note]]` and every `= synopsis` of the book
//! with its scene and page, a list to work through. The title page and boneyards are not in
//! the book, so they have no row.
//!
//! ```text
//! INT. SAAL – TAG #1#      ─┐
//! = Anna kommt an.          ├─ rows of scene 1
//! Sie sieht [[Licht?]] auf.─┘
//! # Akt 2
//! = Zeit vergeht.           ── no scene, the page of the next one
//! ```

use std::collections::HashMap;

use klappe_export::ReportTable;
use klappe_script::{inline_notes, parse_located, plain_text, scene_spans, Element, Located};

use super::Session;
use crate::scene_number::{printed_numbers, Printed};
use crate::script_pages::ScriptPages;
use crate::Language;

/// What a row of the report is.
#[derive(Clone, Copy)]
enum Found {
    Note,
    Synopsis,
}

/// The scene a stretch of the book belongs to.
struct Where {
    id: String,
    number: String,
    heading: String,
    page: String,
}

impl Session {
    /// Scene, heading, page, kind and text of every note and synopsis, in book order. A
    /// synopsis (or note) after a section stands between scenes: no scene, the next one's page.
    /// The ids are the scene of each row (found by the line of its heading), empty between scenes.
    pub(super) fn note_table(&self, language: Language) -> (ReportTable, Vec<String>) {
        let ids = self.scene_ids_by_line();
        let located = parse_located(self.script_text());
        let spans = scene_spans(&located);
        let printed = printed_numbers(&located);
        let scenes: Vec<Option<Where>> = spans
            .iter()
            .map(|span| self.where_is(&located, span.head?, &printed, &ids))
            .collect();

        let mut rows = Vec::new();
        let mut row_scenes: Vec<String> = Vec::new();
        for (n, span) in spans.iter().enumerate() {
            let own = scenes[n].as_ref();
            // After the last scene, the last page there is.
            let next_page = scenes[n + 1..]
                .iter()
                .flatten()
                .map(|w| w.page.clone())
                .next()
                .or_else(|| own.map(|w| w.page.clone()))
                .or_else(|| scenes.iter().flatten().last().map(|w| w.page.clone()))
                .unwrap_or_default();
            let mut between = own.is_none();

            // `scene_spans` keeps the heading out of the body: its notes come first.
            let head = span.head.map(|h| &located[h]);
            for element in head.into_iter().chain(&located[span.body.clone()]) {
                if matches!(element.element, Element::Section { .. }) {
                    between = true;
                }

                for (kind, text) in found_in(&element.element) {
                    let kind = match kind {
                        Found::Note => language.text("report.note"),
                        Found::Synopsis => language.text("report.synopsis"),
                    };
                    let (mut row, id) = match (own, between) {
                        (Some(w), false) => (
                            vec![w.number.clone(), w.heading.clone(), w.page.clone()],
                            w.id.clone(),
                        ),
                        _ => (
                            vec![String::new(), String::new(), next_page.clone()],
                            String::new(),
                        ),
                    };

                    row.extend([kind, text]);
                    rows.push(row);
                    row_scenes.push(id);
                }
            }
        }

        let table = ReportTable {
            title: language.text("report.notizen"),
            head: vec![
                language.text("report.scene"),
                language.text("report.heading"),
                language.text("report.page"),
                language.text("report.kind"),
                language.text("report.text"),
            ],
            rows,
        };

        (table, row_scenes)
    }

    /// The scene whose heading is the element `at`: its id (by the heading's line), number,
    /// heading and page; none for an element that is no heading.
    fn where_is(
        &self,
        located: &[Located],
        at: usize,
        printed: &[Printed],
        ids: &HashMap<usize, String>,
    ) -> Option<Where> {
        let head = &located[at];
        let Element::SceneHeading { text, .. } = &head.element else {
            return None;
        };
        let number = printed.iter().find(|p| p.element == at)?;
        let id = head.lines.first().and_then(|l| ids.get(l));

        Some(Where {
            id: id.cloned().unwrap_or_default(),
            number: number.number.clone(),
            heading: plain_text(text),
            page: self
                .script_pages()
                .map(|p| page_of(p, head))
                .unwrap_or_default(),
        })
    }
}

/// The page the scene with `head` begins on in the last layout, as it is called on paper
/// (`3`, or `3A` once the pages are locked); empty if the layout has not the scene.
fn page_of(pages: &ScriptPages, head: &Located) -> String {
    let span = head
        .lines
        .first()
        .and_then(|line| pages.scenes.iter().find(|s| s.line == *line));
    let Some(span) = span else {
        return String::new();
    };

    pages.label_of(span.page)
}

/// The notes and the synopsis `element` is or holds: a note on a line of its own, a synopsis,
/// the `[[notes]]` inside the text of a line.
fn found_in(element: &Element) -> Vec<(Found, String)> {
    let text = match element {
        Element::Note(text) => return vec![(Found::Note, text.clone())],
        Element::Synopsis(text) => {
            // A synopsis that is only a note is that note, without an empty synopsis row.
            let plain = plain_text(text);
            let mut found: Vec<_> = (!plain.trim().is_empty())
                .then_some((Found::Synopsis, plain))
                .into_iter()
                .collect();
            found.extend(notes_of(text));

            return found;
        }
        Element::SceneHeading { text, .. } => text.typed(),
        Element::Character {
            name, extension, ..
        } => {
            let mut found = notes_of(name.typed());
            found.extend(extension.iter().flat_map(|e| notes_of(e.typed())));

            return found;
        }
        Element::Action(text)
        | Element::Parenthetical(text)
        | Element::Dialogue(text)
        | Element::Transition(text)
        | Element::Centered(text)
        | Element::Section { text, .. }
        | Element::Lyrics(text) => text,
        Element::PageBreak => return Vec::new(),
    };

    notes_of(text)
}

/// The `[[notes]]` in the lines of `text`, as rows.
fn notes_of(text: &str) -> Vec<(Found, String)> {
    text.lines()
        .flat_map(inline_notes)
        .map(|note| (Found::Note, note))
        .collect()
}
