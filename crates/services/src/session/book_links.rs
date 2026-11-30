//! What the project links to each scene of the book: counts of its first plan and the chips
//! of its elements, keyed by the line of the scene's heading in the book.

use std::collections::HashMap;

use super::Session;
use crate::views::{BookLinks, SceneLinks};

impl Session {
    /// The links of every scene of the book that the register holds. Selects each entry in
    /// turn and the one selected before again; the book and the register stay as they are.
    pub fn book_links(&mut self) -> BookLinks {
        let before = self.scene().map(|s| s.id.clone());
        let heads = self.heading_lines();
        let entries: Vec<(String, usize)> = self
            .project()
            .scenes
            .iter()
            .zip(heads)
            .filter_map(|(s, line)| Some((s.id.clone(), line?)))
            .collect();
        let mut scenes = HashMap::new();

        for (id, line) in entries {
            if self.select_scene(&id).is_err() {
                continue;
            }
            scenes.insert(line, self.scene_links());
        }

        if let Some(id) = before {
            // The entry was there a moment ago; if it is gone nothing is selected to restore.
            let _ = self.select_scene(&id);
        }

        BookLinks::new(scenes)
    }

    fn scene_links(&self) -> SceneLinks {
        let counts = self
            .plan()
            .map(|plan| (plan.shots.len(), plan.figures.len()));
        let chips = self
            .script_lines()
            .into_iter()
            .filter(|line| !line.chips.is_empty())
            .map(|line| (line.index, line.chips))
            .collect();

        SceneLinks { counts, chips }
    }
}
