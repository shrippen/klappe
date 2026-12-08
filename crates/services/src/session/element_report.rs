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

use super::team::fold_name;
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
        let numbers = self.printed_numbers();
        let mut needs: Vec<Need> = Vec::new();

        for (i, scene) in self.book_scenes() {
            let page = pages.zip(spans.get(&scene.id));
            let page = page
                .map(|(p, span)| p.label_of(span.page))
                .unwrap_or_default();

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
                    need.scenes.push(numbers.of(scene));
                    if !page.is_empty() && !need.pages.contains(&page) {
                        need.pages.push(page.clone());
                    }
                }
            }
        }
        needs.sort_by_cached_key(|n| (n.category, fold_name(&n.element.name)));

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
