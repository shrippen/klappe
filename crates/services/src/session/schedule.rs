//! The shooting schedule as the surfaces see it (Drehplan): each version with its days and
//! sums, the scenes on no day and the Day out of Days, worked out by `klappe_planung`.
//!
//! ```text
//! book (length, cues) ─┐
//! scene sheets ────────┼─► SceneFacts ─► klappe_planung ─► ScheduleView
//! cast numbers ────────┘
//! ```

use std::collections::HashMap;

use klappe_model::{
    BookState, Daylight, FreeKind, LineTemplate, Scene, Schedule, ShootDay, SortKey, Strip,
    WordLists,
};
use klappe_planung::{
    day_totals, dood_of, shoot_numbers, unscheduled, DoodDay, DoodRow, SceneFacts,
};
use klappe_script::{heading_place, heading_setting, heading_time, length_text, Setting};

use super::blocked::{add_once, blocked_on, Needs};
use super::Session;
use crate::sheet_time::{show_planned, show_prestop};
use crate::views::{
    BlockedRow, DayView, DoodDayView, DoodLine, ScheduleName, ScheduleView, StripRow, TemplateLine,
};

/// Every register entry as its strip, by scene id.
type Strips<'a> = HashMap<&'a str, StripRow>;

/// The words of a heading's time of day that have a strip colour, in capitals.
const DAY_WORDS: [&str; 2] = ["TAG", "DAY"];
const NIGHT_WORDS: [&str; 2] = ["NACHT", "NIGHT"];

impl Session {
    /// The versions of the shooting schedule, in the project's order.
    pub fn schedule_list(&self) -> Vec<ScheduleName> {
        self.project
            .schedules
            .iter()
            .map(|s| ScheduleName {
                id: s.id.clone(),
                name: s.name.clone(),
                active: self.project.active_schedule.as_ref() == Some(&s.id),
            })
            .collect()
    }

    /// The version `id` with its days, the scenes on no day and the Day out of Days.
    pub fn schedule(&self, id: &str) -> Option<ScheduleView> {
        self.schedule_sorted(id, &[])
    }

    /// Like `schedule`, the scenes on no day sorted by `sort`.
    pub fn schedule_sorted(&self, id: &str, sort: &[SortKey]) -> Option<ScheduleView> {
        let schedule = self.project.schedules.iter().find(|s| s.id == id)?;
        let facts = self.scene_facts();
        let numbers = self.cast_numbers();
        let strips = self.strips(&facts, &numbers);

        let mut view = self.schedule_view(schedule, (&facts, &numbers), &strips);
        if !sort.is_empty() {
            let order = self.sorted_ids(sort);
            let at: HashMap<&str, usize> = order.iter().map(String::as_str).zip(0..).collect();
            view.unscheduled
                .sort_by_key(|row| at.get(row.scene.as_str()).copied());
        }

        Some(view)
    }

    /// What the schedule needs of each register entry: its length in the book, the sheet's
    /// times and its characters.
    pub(super) fn scene_facts(&self) -> Vec<SceneFacts> {
        self.project
            .scenes
            .iter()
            .enumerate()
            .map(|(entry, scene)| SceneFacts {
                id: scene.id.clone(),
                book: scene.state,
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
        (facts, numbers): (&[SceneFacts], &HashMap<String, u32>),
        strips: &Strips,
    ) -> ScheduleView {
        let needs = self.needs(facts);
        let cast = self.cast_needs(facts);
        let day = |d: &ShootDay| {
            let extras = self.day_extras(d, &cast);

            DayView {
                extras: extras.iter().map(|(_, heads)| u64::from(*heads)).sum(),
                ..day_view(d, facts, (strips, &needs))
            }
        };
        let open = unscheduled(schedule, &self.project.scenes)
            .into_iter()
            .filter_map(|s| strips.get(s.id.as_str()).cloned())
            .collect();

        let dood = dood_of(schedule, &cast);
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
            days: schedule
                .days
                .iter()
                .zip(shoot_numbers(schedule))
                .map(|(d, number)| DayView { number, ..day(d) })
                .collect(),
            unscheduled: open,
            book: self.project.scenes.iter().map(|s| s.id.clone()).collect(),
            dood_days: dood.days.iter().map(column).collect(),
            dood: self.dood_lines(dood.rows, numbers),
            templates: self.project.line_templates.iter().map(template).collect(),
        }
    }

    /// The strip of every register entry, made once: a scene stands on one day at most.
    fn strips(&self, facts: &[SceneFacts], numbers: &HashMap<String, u32>) -> Strips<'_> {
        let book = self.script.scenes();
        // A scene the book does not number counts by its place, as it prints.
        let printed = self.printed_numbers();
        let entries = self.project.scenes.iter().zip(facts);

        entries
            .enumerate()
            .map(|(entry, (scene, fact))| {
                let mut row = scene_strip(scene, &self.project.words);
                row.strands = self.strand_marks(&scene.sheet);
                row.number = printed.of(scene);
                row.synopsis = self.synopsis_of(&book, entry);
                if fact.eighths > 0 {
                    row.eighths = fact.eighths;
                    row.length = length_text(fact.eighths as usize);
                }
                row.cast = fact
                    .characters
                    .iter()
                    .filter_map(|c| numbers.get(c))
                    .copied()
                    .collect();
                row.cast.sort_unstable();

                (scene.id.as_str(), row)
            })
            .collect()
    }

