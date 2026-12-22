//! The shooting schedule as the surfaces see it (Drehplan): each version with its days and
//! sums, the scenes on no day and the Day out of Days, worked out by `klappe_planung`.
//!
//! ```text
//! book (length, cues) ─┐
//! scene sheets ────────┼─► SceneFacts ─► klappe_planung ─► ScheduleView
//! cast numbers ────────┘
//! ```

use std::collections::HashMap;

use klappe_model::{BookState, Schedule, ShootDay, Strip};
use klappe_planung::{day_out_of_days, day_totals, unscheduled, DoodDay, DoodRow, SceneFacts};

use super::Session;
use crate::views::{DayView, DoodDayView, DoodLine, ScheduleView, StripRow};

impl Session {
    /// Every version of the shooting schedule, in the project's order.
    pub fn schedules(&self) -> Vec<ScheduleView> {
        let facts = self.scene_facts();
        let numbers = self.cast_numbers();

        self.project
            .schedules
            .iter()
            .map(|s| self.schedule_view(s, &facts, &numbers))
            .collect()
    }

    /// What the schedule needs of each register entry: its length in the book, the sheet's
    /// times and its characters.
    fn scene_facts(&self) -> Vec<SceneFacts> {
        self.project
            .scenes
            .iter()
            .enumerate()
            .map(|(entry, scene)| SceneFacts {
                id: scene.id.clone(),
                eighths: self.laid_eighths(&scene.id) as u32,
                prestop_s: scene.sheet.prestop_s,
                planned_min: scene.sheet.planned_min,
                characters: self
                    .scene_figures(entry, scene)
                    .into_iter()
                    .map(|c| c.id.clone())
                    .collect(),
            })
            .collect()
    }

    fn schedule_view(
        &self,
        schedule: &Schedule,
        facts: &[SceneFacts],
        numbers: &HashMap<String, u32>,
    ) -> ScheduleView {
        let strip = |s: &Strip| self.strip_row(s, facts, numbers);
        let day = |d: &ShootDay| {
            let totals = day_totals(d, facts);
            DayView {
                id: d.id.clone(),
                date: d.date.clone(),
                unit: d.unit,
                strips: d.strips.iter().map(strip).collect(),
                scenes: totals.scenes,
                eighths: totals.eighths,
                prestop_s: totals.prestop_s,
                planned_min: totals.planned_min,
            }
        };
        let open = unscheduled(schedule, &self.project.scenes)
            .into_iter()
            .map(|s| {
                strip(&Strip::Scene {
                    scene: s.id.clone(),
                })
            })
            .collect();

        let dood = day_out_of_days(schedule, facts);
        let column = |d: &DoodDay| DoodDayView {
            date: d.date.clone(),
            days: d
                .units
                .iter()
                .map(|at| schedule.days[*at].id.clone())
                .collect(),
        };

        ScheduleView {
            id: schedule.id.clone(),
            name: schedule.name.clone(),
            active: self.project.active_schedule.as_ref() == Some(&schedule.id),
            days: schedule.days.iter().map(day).collect(),
            unscheduled: open,
            dood_days: dood.days.iter().map(column).collect(),
            dood: self.dood_lines(dood.rows, numbers),
        }
    }

    /// A strip as the board prints it; a scene gone from the register keeps only its id.
    fn strip_row(
        &self,
        strip: &Strip,
        facts: &[SceneFacts],
        numbers: &HashMap<String, u32>,
    ) -> StripRow {
        let mut row = StripRow {
            kind: "scene",
            scene: String::new(),
            number: String::new(),
            heading: String::new(),
            not_in_book: false,
            eighths: 0,
            cast: Vec::new(),
            note: String::new(),
        };

        let id = match strip {
            Strip::Scene { scene } => scene,
            Strip::Move { note } | Strip::Break { note } => {
                row.kind = if matches!(strip, Strip::Move { .. }) {
                    "move"
                } else {
                    "break"
                };
                row.note = note.clone();
                return row;
            }
        };

        row.scene = id.clone();
        if let Some(scene) = self.project.scene(id) {
            row.number = scene.number.clone();
            row.heading = scene.heading.clone();
            row.not_in_book = scene.state == BookState::NotInBook;
        }
        if let Some(f) = facts.iter().find(|f| f.id == *id) {
            row.eighths = f.eighths;
            row.cast = f
                .characters
                .iter()
                .filter_map(|c| numbers.get(c))
                .copied()
                .collect();
            row.cast.sort_unstable();
        }

        row
    }

    fn dood_lines(&self, rows: Vec<DoodRow>, numbers: &HashMap<String, u32>) -> Vec<DoodLine> {
        rows.into_iter()
            .map(|row| DoodLine {
                name: self
                    .project
                    .character(&row.character)
                    .map(|c| c.name.clone())
                    .unwrap_or_default(),
                cast_number: numbers.get(&row.character).copied(),
                marks: row
                    .days
                    .iter()
                    .map(|d| d.map_or("", |m| m.code()))
                    .collect(),
                work: row.work,
                hold: row.hold,
                first: row.first,
                last: row.last,
                character: row.character,
            })
            .collect()
    }
}
