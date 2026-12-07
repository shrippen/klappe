//! The elements report (K-70): a row per element of the book with the scenes and pages that
//! need it, the list for props, costume and the other departments.
//!
//! ```text
//! scene 12: Brief, Mantel ─┐
//! scene 14: Brief          ├─► Requisite │ Brief  │ offen │ 12, 14 │ 3, 4 │ 2
//! scene 23 (struck): Lampe ─┘  (Lampe has no row)
//! ```

use klappe_export::ReportTable;
use klappe_model::ElementCategory;

use super::Session;
use crate::Language;

const LIST_SEPARATOR: &str = ", ";

/// What one element needs, gathered scene by scene.
struct Need<'a> {
    category: usize,
    element: &'a klappe_model::Element,
    scenes: Vec<String>,
    pages: Vec<String>,
}

impl Session {
    /// Category, element, status, scenes, pages and count of every element in a scene of the
    /// book (on the sheet or in a worn look), by category in the sheet's order, then by name.
    /// A page is the one the scene's heading is on, once.
    pub(super) fn element_table(&self, language: Language) -> ReportTable {
        let t = |k: &str| language.text(k);
        let spans = self.scene_spans();
        let pages = self.script_pages();
        let mut needs: Vec<Need> = Vec::new();

        for (i, scene) in self.book_scenes() {
            // Page 1 has no break; the others are called as on paper (`3`, `3A`).
            let page = spans.get(&scene.id).map(|span| {
                let own = pages.and_then(|p| p.breaks.iter().find(|b| b.page == span.page));

                own.map_or_else(|| span.page.to_string(), |b| b.label.clone())
            });
            let page = page.unwrap_or_default();

            for (category, elements) in self.extract_categories(i, scene) {
                let place = ElementCategory::ALL.iter().position(|c| *c == category);
                for element in elements {
                    let found = needs.iter().position(|n| n.element.id == element.id);
                    let at = found.unwrap_or(needs.len());
                    if found.is_none() {
                        needs.push(Need {
                            category: place.unwrap_or_default(),
                            element,
                            scenes: Vec::new(),
                            pages: Vec::new(),
                        });
                    }

                    let need = &mut needs[at];
                    need.scenes.push(scene.number.clone());
                    if !page.is_empty() && !need.pages.contains(&page) {
                        need.pages.push(page.clone());
                    }
                }
            }
        }
        needs.sort_by_cached_key(|n| (n.category, n.element.name.to_lowercase()));

        let rows = needs
            .iter()
            .map(|n| {
                vec![
                    t(&format!(
                        "elementCategory.{}",
                        ElementCategory::ALL[n.category].name()
                    )),
                    n.element.name.clone(),
                    t(&format!("elementStatus.{}", n.element.status.name())),
                    n.scenes.join(LIST_SEPARATOR),
                    n.pages.join(LIST_SEPARATOR),
                    n.scenes.len().to_string(),
                ]
            })
            .collect();

        ReportTable {
            title: t("report.elemente"),
            head: vec![
                t("report.category"),
                t("report.element"),
                t("report.status"),
                t("report.scenes"),
                t("report.pages"),
                t("report.count"),
            ],
            rows,
        }
    }
}