    fn dood_lines(&self, rows: Vec<DoodRow>, numbers: &HashMap<String, u32>) -> Vec<DoodLine> {
        rows.into_iter()
            .map(|row| DoodLine {
                name: self
                    .project
                    .character(&row.id)
                    .map(|c| c.name.clone())
                    .unwrap_or_default(),
                cast_number: numbers.get(&row.id).copied(),
                marks: row
                    .days
                    .iter()
                    .map(|d| d.map_or("", |m| m.code()))
                    .collect(),
                work: row.work,
                hold: row.hold,
                first: row.first,
                last: row.last,
                character: row.id,
            })
            .collect()
    }
}

/// A strip without anything on it, of `kind`.
fn blank_strip(kind: &'static str) -> StripRow {
    StripRow {
        kind,
        scene: String::new(),
        number: String::new(),
        heading: String::new(),
        place: String::new(),
        setting: "",
        time: String::new(),
        tone: "",
        synopsis: String::new(),
        length: String::new(),
        not_in_book: false,
        eighths: 0,
        cast: Vec::new(),
        note: String::new(),
        strands: Vec::new(),
        stamp: String::new(),
        duration: String::new(),
        no_print: false,
        blocked: Vec::new(),
    }
}

fn template(template: &LineTemplate) -> TemplateLine {
    TemplateLine {
        kind: template.kind,
        note: template.line.note.clone(),
        duration: show_planned(template.line.minutes),
        no_print: template.line.no_print,
    }
}

fn line_kind(kind: FreeKind) -> &'static str {
    match kind {
        FreeKind::Move => "move",
        FreeKind::Break => "break",
        FreeKind::Rebuild => "rebuild",
        FreeKind::Costume => "costume",
        FreeKind::Banner => "banner",
    }
}

/// What a scene's strip takes from its heading.
fn scene_strip(scene: &Scene, words: &WordLists) -> StripRow {
    let setting = heading_setting(&scene.heading);
    let time = heading_time(&scene.heading).unwrap_or_default();

    StripRow {
        scene: scene.id.clone(),
        heading: scene.heading.clone(),
        place: heading_place(&scene.heading).into_owned(),
        setting: match setting {
            Some(Setting::Interior) => "INT",
            Some(Setting::Exterior) => "EXT",
            Some(Setting::Both) => "INT/EXT",
            None => "",
        },
        tone: tone(setting, &time, words),
        time: time.into_owned(),
        not_in_book: scene.state == BookState::NotInBook,
        stamp: scene.sheet.stamp.clone(),
        ..blank_strip("scene")
    }
}

/// How a built-in time of day counts on the stripboard; `None` for any other word.
pub(super) fn built_in_light(time: &str) -> Option<Daylight> {
    let time = time.to_uppercase();
    if DAY_WORDS.contains(&time.as_str()) {
        return Some(Daylight::Day);
    }

    NIGHT_WORDS
        .contains(&time.as_str())
        .then_some(Daylight::Night)
}

