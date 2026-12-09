//! The hits of a search as a report (K-81): a row per hit with its scene, page, kind and line,
//! for the search card's "Treffer als Bericht".
//!
//! ```text
//! find "nacht", only headings  ─►  Scene | Page | Kind       | Line
//!                                  1     | 1    | Scene head | INT. SAAL - NACHT
//! ```

use std::path::Path;

use klappe_export::ReportTable;
use klappe_script::{find_all, located_kinds, parse_located, Query, TextKind};

use super::export::write_file;
use super::report::table_bytes;
use super::Session;
use crate::error::ServiceError;
use crate::scene_number::printed_numbers;
use crate::{Language, ReportFormat};

impl Session {
    /// Writes the hits of `query` in the screenplay to `path` as `format`; the words are
    /// `language`'s. The pages are those of the screenplay's layout, made first if there is
    /// none for this text.
    pub fn export_hits(
        &mut self,
        query: &Query,
        format: ReportFormat,
        path: &Path,
        language: Language,
    ) -> Result<(), ServiceError> {
        self.paginate_if_changed(language);
        let table = self.hit_table(query, language);
        let bytes = table_bytes(&[table], format)?;

        write_file(&self.dir, path, bytes)
    }

    /// Scene (as printed, empty before the first heading), page, kind and text of the line
    /// of every hit, in text order.
    pub(super) fn hit_table(&self, query: &Query, language: Language) -> ReportTable {
        let text = self.script_text();
        let lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
        let located = parse_located(text);
        let kinds = located_kinds(text, &located);
        let printed = printed_numbers(&located);
        let pages = self.script_pages();

        let rows = find_all(&lines, &located, query)
            .iter()
            .map(|hit| {
                let scene = printed.iter().rev().find(|p| p.line <= hit.line);
                // The title page is no page of the layout.
                let page = match kinds[hit.line] {
                    TextKind::Title => None,
                    _ => pages.map(|p| p.label_at(hit.line)),
                };

                vec![
                    scene.map(|p| p.number.clone()).unwrap_or_default(),
                    page.unwrap_or_default(),
                    language.text(&format!("search.kind.{}", kinds[hit.line].name())),
                    lines[hit.line].clone(),
                ]
            })
            .collect();

        ReportTable {
            title: hit_title(query, language),
            head: vec![
                language.text("report.scene"),
                language.text("report.page"),
                language.text("report.kind"),
                language.text("report.line"),
            ],
            rows,
        }
    }
}

/// The title: the search word, the kind it was limited to and the character whose dialogue
/// it was limited to.
fn hit_title(query: &Query, language: Language) -> String {
    let kind = match query.kind {
        Some(kind) => language.text(&format!("search.kind.{}", kind.name())),
        None => language.text("search.allKinds"),
    };

    let title = language
        .text("report.hits")
        .replace("{find}", query.find)
        .replace("{kind}", &kind);

    match query.speaker {
        Some(speaker) => format!(
            "{title}{}",
            language
                .text("report.hitsSpeaker")
                .replace("{speaker}", speaker)
        ),
        None => title,
    }
}

#[cfg(test)]
mod tests {
    use klappe_script::{Case, TextKind};

    use super::*;

    #[test]
    fn the_title_names_the_word_and_the_kind() {
        let query = |kind| Query {
            find: "NACHT",
            case: Case::Ignore,
            speaker: None,
            kind,
        };
        let language = Language::German;

        let heading = hit_title(&query(Some(TextKind::Heading)), language);
        assert!(heading.contains("NACHT"));
        assert!(heading.contains(&language.text("search.kind.heading")));

        let all = hit_title(&query(None), language);
        assert!(all.contains(&language.text("search.allKinds")));
        assert!(!all.contains("ANNA"));

        let by = Query {
            speaker: Some("ANNA"),
            ..query(None)
        };
        assert!(hit_title(&by, language).contains("ANNA"));
    }
}
