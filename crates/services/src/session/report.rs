//! The reports of DB-61: scenes, scripted locations, characters by scene, and the extract of
//! the breakdown. The words of every cell are worked out here; `export/` sets them.
//!
//! ```text
//! project + book + sheets ─► ReportTable ─┬─► PDF / CSV / ODS / XLSX
//!                          └► ExtractPage ─► PDF (a page per scene)
//! ```

use std::collections::HashMap;
use std::path::Path;

use klappe_export::{ExtractBox, ExtractPage, ReportTable, Theme};
use klappe_model::{
    same_place_name, BookState, Character, Element, ElementCategory, ElementUse, Kind, Scene,
};
use klappe_script::plain_text;

use super::day_report::{day_bytes, grid_views};
use super::element_report::TIMES;
use super::export::write_file;
use super::statistics::SCENE_TABLE;
use super::treatment::synopses_of;
use super::Session;
use crate::error::ServiceError;
use crate::sheet_time::{show_planned, show_prestop};
use crate::views::ReportTableView;
use crate::{CourseOrder, Language, Report, ReportFormat};

/// The cell of a character in a scene of the cross table.
const IN_SCENE: &str = "X";
const LIST_SEPARATOR: &str = ", ";
/// Between the synopses of one scene.
const SYNOPSIS_SEPARATOR: &str = " / ";
const NUMBER_SEPARATOR: &str = "  ";
/// Indent of a place below its group in the place report.
const PLACE_INDENT: &str = "  ";
/// Between a character's name and its look in the extract.
const LOOK_SEPARATOR: &str = " – ";

/// `tables` as the file of `format`.
pub(super) fn table_bytes(
    tables: &[ReportTable],
    format: ReportFormat,
) -> Result<Vec<u8>, ServiceError> {
    let bytes = match (format, tables) {
        (ReportFormat::Pdf, _) => klappe_export::tables_pdf(tables, Theme::Light)?,
        (ReportFormat::Csv, [one]) => klappe_export::report_csv(one).into_bytes(),
        (ReportFormat::Csv, _) => klappe_export::tables_csv(tables).into_bytes(),
        (ReportFormat::Ods, _) => klappe_export::tables_ods(tables)?,
        (ReportFormat::Xlsx, _) => klappe_export::tables_xlsx(tables)?,
    };

    Ok(bytes)
}

/// The pages of the extract as sections of a view, a table per scene: its facts, then each
/// box as its title and its lines (`head` names the two columns).
///
/// ```text
/// 12  INT. SALON
///             | Spieltag: Tag 3
///             | Vorstopp: 1:35
/// Requisite   | Brief (offen)
///             | Öllampe (offen)
/// ```
fn extract_tables(pages: &[ExtractPage], head: [String; 2]) -> Vec<ReportTable> {
    pages
        .iter()
        .map(|page| {
            let facts = page.facts.iter().map(|f| vec![String::new(), f.clone()]);
            let boxes = page.boxes.iter().flat_map(|b| {
                b.lines.iter().enumerate().map(|(i, line)| {
                    let title = if i == 0 {
                        b.title.clone()
                    } else {
                        String::new()
                    };

                    vec![title, line.clone()]
                })
            });

            ReportTable {
                title: page.title.clone(),
                head: head.to_vec(),
                rows: facts.chain(boxes).collect(),
            }
        })
        .collect()
}

/// An element's line of the extract, e.g. `Weinglas × 6 (offen), eins zerbricht`.
fn extract_line(element: &Element, status: &str, used: Option<&ElementUse>) -> String {
    let count = used.and_then(|u| u.count);
    let count = count.map(|c| format!(" {TIMES} {c}")).unwrap_or_default();
    let note = used.map(|u| u.note.as_str()).filter(|n| !n.is_empty());
    let note = note.map(|n| format!(", {n}")).unwrap_or_default();

    format!("{}{count} ({status}){note}", element.name)
}

