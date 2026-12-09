//! The revisions report (K-53): the cover sheet of the new pages. A row per scene that changed
//! since the last locked version, with the pages that carry its revision marks in the
//! screenplay PDF.
//!
//! ```text
//! last version ─┐
//!               ├─ compare ─► scenes new, changed, moved, struck ─┐
//! book now ─────┘                                                 ├─► row: scene, heading,
//! layout now ──► rows with a mark (as the PDF prints them) ───────┘   change, pages, colour
//! ```

use std::collections::{BTreeMap, HashSet};

use klappe_export::ReportTable;
use klappe_model::{RevisionColor, Version};
use klappe_script::{
    is_omitted, parse_located, plain_text, Edit, SceneDiff, ScenePlace, SceneStatus,
};

use super::{Draft, Revision, Session};
use crate::scene_number::printed_numbers;
use crate::script_pages::MarkedRow;
use crate::versions::{color_text, scene_heading_text, scene_status_text};
use crate::{Language, ServiceError};

/// The shortest run of pages that is written as a range (`3–5`); shorter ones as a list.
const RANGE_FROM: usize = 3;
const RANGE_DASH: &str = "–";

impl Session {
    /// Scene, heading, change, pages and colour of every scene that differs from the last
    /// locked version, in book order. A struck scene has the page it stood on in that version.
    ///
    /// The ids go with the rows: the scene of each row that is in the book now, empty for a
    /// removed one.
    pub(super) fn revision_table(
        &self,
        language: Language,
    ) -> Result<(ReportTable, Vec<String>), ServiceError> {
        // Without a locked version `revision` refuses (`NoVersions`).
        let comparison = self.revision()?;

        // The marks the PDF prints: the rows of the layout the revision marks.
        let revision = Revision {
            marked: comparison
                .marked_lines()
                .into_iter()
                .collect::<HashSet<_>>(),
            mark: self.revision_color().unwrap_or(RevisionColor::White).mark(),
            header: String::new(),
            old_pages: Vec::new(),
            changed: Vec::new(),
        };
        let printed = self
            .layout
            .as_ref()
            .map(|layout| layout.marked_rows(&revision))
            .unwrap_or_default();
        let color = self
            .revision_color()
            .map(|c| color_text(language, c))
            .unwrap_or_default();

        let last = self.versions.last().ok_or(ServiceError::NoVersions)?;
        let old = self.draft_text(&Draft::Version(last.id.clone()))?;
        let numbers = self.diff_numbers(&comparison.scenes, &old);
        let ids = self.scene_ids_by_line();
        let (rows, scenes): (Vec<_>, Vec<_>) = comparison
            .scenes
            .iter()
            .zip(numbers)
            .filter(|(s, _)| s.status != SceneStatus::Same || s.place == ScenePlace::Moved)
            .map(|(scene, (number, line))| {
                let pages = match scene.status {
                    SceneStatus::Removed => old_page(scene, self.versions.last()),
                    _ => pages_text(&marked_pages(scene, &printed)),
                };

                let id = match scene.status {
                    SceneStatus::Removed => String::new(),
                    _ => line.and_then(|l| ids.get(&l)).cloned().unwrap_or_default(),
                };
                let row = vec![
                    number,
                    scene_heading_text(
                        language,
                        scene.heading.as_deref().map(plain_text).as_deref(),
                    ),
                    scene_status_text(language, scene),
                    pages,
                    color.clone(),
                ];

                (row, id)
            })
            .unzip();

        let table = ReportTable {
            title: language.text("report.revisionen"),
            head: vec![
                language.text("report.scene"),
                language.text("report.heading"),
                language.text("report.change"),
                language.text("report.pages"),
                language.text("field.color"),
            ],
            rows,
        };

        Ok((table, scenes))
    }

