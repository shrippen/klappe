//! What the project links to each scene of the book: counts of its first plan and the chips
//! of its elements, keyed by the scene's place among the headings of the book (the n-th
//! heading), which survives lines typed above it. Each scene also keeps the heading it was
//! read from, so a surface can tell when the text moved under it.

use std::collections::HashMap;

use super::scene_book::headings_of;
use super::Session;
use crate::views::{BookLinks, SceneLinks};

impl Session {
    /// The links of every scene of the book that the register holds, for the terminal after
    /// it handed over its text. Selects each entry in turn, which resets its plan to the
    /// first, the playhead to 0, the selected shot, the camera look-through and the edits
    /// token, and selects the entry from before again, so a window that shows a scene must
    /// not call it. The book and the register stay as they are.
    pub fn book_links(&mut self) -> BookLinks {
        let before = self.scene().map(|s| s.id.clone());
        let headings = headings_of(self.script_text());
        let entries: Vec<(String, usize)> = self
            .project()
            .scenes
            .iter()
            .zip(self.heading_lines())
            .filter_map(|(s, line)| {
                let place = headings.iter().position(|h| Some(h.line) == line)?;

                Some((s.id.clone(), place))
            })
            .collect();
        let mut scenes = HashMap::new();

        for (id, place) in entries {
            if self.select_scene(&id).is_err() {
                continue;
            }
            let head = &headings[place];
            scenes.insert(place, self.scene_links(&head.text, head.number.as_deref()));
        }

        if let Some(id) = before {
            // The entry was there a moment ago; if it is gone nothing is selected to restore.
            let _ = self.select_scene(&id);
        }

        BookLinks::new(scenes)
    }

    fn scene_links(&self, heading: &str, number: Option<&str>) -> SceneLinks {
        let counts = self
            .plan()
            .map(|plan| (plan.shots.len(), plan.figures.len()));
        let chips = self
            .script_lines()
            .into_iter()
            .filter(|line| !line.chips.is_empty())
            .map(|line| (line.index, line.chips))
            .collect();

        SceneLinks {
            counts,
            chips,
            heading: heading.to_owned(),
            number: number.map(str::to_owned),
        }
    }
}