impl Session {
    /// Writes `report` to `path` as `format`; the words are `language`'s. The scenes' lengths
    /// are those of the screenplay's layout, made first if there is none for this text. The
    /// dialogue report needs `export_dialogue`: it is of one character.
    pub fn export_report(
        &mut self,
        report: Report,
        format: ReportFormat,
        path: &Path,
        language: Language,
    ) -> Result<(), ServiceError> {
        if report == Report::Course {
            return self.export_course(CourseOrder::default(), format, path, language);
        }

        self.write_report(report, "", format, path, language)
    }

    /// Writes the dialogue report (DB-52) of the character `figure` to `path`, as
    /// `export_report` does the others.
    pub fn export_dialogue(
        &mut self,
        figure: &str,
        format: ReportFormat,
        path: &Path,
        language: Language,
    ) -> Result<(), ServiceError> {
        self.write_report(Report::Dialogue, figure, format, path, language)
    }

    fn write_report(
        &mut self,
        report: Report,
        figure: &str,
        format: ReportFormat,
        path: &Path,
        language: Language,
    ) -> Result<(), ServiceError> {
        self.prepare_report(report, language)?;
        let bytes = self.report_bytes(report, figure, format, language)?;

        write_file(&self.dir, path, bytes)
    }

    /// The tables of `report` as a file would hold them, for a surface to show: the same
    /// title, head and rows, worked out by the same code. `figure` is the character of the
    /// dialogue report, empty for any other.
    ///
    /// ```text
    /// project ─► tables_of ─┬─► export_report ─► file
    ///                       └─► report_tables ─► window
    /// ```
    pub fn report_tables(
        &mut self,
        report: Report,
        figure: &str,
        language: Language,
    ) -> Result<Vec<ReportTableView>, ServiceError> {
        self.prepare_report(report, language)?;
        if let Some(grid) = self.day_grid(report, language) {
            return Ok(grid_views(grid?, report, language));
        }
        // The extract shows as its PDF does, a section per scene; its other files are one table.
        if report == Report::Extract {
            let pages = self.extract_pages(language);
            let head = [
                language.text("report.category"),
                language.text("report.element"),
            ];
            let book: Vec<String> = self.book_scenes().map(|(_, s)| s.id.clone()).collect();

            return Ok(extract_tables(&pages, head)
                .into_iter()
                .zip(book)
                .map(|(table, id)| {
                    let scenes = vec![id; table.rows.len()];

                    ReportTableView::new(table, scenes)
                })
                .collect());
        }

        let tables = self.scened_tables(report, figure, language)?;

        Ok(tables
            .into_iter()
            .map(|(table, scenes)| ReportTableView::new(table, scenes))
            .collect())
    }

    /// Lays the text out if it changed, for the lengths; a report of the book needs a scene in it.
    pub(super) fn prepare_report(
        &mut self,
        report: Report,
        language: Language,
    ) -> Result<(), ServiceError> {
        self.paginate_if_changed(language);
        if report.needs_scenes() && self.book_scenes().next().is_none() {
            return Err(ServiceError::NoBookScenes);
        }

        Ok(())
    }

    fn report_bytes(
        &self,
        report: Report,
        figure: &str,
        format: ReportFormat,
        language: Language,
    ) -> Result<Vec<u8>, ServiceError> {
        if report == Report::Extract && format == ReportFormat::Pdf {
            let pages = self.extract_pages(language);

            return Ok(klappe_export::extract_pdf(&pages, Theme::Light)?);
        }

        if let Some(day) = self.day_grid(report, language) {
            return day_bytes(day?, report, format, language);
        }

        let tables = self.tables_of(report, figure, language)?;

        table_bytes(&tables, format)
    }

    /// The tables a report is made of; most are one, the statistics several.
    fn tables_of(
        &self,
        report: Report,
        figure: &str,
        language: Language,
    ) -> Result<Vec<ReportTable>, ServiceError> {
        let tables = self.scened_tables(report, figure, language)?;

        Ok(tables.into_iter().map(|(table, _)| table).collect())
    }

