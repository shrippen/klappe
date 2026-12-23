//! Which scene of the book a register entry is. The number is not enough: a book that was
//! never numbered gives every entry the number `""`, and two scenes may carry the same one.

use std::collections::HashMap;

use klappe_model::{Kind, Project, Scene};
use klappe_script::{same_number, Element};

use super::Session;
use crate::book::{self, Plan};
use crate::scene_number::{printed_numbers, Printed};

impl Session {
    /// Works out which scene of the book each entry of the register is, where its heading stands
    /// and the number it prints with, and keeps all three (`book_scene`, `heading_line`,
    /// `heading_number`). Run where the book or the register
    /// moves (with the open questions, `refresh_pending`), never on a refresh of the window.
    /// `plan` is the alignment of the current state if the caller has it; without one it is run
    /// only when an entry cannot be told by its number.
    pub(super) fn refresh_scene_map(&mut self, plan: Option<&Plan>) {
        (self.book_scene, self.heading_line) = self.scene_map(&self.project, plan);

        let printed = printed_numbers(&klappe_script::parse_located(self.script_text()));
        let number = |line: &Option<usize>| {
            let place = printed.iter().find(|p| Some(p.line) == *line)?;

            Some(place.number.clone())
        };
        self.heading_number = self.heading_line.iter().map(number).collect();
    }

    /// `book_scene` and `heading_line` of the entries of `project`, which may be a state that
    /// is not committed yet.
    pub(super) fn scene_map(&self, project: &Project, plan: Option<&Plan>) -> SceneMap {
        let scenes = self.script.scenes();
        let entries = &project.scenes;
        let alone = |number: &str| {
            let mine = entries
                .iter()
                .filter(|e| same_number(&e.number, number))
                .count();
            let found: Vec<usize> = (0..scenes.len())
                .filter(|&n| scenes[n].number.is_some_and(|m| same_number(m, number)))
                .collect();

            (mine == 1 && found.len() == 1).then(|| found[0])
        };
        let by_number: Vec<Option<usize>> = entries
            .iter()
            .map(|e| match e.kind {
                Kind::Scene if !e.number.is_empty() => alone(&e.number),
                _ => None,
            })
            .collect();
        let needs_plan = !scenes.is_empty()
            && entries
                .iter()
                .zip(&by_number)
                .any(|(e, n)| e.kind == Kind::Scene && n.is_none());

        let owned;
        let plan = match plan {
            Some(plan) => Some(plan),
            None if needs_plan => {
                owned = book::plan(project, &self.script);
                Some(&owned)
            }
            None => None,
        };
        let at: Vec<Option<usize>> = by_number
            .into_iter()
            .enumerate()
            .map(|(i, n)| n.or_else(|| plan.and_then(|p| p.scene_of(i))))
            .collect();

        // The k-th heading of the text is the k-th scene that has one; text before the first
        // heading is a scene without a heading and counts no line.
        let headings: Vec<usize> = headings_of(self.script_text())
            .iter()
            .map(|h| h.line)
            .collect();
        let line = at.iter().map(|scene| {
            let n = (*scene)?;
            scenes[n].heading?;
            let before = scenes[..n].iter().filter(|s| s.heading.is_some()).count();

            headings.get(before).copied()
        });

        let line = line.collect();

        (at, line)
    }

    /// The text line of the heading of the scene `id`, as last worked out; `None` when the
    /// book has none or it cannot be told which.
    pub(super) fn heading_line_of(&self, id: &str) -> Option<usize> {
        let entry = self.project.scenes.iter().position(|s| s.id == id)?;

        self.heading_line.get(entry).copied().flatten()
    }

    /// The scene of the book (position among `Script::scenes`) that the entry at `entry` in
    /// `Project::scenes` is, as last worked out.
    pub(super) fn book_scene_of(&self, entry: usize) -> Option<usize> {
        self.book_scene.get(entry).copied().flatten()
    }