    /// The printed number of each scene of the comparison. The scenes still in the book come
    /// in book order, so they are the headings of the text now, but for the struck headings
    /// that only mark a removed scene. A removed scene has its old number, else the place of
    /// its heading in the old text (`old`): the last one that does not start after the scene's
    /// first line, which is a line of the old text.
    /// With each the text line of its heading now, for a scene that is in the book.
    fn diff_numbers(&self, scenes: &[SceneDiff], old: &str) -> Vec<(String, Option<usize>)> {
        let printed = printed_numbers(&parse_located(self.script_text()));
        let before = printed_numbers(&parse_located(old));
        let mut headings = printed.iter();

        scenes
            .iter()
            .map(|scene| {
                let own = scene.number.clone().unwrap_or_default();
                if scene.heading.is_none() {
                    return (own, None);
                }
                if scene.status == SceneStatus::Removed {
                    let first = scene.lines.first().map(|l| l.line);
                    let place = first.and_then(|f| before.iter().rev().find(|p| p.line <= f));

                    let number = match place.filter(|_| own.is_empty()) {
                        Some(place) => place.number.clone(),
                        None => own,
                    };

                    return (number, None);
                }

                let struck = scene.heading.as_deref().is_some_and(is_omitted);
                let mut at = headings.by_ref().skip_while(|p| p.struck && !struck);

                match at.next() {
                    Some(p) => (p.number.clone(), Some(p.line)),
                    None => (own, None),
                }
            })
            .collect()
    }
}

/// The pages with a mark on a line the scene added, by their place: place -> label.
fn marked_pages(scene: &SceneDiff, printed: &[MarkedRow]) -> BTreeMap<usize, String> {
    let added: HashSet<usize> = scene
        .lines
        .iter()
        .filter(|l| l.change == Edit::Added)
        .map(|l| l.line)
        .collect();

    printed
        .iter()
        .filter(|row| added.contains(&row.line))
        .map(|row| (row.place, row.label.clone()))
        .collect()
}

/// The page of `last` the struck scene began on; empty if the version kept no pages.
fn old_page(scene: &SceneDiff, last: Option<&Version>) -> String {
    let first = scene.lines.iter().map(|l| l.line).min();
    let (Some(first), Some(last)) = (first, last) else {
        return String::new();
    };

    last.pages
        .iter()
        .rev()
        .find(|p| p.line <= first)
        .map(|p| p.label.clone())
        .unwrap_or_default()
}

/// `3`, `3, 4`, `3–5`: pages next to each other from three on as a range.
fn pages_text(pages: &BTreeMap<usize, String>) -> String {
    let mut runs: Vec<Vec<&str>> = Vec::new();
    let mut before = None;

    for (place, label) in pages {
        match (before, runs.last_mut()) {
            (Some(b), Some(run)) if *place == b + 1 => run.push(label),
            _ => runs.push(vec![label]),
        }
        before = Some(*place);
    }

    let parts: Vec<String> = runs
        .iter()
        .map(|run| match (run.first(), run.last()) {
            (Some(a), Some(z)) if run.len() >= RANGE_FROM => format!("{a}{RANGE_DASH}{z}"),
            _ => run.join(", "),
        })
        .collect();

    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_listed_or_ranged() {
        let pages = |places: &[(usize, &str)]| {
            places
                .iter()
                .map(|(p, l)| (*p, (*l).to_owned()))
                .collect::<BTreeMap<_, _>>()
        };

        assert_eq!(pages_text(&pages(&[])), "");
        assert_eq!(pages_text(&pages(&[(2, "3")])), "3");
        assert_eq!(pages_text(&pages(&[(2, "3"), (3, "4")])), "3, 4");
        assert_eq!(pages_text(&pages(&[(2, "3"), (3, "3A"), (4, "4")])), "3–4");
        assert_eq!(
            pages_text(&pages(&[(2, "3"), (4, "5"), (5, "6"), (6, "7")])),
            "3, 5–7"
        );
    }
}