    /// `tables_of`, each table with the id of the scene of every row (empty for a row of no
    /// scene or of several): the scenes of the book, a note's, a reply's, a revised scene.
    fn scened_tables(
        &self,
        report: Report,
        figure: &str,
        language: Language,
    ) -> Result<Vec<(ReportTable, Vec<String>)>, ServiceError> {
        let book = || self.book_scenes().map(|(_, s)| s.id.clone()).collect();
        let none = |table: ReportTable| {
            let scenes = vec![String::new(); table.rows.len()];

            (table, scenes)
        };
        let tables = match report {
            Report::Statistics => self
                .statistic_tables(language)
                .into_iter()
                .enumerate()
                .map(|(i, table)| match i == SCENE_TABLE {
                    true => (table, book()),
                    false => none(table),
                })
                .collect(),
            Report::Dialogue => vec![self.dialogue_table(figure, language)?],
            Report::Notes => vec![self.note_table(language)],
            Report::Revisions => vec![self.revision_table(language)?],
            Report::Elements => vec![none(self.element_table(language))],
            Report::Course => vec![none(self.course_table(CourseOrder::default(), language))],
            Report::Scenes | Report::Cast => vec![(self.report_table(report, language), book())],
            _ => vec![none(self.report_table(report, language))],
        };

        Ok(tables)
    }

    /// The id of each scene by the text line of its heading.
    pub(super) fn scene_ids_by_line(&self) -> HashMap<usize, String> {
        let lines = self.heading_lines();

        self.project
            .scenes
            .iter()
            .zip(lines)
            .filter_map(|(scene, line)| Some((line?, scene.id.clone())))
            .collect()
    }

    fn report_table(&self, report: Report, language: Language) -> ReportTable {
        let t = |k: &str| language.text(k);
        let title = t(&format!("report.{}", report.name()));
        let (head, rows) = match report {
            Report::Contacts => (
                vec![
                    t("field.name"),
                    t("report.department"),
                    t("report.function"),
                    t("report.phone"),
                    t("report.mail"),
                    t("report.address"),
                ],
                self.contact_rows(language),
            ),
            Report::Agencies => (
                vec![
                    t("team.agency"),
                    t("team.contactPerson"),
                    t("report.phone"),
                    t("report.mail"),
                    t("report.actor"),
                    t("report.roles"),
                ],
                self.agency_report_rows(language),
            ),
            Report::Scenes => self.scene_report_table(language),
            Report::Places => (
                vec![t("report.place"), t("report.location"), t("report.scenes")],
                self.place_report_rows(),
            ),
            Report::Cast => self.cast_table(language),
            Report::Extract => self.extract_table(language),
            // These have tables of their own (`statistics.rs`, `notes.rs`, `revision_report.rs`,
            // `element_report.rs`, `course_report.rs`, `day_report.rs`).
            Report::Statistics
            | Report::Dialogue
            | Report::Notes
            | Report::Revisions
            | Report::Elements
            | Report::Course
            | Report::Dood
            | Report::DoodPlaces
            | Report::DoodElements
            | Report::Extras => (Vec::new(), Vec::new()),
        };

        ReportTable { title, head, rows }
    }

    /// The scenes of the book with their index in `project.scenes`: the reports leave out
    /// what is struck from the book and what is no scene.
    pub(super) fn book_scenes(&self) -> impl Iterator<Item = (usize, &Scene)> {
        let scenes = self.project.scenes.iter().enumerate();

        scenes.filter(|(_, s)| s.kind == Kind::Scene && s.state == BookState::InBook)
    }