    /// The numbers the entries are shown and printed with: the entry's own, else the place of
    /// its heading in the book, as the PDF prints it.
    pub(super) fn printed_numbers(&self) -> PrintedNumbers {
        let numbers = self.project.scenes.iter().enumerate().map(|(i, scene)| {
            let place = self.heading_number.get(i).cloned().flatten();
            let number = match scene.number.is_empty() {
                true => place.unwrap_or_default(),
                false => scene.number.clone(),
            };

            (scene.id.clone(), number)
        });

        PrintedNumbers(numbers.collect())
    }

    /// The heading an edit of the scene `id` goes to: `heading_line_of`, and for an open
    /// question among word-identical scenes with the entry's own number and heading the first
    /// of them, as nothing tells them apart.
    pub(super) fn edit_line_of(&self, id: &str) -> Option<usize> {
        self.heading_line_of(id).or_else(|| self.twin_line_of(id))
    }

    fn twin_line_of(&self, id: &str) -> Option<usize> {
        let pending = self.pending.iter().find(|p| p.id == id)?;
        let first = pending.candidates.iter().min_by_key(|c| c.index)?;
        let entry = self.project.scenes.iter().find(|s| s.id == id)?;
        // Another number or heading may be another scene: that is for the user to answer.
        let same = !entry.number.is_empty()
            && same_number(&first.number, &entry.number)
            && first.heading.trim() == entry.heading.trim();
        if !same || pending.candidates.iter().any(|c| c.key != first.key) {
            return None;
        }

        headings_of(self.script_text())
            .get(self.headings_before(first.index))
            .map(|h| h.line)
    }

    /// How many headings stand before scene `n` of the book: its place among them.
    pub(super) fn headings_before(&self, n: usize) -> usize {
        let before = self.script.scenes().into_iter().take(n);

        before.filter(|s| s.heading.is_some()).count()
    }

    /// The number `scene` is shown with in every view; empty when the book has no heading
    /// for it and it has none of its own. Edits and file names take `Scene::number`.
    pub fn shown_number(&self, scene: &Scene) -> String {
        self.printed_numbers().of(scene)
    }

    /// Every scene heading of the book in order, with the number it is shown with; `written`
    /// when the text or the entry holds it.
    pub(super) fn heading_numbers(&self) -> Vec<Printed> {
        let lines = self.heading_lines();
        let mut printed = printed_numbers(&klappe_script::parse_located(self.script_text()));

        for heading in printed.iter_mut().filter(|h| !h.written) {
            let entry = lines.iter().position(|line| *line == Some(heading.line));
            let own = entry.and_then(|i| self.project.scenes.get(i));
            if let Some(own) = own.filter(|s| !s.number.is_empty()) {
                heading.number = own.number.clone();
                heading.written = true;
            }
        }

        printed
    }

    /// The heading line of each entry, in the order of `Project::scenes`; short or empty
    /// when the entries have not been mapped yet.
    pub(super) fn heading_lines(&self) -> Vec<Option<usize>> {
        let mut lines = self.heading_line.clone();
        lines.resize(self.project.scenes.len(), None);

        lines
    }
}

/// For each entry of the register, its scene of the book and the line of its heading.
type SceneMap = (Vec<Option<usize>>, Vec<Option<usize>>);

/// The number each register entry is printed with (`Session::printed_numbers`).
pub(super) struct PrintedNumbers(HashMap<String, String>);

impl PrintedNumbers {
    /// The number of `scene`; empty when it has no heading in the book.
    pub(super) fn of(&self, scene: &Scene) -> String {
        self.0.get(&scene.id).cloned().unwrap_or_default()
    }
}

/// A scene heading of the book: where it stands and what it says.
pub(super) struct BookHeading {
    pub line: usize,
    pub text: String,
    pub number: Option<String>,
}

/// Every scene heading of the book, in order.
pub(super) fn headings_of(text: &str) -> Vec<BookHeading> {
    let located = klappe_script::parse_located(text);

    klappe_script::scene_spans(&located)
        .iter()
        .filter_map(|span| {
            let head = &located[span.head?];
            let Element::SceneHeading { text, number } = &head.element else {
                return None;
            };

            Some(BookHeading {
                line: *head.lines.first()?,
                text: text.to_string(),
                number: number.clone(),
            })
        })
        .collect()
}
