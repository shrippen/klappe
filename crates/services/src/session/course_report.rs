//! The figures over the running time (K-76): which figure is in which scene of the book, with
//! or without a reply, and the longest stretch without it.
//!
//! ```text
//! book scenes ─► scene_figures + speaking ─► marks per figure ─┬─► window (drawn)
//!                                                              ├─► PDF (drawn)
//!                                                              └─► CSV / ODS / XLSX (a table)
//! ```

use std::cmp::Reverse;
use std::path::Path;

use klappe_export::{Course, CourseLine, Cue, ReportTable, Theme};
use klappe_script::{length_text, plain_text};

use super::export::write_file;
use super::report::table_bytes;
use super::Session;
use crate::error::ServiceError;
use crate::views::{CourseMark, CourseRow, CourseScene, FigureCourse};
use crate::{CourseOrder, Language, Report, ReportFormat};

/// The pause of a figure that is in every scene from its first to its last, or in one only.
const NO_PAUSE: &str = "–";

impl Session {
    /// The figures over the running time, the rows in the order `order`. The lengths are those
    /// of the screenplay's layout, made first if there is none for this text.
    pub fn figure_course(
        &mut self,
        order: CourseOrder,
        language: Language,
    ) -> Result<FigureCourse, ServiceError> {
        self.prepare_report(Report::Course, language)?;

        Ok(self.course(order))
    }

    /// Writes the figures over the running time to `path`: drawn as PDF, as a table else.
    pub fn export_course(
        &mut self,
        order: CourseOrder,
        format: ReportFormat,
        path: &Path,
        language: Language,
    ) -> Result<(), ServiceError> {
        self.prepare_report(Report::Course, language)?;
        let bytes = match format {
            ReportFormat::Pdf => {
                let course = self.drawn_course(order, language);
                // A book in which nobody is in any scene has nothing to draw: the empty table.
                match course.rows.is_empty() {
                    true => table_bytes(&[self.course_table(order, language)], format)?,
                    false => klappe_export::course_pdf(&course, Theme::Light)?,
                }
            }
            _ => table_bytes(&[self.course_table(order, language)], format)?,
        };

        write_file(&self.dir, path, bytes)
    }

    fn course(&self, order: CourseOrder) -> FigureCourse {
        let eighths = self.scene_eighths();
        let numbers = self.printed_numbers();
        let cast = &self.project.characters;
        let mut marks: Vec<Vec<CourseMark>> = vec![Vec::new(); cast.len()];
        let mut scenes = Vec::new();

        for (entry, scene) in self.book_scenes() {
            let speaking = self.speaking(entry);
            for figure in self.scene_figures(entry, scene) {
                let Some(at) = cast.iter().position(|c| c.id == figure.id) else {
                    continue;
                };
                marks[at].push(CourseMark {
                    scene: scenes.len(),
                    speaks: speaking.contains(&figure.id),
                });
            }

            let length = eighths.get(&scene.id).copied().unwrap_or_default();
            scenes.push(CourseScene {
                id: scene.id.clone(),
                number: numbers.of(scene),
                heading: plain_text(&scene.heading),
                eighths: length,
                length: length_text(length),
            });
        }

        let mut found: Vec<_> = cast
            .iter()
            .zip(marks)
            .filter(|(_, marks)| !marks.is_empty())
            .collect();
        // Both sorts are stable: figures alike keep the order of the project.
        match order {
            CourseOrder::FirstAppearance => found.sort_by_key(|(_, m)| m[0].scene),
            CourseOrder::SceneCount => {
                found.sort_by_key(|(_, m)| (Reverse(m.len()), m[0].scene));
            }
        }

        let rows = found
            .into_iter()
            .map(|(figure, marks)| CourseRow {
                id: figure.id.clone(),
                name: figure.name.clone(),
                pause: match longest_pause(&marks, &scenes) {
                    0 => NO_PAUSE.to_owned(),
                    pause => length_text(pause),
                },
                marks,
            })
            .collect();

        FigureCourse { scenes, rows }
    }

    /// A row per figure: its first scene, how many it is in and speaks in, the longest pause.
    pub(super) fn course_table(&self, order: CourseOrder, language: Language) -> ReportTable {
        let t = |k: &str| language.text(k);
        let course = self.course(order);
        let rows = course
            .rows
            .iter()
            .map(|r| {
                let first = r
                    .marks
                    .first()
                    .map(|m| course.scenes[m.scene].number.clone());

                vec![
                    r.name.clone(),
                    first.unwrap_or_default(),
                    r.marks.len().to_string(),
                    r.marks.iter().filter(|m| m.speaks).count().to_string(),
                    r.pause.clone(),
                ]
            })
            .collect();

        ReportTable {
            title: t("report.verlauf"),
            head: vec![
                t("report.figure"),
                t("report.firstAppearance"),
                t("report.scenes"),
                t("report.dialogueScenes"),
                t("report.longestPause"),
            ],
            rows,
        }
    }

    fn drawn_course(&self, order: CourseOrder, language: Language) -> Course {
        let t = |k: &str| language.text(k);
        let course = self.course(order);
        let rows = course
            .rows
            .into_iter()
            .map(|r| CourseLine {
                name: r.name,
                count: r.marks.len().to_string(),
                pause: r.pause,
                marks: r
                    .marks
                    .into_iter()
                    .map(|m| {
                        let cue = if m.speaks { Cue::Speaks } else { Cue::Silent };

                        (m.scene, cue)
                    })
                    .collect(),
            })
            .collect();

        Course {
            title: t("report.verlauf"),
            speaks: t("report.withSpeech"),
            silent: t("report.withoutSpeech"),
            count_head: t("report.scenes"),
            pause_head: t("report.longestPause"),
            scenes: course
                .scenes
                .into_iter()
                .map(|s| (s.number, s.eighths))
                .collect(),
            rows,
        }
    }
}

/// The longest stretch in eighths between two scenes of `marks`: the lengths of the scenes in
/// between.
fn longest_pause(marks: &[CourseMark], scenes: &[CourseScene]) -> usize {
    marks
        .windows(2)
        .map(|pair| {
            let between = &scenes[pair[0].scene + 1..pair[1].scene];

            between.iter().map(|s| s.eighths).sum()
        })
        .max()
        .unwrap_or_default()
}
