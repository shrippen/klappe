//! The strands as the views take them (K-43).

use klappe_model::Sheet;

use super::Session;
use crate::views::{StrandMark, StrandRow};

impl Session {
    /// The strands of a scene's sheet, in the project's order; an id no strand has is left out.
    pub(super) fn strand_marks(&self, sheet: &Sheet) -> Vec<StrandMark> {
        self.project
            .strands
            .iter()
            .filter(|s| sheet.strands.contains(&s.id))
            .map(|s| StrandMark {
                id: s.id.clone(),
                name: s.name.clone(),
                color: s.color.name(),
            })
            .collect()
    }

    /// The project's strands with the number of scenes each is on.
    pub(super) fn strand_rows(&self) -> Vec<StrandRow> {
        self.project
            .strands
            .iter()
            .map(|strand| StrandRow {
                id: strand.id.clone(),
                name: strand.name.clone(),
                color: strand.color.name(),
                scenes: self
                    .project
                    .scenes
                    .iter()
                    .filter(|s| s.sheet.strands.contains(&strand.id))
                    .count(),
            })
            .collect()
    }
}
