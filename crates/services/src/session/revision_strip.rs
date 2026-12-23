//! The revision each page belongs to (K-52): the youngest version whose page of that number
//! differs from the one before it; the unlocked changes count to the next version.
//!
//! ```text
//! page "3A":  v1 (white) ── v2 (blue) ── v3 (pink) ── now
//!             absent        new          same         changed  ─► yellow
//! ```

use std::collections::HashMap;

use klappe_export::SheetRevision;
use klappe_model::{PageStart, RevisionColor, Version};

use super::{page_texts, Draft};
use crate::error::ServiceError;
use crate::script_pages::{Layout, RevisionStrip, ScriptPrint};
use crate::session::Session;
use crate::versions::{color_text, next_color, text_language};

/// Page numbers changed since the first version, and by which.
#[derive(Debug, Default)]
pub(crate) struct Strip {
    /// Number -> the last state that changed it: 1 the second version, and so on.
    ages: HashMap<String, usize>,
    /// The revision of state `n` at `n - 1`.
    revisions: Vec<SheetRevision>,
}

impl Strip {
    /// The revision of `page`; a sheet of struck pages has that of the youngest it names.
    pub(crate) fn of(&self, page: &klappe_script::Page) -> Option<SheetRevision> {
        let age = page
            .omitted
            .iter()
            .chain([&page.label])
            .filter_map(|label| self.ages.get(label))
            .max()?;

        self.revisions.get(age - 1).cloned()
    }
}

impl Session {
    /// The colours of the pages of `layout`, if asked for and there is a version. Reads the
    /// text of every version.
    pub(in crate::session) fn strip_of(
        &self,
        print: &ScriptPrint,
        layout: &Layout,
    ) -> Result<Strip, ServiceError> {
        if print.revision_strip == RevisionStrip::Off || self.versions.is_empty() {
            return Ok(Strip::default());
        }

        let by_label = |text: &str, starts: &[PageStart]| -> HashMap<String, String> {
            page_texts(text, starts).into_iter().collect()
        };
        let mut states = Vec::new();
        for version in &self.versions {
            if version.pages.is_empty() {
                return Err(ServiceError::NoVersionPages(version.name.clone()));
            }
            let text = self.draft_text(&Draft::Version(version.id.clone()))?;
            states.push(by_label(&text, &version.pages));
        }
        let now = self.script_text();
        states.push(by_label(now, &layout.page_starts(now)));

        let mut ages = HashMap::new();
        for (age, pair) in states.windows(2).enumerate() {
            let changed = pair[1]
                .iter()
                .filter(|(label, text)| pair[0].get(*label) != Some(text));
            ages.extend(changed.map(|(label, _)| (label.clone(), age + 1)));
        }
        let language = text_language(&self.project.script, print.language);
        let mut colors: Vec<RevisionColor> = self.versions.iter().map(|v| v.color).collect();
        colors.push(next_color(&self.versions));
        let revisions = (1..colors.len())
            .map(|at| {
                let color = colors[at];
                let name = color_text(language, color);
                // `Blue 2`: the colours have started again.
                let round = 1 + rounds_before(&self.versions[..at], color);
                let name = match round {
                    1 => name,
                    _ => format!("{name} {round}"),
                };

                SheetRevision { color, name }
            })
            .collect();

        Ok(Strip { ages, revisions })
    }
}

/// How often `color` has been locked in `versions`.
fn rounds_before(versions: &[Version], color: RevisionColor) -> usize {
    versions.iter().filter(|v| v.color == color).count()
}
