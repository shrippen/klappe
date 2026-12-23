//! The treatment (K-18): the synopses of the scenes as running text, under the headings of the
//! book's sections. `export/` sets the pages.
//!
//! ```text
//! # Akt        ─► heading
//! INT. SAAL    ─► (no head)
//! = Sie kommt. ─► paragraph          a scene without a synopsis is left out and reported
//! ```

use std::collections::HashMap;
use std::path::Path;

use klappe_export::{treatment_pdf, Paper, Treatment, TreatmentPart};
use klappe_model::{BookState, ScriptPaper};
use klappe_script::{is_omitted, plain_text, title_fields, Element, Noted, SceneView, TITLE_KEYS};

use super::export::write_file;
use super::Session;
use crate::catalog::Language;
use crate::error::ServiceError;

/// Between the synopses of one scene in a paragraph.
const SYNOPSIS_SEPARATOR: &str = " ";
/// Where `TITLE_KEYS` has the title and the author.
const TITLE_RANK: usize = 0;
const AUTHOR_RANK: usize = 2;

/// The synopses of a scene's own text (up to its first section), without notes and
/// emphasis marks; those that say nothing are left out.
pub(super) fn synopses_of(scene: &SceneView) -> Vec<String> {
    scene
        .elements
        .iter()
        .take_while(|e| !matches!(e, Element::Section { .. }))
        .filter_map(|e| match e {
            Element::Synopsis(text) => Some(plain_text(text).trim().to_owned()),
            _ => None,
        })
        .filter(|text| !text.is_empty())
        .collect()
}

impl Session {
    /// Writes the treatment as PDF on `paper`: title and author of the title page, the sections
    /// as headings and each scene's synopses as a paragraph. Answers the numbers of the book's
    /// scenes that have no synopsis and so are left out. The project's paper stays as it is.
    pub fn export_treatment_pdf(
        &self,
        path: &Path,
        paper: ScriptPaper,
    ) -> Result<Vec<String>, ServiceError> {
        // The text, not the register: a book not yet saved has scenes too.
        let headed = |s: &SceneView| s.heading.is_some_and(|h| !is_omitted(h));
        if !self.script.scenes().iter().any(headed) {
            return Err(ServiceError::NoBookScenes);
        }

        let (parts, missing) = self.treatment_parts();
        let title_page = title_fields(self.script_text());
        let field = |rank: usize| {
            title_page
                .get(rank)
                .map(|(_, v)| Noted::from(v.as_str()).to_string())
        };
        debug_assert_eq!(TITLE_KEYS.len(), title_page.len());
        let treatment = Treatment {
            title: field(TITLE_RANK)
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| self.project.title.clone()),
            author: field(AUTHOR_RANK).unwrap_or_default(),
            parts,
        };
        let paper = match paper {
            ScriptPaper::A4 => Paper::A4,
            ScriptPaper::Letter => Paper::Letter,
        };

        write_file(&self.dir, path, treatment_pdf(&treatment, paper)?)?;

        Ok(missing)
    }

    /// The parts of the treatment in the order of the book, and the numbers of the scenes
    /// without a synopsis.
    fn treatment_parts(&self) -> (Vec<TreatmentPart>, Vec<String>) {
        let states = self.states_by_book_scene();
        let numbers = self.heading_numbers();
        let mut parts = Vec::new();
        let mut missing = Vec::new();
        // The place among the headings, the struck ones counted.
        let mut place = 0;

        for (n, scene) in self.script.scenes().iter().enumerate() {
            let struck = states.get(&n) == Some(&BookState::NotInBook);
            // A struck scene is left out, but the sections after it stay.
            let left_out = struck || scene.heading.is_some_and(is_omitted);
            let number = scene.heading.and_then(|_| numbers.get(place));
            place += usize::from(scene.heading.is_some());
            let synopses = match left_out {
                true => Vec::new(),
                false => synopses_of(scene),
            };
            if !synopses.is_empty() {
                parts.push(TreatmentPart::Paragraph(synopses.join(SYNOPSIS_SEPARATOR)));
            } else if scene.heading.is_some() && !left_out {
                missing.push(number.map(|h| h.number.clone()).unwrap_or_default());
            }

            // A section ends the scene's own text; what follows is the section's.
            let rest = scene
                .elements
                .iter()
                .skip_while(|e| !matches!(e, Element::Section { .. }));
            for element in rest {
                match element {
                    Element::Section { depth, text } => parts.push(TreatmentPart::Heading {
                        depth: *depth,
                        text: plain_text(text).trim().to_owned(),
                    }),
                    Element::Synopsis(text) => {
                        let text = plain_text(text).trim().to_owned();
                        if !text.is_empty() {
                            parts.push(TreatmentPart::Paragraph(text));
                        }
                    }
                    _ => {}
                }
            }
        }

        (parts, missing)
    }

    /// The book state of each register entry, by the scene of the book it is.
    fn states_by_book_scene(&self) -> HashMap<usize, BookState> {
        self.project
            .scenes
            .iter()
            .enumerate()
            .filter_map(|(i, s)| Some((self.book_scene_of(i)?, s.state)))
            .collect()
    }
}

/// What the status line adds after "Treatment gespeichert": how many scenes were left out for
/// want of a synopsis, and their numbers; empty when none was.
pub fn treatment_missing_text(language: Language, missing: &[String]) -> String {
    let key = match missing.len() {
        0 => return String::new(),
        1 => "script.treatmentMissing.one",
        _ => "script.treatmentMissing.many",
    };

    language
        .text(key)
        .replace("{count}", &missing.len().to_string())
        .replace("{numbers}", &missing.join(", "))
}