    /// The characters of the scene at `entry`: those with a cue in the book, then those the
    /// sheet names that have none.
    pub(super) fn scene_figures(&self, entry: usize, scene: &Scene) -> Vec<&Character> {
        let speaking = self.speaking(entry);
        let silent = scene
            .sheet
            .characters
            .iter()
            .filter(|id| !speaking.contains(id));

        speaking
            .iter()
            .chain(silent)
            .filter_map(|id| self.project.character(id))
            .collect()
    }

    /// The head and rows of the scene report; the columns of the strands and stamps (K-43)
    /// only when a scene of the book has one.
    fn scene_report_table(&self, language: Language) -> (Vec<String>, Vec<Vec<String>>) {
        let t = |k: &str| language.text(k);
        let mut head = vec![
            t("field.number"),
            t("report.heading"),
            t("report.synopsis"),
            t("report.length"),
            t("report.figures"),
        ];
        let mut rows = self.report_scene_rows();

        let sheets: Vec<_> = self.book_scenes().map(|(_, s)| &s.sheet).collect();
        let strands: Vec<String> = sheets
            .iter()
            .map(|sheet| {
                let marks = self.strand_marks(sheet);
                let names: Vec<&str> = marks.iter().map(|m| m.name.as_str()).collect();

                names.join(LIST_SEPARATOR)
            })
            .collect();
        let stamps: Vec<String> = sheets.iter().map(|s| s.stamp.clone()).collect();

        for (key, cells) in [("report.strands", strands), ("report.stamp", stamps)] {
            if cells.iter().all(String::is_empty) {
                continue;
            }
            head.push(t(key));
            for (row, cell) in rows.iter_mut().zip(cells) {
                row.push(cell);
            }
        }

        (head, rows)
    }

    /// Number, heading, synopses, length (pages in eighths, from the layout) and characters.
    fn report_scene_rows(&self) -> Vec<Vec<String>> {
        let book = self.script.scenes();
        let numbers = self.printed_numbers();

        self.book_scenes()
            .map(|(i, scene)| {
                let synopses = self
                    .book_scene_of(i)
                    .and_then(|n| book.get(n))
                    .map(synopses_of)
                    .unwrap_or_default();

                let names: Vec<&str> = self
                    .scene_figures(i, scene)
                    .iter()
                    .map(|c| c.name.as_str())
                    .collect();

                vec![
                    numbers.of(scene),
                    // As printed: without notes and emphasis marks.
                    plain_text(&scene.heading),
                    synopses.join(SYNOPSIS_SEPARATOR),
                    self.scene_length(&scene.id),
                    names.join(LIST_SEPARATOR),
                ]
            })
            .collect()
    }

    /// A summary row per group (its name, no shooting location, the scenes of all its places in
    /// project order), its places indented below; a place that is its own group is one plain row.
    ///
    /// ```text
    /// HAUS                 | | 1, 2, 5
    ///   HAUS – KÜCHE       | Hof | 1, 5
    ///   HAUS – FLUR        | Hof | 2
    /// HOF                  | | 3
    /// ```
    fn place_report_rows(&self) -> Vec<Vec<String>> {
        let (mut places, _) = self.shot_scenes();
        let in_book: Vec<usize> = self.book_scenes().map(|(i, _)| i).collect();
        let numbers = self.printed_numbers();
        for (i, place) in places.iter_mut().enumerate() {
            if !in_book.contains(&i) {
                *place = None;
            }
        }

        let rows = self.place_rows(&places);
        let mut groups: Vec<(&str, Vec<usize>)> = Vec::new();
        for (i, place) in self.places.iter().enumerate() {
            let group = place.group();
            match groups.iter_mut().find(|(g, _)| same_place_name(g, group)) {
                Some((_, members)) => members.push(i),
                None => groups.push((group, vec![i])),
            }
        }

        // The printed numbers of the scenes in any of the places `members`.
        let scenes_in = |members: &[usize]| {
            self.project
                .scenes
                .iter()
                .zip(&places)
                .filter(|(_, o)| {
                    o.is_some_and(|o| members.iter().any(|i| self.places[*i].id == o.id))
                })
                .map(|(s, _)| numbers.of(s))
                .collect::<Vec<_>>()
                .join(LIST_SEPARATOR)
        };

        let mut out = Vec::new();
        for (group, members) in groups {
            let places_of = |i: &usize| &self.places[*i];
            let own = members.len() == 1 && same_place_name(&places_of(&members[0]).name, group);
            if !own {
                out.push(vec![group.to_owned(), String::new(), scenes_in(&members)]);
            }

            for i in members {
                let p = &rows[i];
                let indent = if own { "" } else { PLACE_INDENT };

                out.push(vec![
                    format!("{indent}{}", p.name),
                    p.location_name.clone(),
                    scenes_in(&[i]),
                ]);
            }
        }

        out
    }

