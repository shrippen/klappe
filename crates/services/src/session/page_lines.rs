//! The project's head and foot of the screenplay PDF (K-38), in a surface's words.

use klappe_model::PageLines;
use klappe_script::plain_text;

use super::outside::PROJECT_FILE;
use super::Session;
use crate::catalog::Language;
use crate::error::ServiceError;
use crate::page_lines::{shown, stored, Placeholder, Running};
use crate::placeholders::replaced;
use crate::versions::{color_text, text_language, today};
use crate::views::PlaceholderRow;

impl Session {
    /// The head and foot, their placeholders in `language`'s words.
    pub fn page_lines(&self, language: Language) -> PageLines {
        shown(language, &self.project.page_lines)
    }

    /// The placeholders there are, as `language` writes them, in the order offered.
    pub fn page_placeholders(language: Language) -> Vec<PlaceholderRow> {
        Placeholder::ALL
            .into_iter()
            .map(|p| PlaceholderRow {
                name: p.name(),
                token: format!("{{{}}}", p.word(language)),
            })
            .collect()
    }

    /// Takes the head and foot as a surface shows them, written with the next save. Not an
    /// undo step, as `set_script_setup`.
    pub fn set_page_lines(&mut self, language: Language, lines: PageLines) {
        let lines = stored(language, lines);
        if self.project.page_lines == lines {
            return;
        }

        self.project.page_lines = lines;
        self.project_changed = true;
        self.touch();
    }

    /// `set_page_lines` that writes only that into `projekt.toml` at once, as `keep_settings`.
    pub fn keep_page_lines(
        &mut self,
        language: Language,
        lines: PageLines,
    ) -> Result<(), ServiceError> {
        let lines = stored(language, lines);
        let before = self.before(PROJECT_FILE)?;
        klappe_store::save_page_lines(&self.dir, &lines)?;
        self.project.page_lines = lines;
        self.rebase(PROJECT_FILE, before)?;

        Ok(())
    }

    /// What the head and foot of every page of a print share: the project's `lines`, filled
    /// with its title, version and day. `draft_date` stands in while no version is locked. The
    /// title page's values are one plain line: `**DER TURM**` over two lines has no marks or
    /// break, which would print as `?`.
    pub(super) fn running<'a>(
        &self,
        lines: &'a PageLines,
        (title, draft_date): (String, String),
        language: Language,
        pages: String,
    ) -> Running<'a> {
        let language = text_language(&self.project.script, language);
        let version = self.versions.last().map(|v| {
            replaced(&language.text("pageLines.versionName"), |word| match word {
                "name" => Some(v.name.clone()),
                "color" => Some(color_text(language, v.color)),
                _ => None,
            })
        });
        let (title, draft_date) = (plain_text(&title), plain_text(&draft_date));
        let title = match title.is_empty() {
            true => self.project.title.clone(),
            false => title,
        };

        Running {
            lines,
            title,
            version: version.unwrap_or(draft_date),
            date: today(),
            pages,
        }
    }
}