/// How a time of day counts, the project's own words first (K-24); `None` for an unknown one.
pub(super) fn light_of(time: &str, words: &WordLists) -> Option<Daylight> {
    words.daylight(time).or_else(|| built_in_light(time))
}

/// The strip colour of a setting and a time of day, the project's own included (K-24); both
/// must be known.
fn tone(setting: Option<Setting>, time: &str, words: &WordLists) -> &'static str {
    let Some(light) = light_of(time, words) else {
        return "";
    };
    let day = light == Daylight::Day;

    match (setting, day) {
        (Some(Setting::Interior), true) => "int-day",
        (Some(Setting::Exterior), true) => "ext-day",
        (Some(Setting::Interior), false) => "int-night",
        (Some(Setting::Exterior), false) => "ext-night",
        _ => "",
    }
}

/// A day's strips and sums; a scene gone from the register keeps only its id.
fn day_view(day: &ShootDay, facts: &[SceneFacts], (strips, needs): (&Strips, &Needs)) -> DayView {
    let row = |s: &Strip| match s {
        Strip::Scene { scene } => strips
            .get(scene.as_str())
            .cloned()
            .unwrap_or_else(|| StripRow {
                scene: scene.clone(),
                ..blank_strip("scene")
            }),
        line => free_strip(line),
    };
    let mut rows: Vec<StripRow> = day.strips.iter().map(row).collect();
    let blocked = mark_blocked(day.date.as_deref(), &mut rows, needs);
    let totals = day_totals(day, facts);

    DayView {
        id: day.id.clone(),
        date: day.date.clone(),
        kind: day.kind,
        // Numbered by the view, which sees all days.
        number: None,
        unit: day.unit,
        strips: rows,
        blocked,
        extras: 0,
        scenes: totals.scenes,
        eighths: totals.eighths,
        prestop_s: totals.prestop_s,
        planned_min: totals.planned_min,
        free_min: totals.free_min,
        pages: match totals.eighths {
            0 => String::new(),
            eighths => length_text(usize::try_from(eighths).unwrap_or(usize::MAX)),
        },
        prestop: show_prestop(printable(totals.prestop_s)),
        planned: show_planned(printable(totals.planned_min)),
        free: show_planned(printable(totals.free_min)),
    }
}

/// The row of a free line; `scene_strip` makes a scene's.
fn free_strip(strip: &Strip) -> StripRow {
    let Some((kind, line)) = strip.line() else {
        return blank_strip("scene");
    };

    StripRow {
        note: line.note.clone(),
        duration: show_planned(line.minutes),
        no_print: line.no_print,
        ..blank_strip(line_kind(kind))
    }
}

/// Marks the scene strips of a day with a date and gives the day's list; none without a date.
fn mark_blocked(date: Option<&str>, rows: &mut [StripRow], needs: &Needs) -> Vec<BlockedRow> {
    let mut all = Vec::new();
    let Some(date) = date else {
        return all;
    };

    for row in rows {
        let Some(needed) = needs.get(row.scene.as_str()) else {
            continue;
        };
        row.blocked = blocked_on(needed, date);
        for blocked in &row.blocked {
            add_once(&mut all, blocked.clone());
        }
    }

    all
}

/// A sum as the sheet's times are printed; none for 0.
fn printable(sum: u64) -> Option<u32> {
    let sum = u32::try_from(sum).unwrap_or(u32::MAX);

    (sum > 0).then_some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_model::WordList;

    #[test]
    fn an_own_time_of_day_colours_the_strip() {
        let mut words = WordLists::default();
        words.add(WordList::Times, "VORABEND".into(), Daylight::Night);
        words.add(WordList::Times, "DÄMMERUNG".into(), Daylight::Day);
        let ext = Some(Setting::Exterior);

        assert_eq!(tone(ext, "Vorabend", &words), "ext-night");
        assert_eq!(tone(ext, "DÄMMERUNG", &words), "ext-day");
        assert_eq!(tone(ext, "DÄMMERUNG", &WordLists::default()), "");
        assert_eq!(tone(ext, "TAG", &words), "ext-day");
    }
}