    /// A row per scene, a column per character that is in any scene, `X` where it is in it,
    /// or the name of its look there.
    fn cast_table(&self, language: Language) -> (Vec<String>, Vec<Vec<String>>) {
        let in_scenes: Vec<Vec<&str>> = self
            .book_scenes()
            .map(|(i, s)| {
                let figures = self.scene_figures(i, s);

                figures.iter().map(|c| c.id.as_str()).collect()
            })
            .collect();
        let cast: Vec<&Character> = self
            .project
            .characters
            .iter()
            .filter(|c| in_scenes.iter().any(|ids| ids.contains(&c.id.as_str())))
            .collect();

        let numbers = self.cast_numbers();
        let printed = self.printed_numbers();
        let mut head = vec![language.text("report.scene")];
        head.extend(cast.iter().map(|c| {
            let mut name = c.name.clone();
            if c.profile.off_only {
                name = format!("{name} ({})", language.text("report.offOnly"));
            }
            match numbers.get(&c.id) {
                Some(number) => format!("{number}{NUMBER_SEPARATOR}{name}"),
                None => name,
            }
        }));
        let rows = self
            .book_scenes()
            .zip(&in_scenes)
            .map(|((_, scene), ids)| {
                let mut row = vec![printed.of(scene)];
                for c in &cast {
                    if !ids.contains(&c.id.as_str()) {
                        row.push(String::new());
                        continue;
                    }

                    let look = self.scene_look(scene, &c.id);
                    row.push(look.map_or(IN_SCENE, |l| l.name.as_str()).to_owned());
                }

                row
            })
            .collect();

        (head, rows)
    }

    /// Name, department, function, phone, mail and address of every person, by department
    /// (those without one last), then by name.
    fn contact_rows(&self, language: Language) -> Vec<Vec<String>> {
        let team = &self.project.team;

        self.listed_persons()
            .into_iter()
            .map(|p| {
                let contact = team.contacts.get(&p.id).cloned().unwrap_or_default();
                let department = p
                    .department
                    .map(|d| language.text(&format!("department.{}", d.name())))
                    .unwrap_or_default();

                vec![
                    p.name.clone(),
                    department,
                    p.function.clone(),
                    contact.phone,
                    contact.mail,
                    contact.address,
                ]
            })
            .collect()
    }

    /// Head and rows of the extract as a table: a row per element of a scene. Quantity and
    /// note are columns only when a scene of the book says one (K-66).
    fn extract_table(&self, language: Language) -> (Vec<String>, Vec<Vec<String>>) {
        let said = self.book_scenes().any(|(_, s)| !s.sheet.uses.is_empty());
        let mut head = vec![
            language.text("report.scene"),
            language.text("report.category"),
            language.text("report.element"),
            language.text("report.status"),
        ];
        let mut rows = self.element_rows_of_scenes(language);
        if said {
            head.push(language.text("report.quantity"));
            head.push(language.text("report.hint"));
        } else {
            rows.iter_mut().for_each(|r| r.truncate(head.len()));
        }

        (head, rows)
    }

    /// Scene, category, element, status, quantity and note: a row per element of a scene.
    fn element_rows_of_scenes(&self, language: Language) -> Vec<Vec<String>> {
        let mut rows = Vec::new();
        let numbers = self.printed_numbers();

        for (i, scene) in self.book_scenes() {
            for (category, elements) in self.extract_categories(i, scene) {
                for element in elements {
                    let used = scene.sheet.use_of(&element.id);
                    let count = used.and_then(|u| u.count);
                    rows.push(vec![
                        numbers.of(scene),
                        language.text(&format!("elementCategory.{}", category.name())),
                        element.name.clone(),
                        language.text(&format!("elementStatus.{}", element.status.name())),
                        count.map(|c| c.to_string()).unwrap_or_default(),
                        used.map(|u| u.note.clone()).unwrap_or_default(),
                    ]);
                }
            }
        }

        rows
    }

    /// The elements of the scene's sheet and those of the looks its characters wear, by
    /// category; an element in both is there once.
    pub(super) fn extract_categories(
        &self,
        entry: usize,
        scene: &Scene,
    ) -> Vec<(ElementCategory, Vec<&Element>)> {
        let mut ids = scene.sheet.elements.clone();

        for (_, look) in self.worn_looks(entry, scene) {
            for id in &look.elements {
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
        }

        self.group_by_category(&ids)
    }

    /// A page per scene: head, the sheet's facts, a box per category that has elements and one
    /// for the characters.
    fn extract_pages(&self, language: Language) -> Vec<ExtractPage> {
        let numbers = self.printed_numbers();

        self.book_scenes()
            .map(|(i, scene)| {
                let sheet = &scene.sheet;
                let facts = [
                    ("report.storyDay", sheet.story_day.clone()),
                    ("report.prestop", show_prestop(sheet.prestop_s)),
                    ("report.planned", show_planned(sheet.planned_min)),
                ];
                let mut boxes: Vec<ExtractBox> = self
                    .extract_categories(i, scene)
                    .into_iter()
                    .map(|(category, elements)| ExtractBox {
                        title: language.text(&format!("elementCategory.{}", category.name())),
                        lines: elements
                            .iter()
                            .map(|e| {
                                let status = format!("elementStatus.{}", e.status.name());

                                extract_line(e, &language.text(&status), sheet.use_of(&e.id))
                            })
                            .collect(),
                    })
                    .collect();
                let figures = self.scene_figures(i, scene);
                if !figures.is_empty() {
                    boxes.push(ExtractBox {
                        title: language.text("report.figures"),
                        lines: figures
                            .iter()
                            .map(|c| match self.scene_look(scene, &c.id) {
                                Some(look) => format!("{}{LOOK_SEPARATOR}{}", c.name, look.name),
                                None => c.name.clone(),
                            })
                            .collect(),
                    });
                }

                ExtractPage {
                    title: format!(
                        "{}{NUMBER_SEPARATOR}{}",
                        numbers.of(scene),
                        plain_text(&scene.heading)
                    )
                    .trim()
                    .to_owned(),
                    facts: facts
                        .iter()
                        .filter(|(_, value)| !value.is_empty())
                        .map(|(key, value)| format!("{}: {value}", language.text(key)))
                        .collect(),
                    boxes,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_is_a_table_of_facts_and_boxes() {
        let page = ExtractPage {
            title: "12  INT. SALON".into(),
            facts: vec!["Spieltag: Tag 3".into()],
            boxes: vec![ExtractBox {
                title: "Requisite".into(),
                lines: vec!["Brief (offen)".into(), "Lampe (offen)".into()],
            }],
        };

        let tables = extract_tables(&[page], ["Kategorie".into(), "Element".into()]);

        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].title, "12  INT. SALON");
        assert_eq!(tables[0].head, ["Kategorie", "Element"]);
        assert_eq!(
            tables[0].rows,
            [
                ["", "Spieltag: Tag 3"],
                ["Requisite", "Brief (offen)"],
                ["", "Lampe (offen)"],
            ]
        );
    }
}
