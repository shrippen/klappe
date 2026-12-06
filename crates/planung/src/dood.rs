//! Day out of Days per character (DP-06): on which shooting days a character works, from its
//! first to its last day.
//!
//! ```text
//! day        1    2    3    4    5
//! Anna       SW   H    W    WF   .      work 3, hold 1
//! Burgvogt   .    SWF  .    .    .      work 1
//! ```
//!
//! Every day between two working days is a hold (DP-F2: no drop and pick-up yet).

use klappe_model::Schedule;

use crate::SceneFacts;

/// What a character does on a day between its first and its last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayMark {
    /// First working day of several.
    Start,
    Work,
    /// Last working day of several.
    Finish,
    /// The only working day.
    StartFinish,
    /// Paid but not working, between two working days.
    Hold,
}

impl DayMark {
    /// The code a Day out of Days prints, e.g. `SW`.
    pub fn code(self) -> &'static str {
        match self {
            DayMark::Start => "SW",
            DayMark::Work => "W",
            DayMark::Finish => "WF",
            DayMark::StartFinish => "SWF",
            DayMark::Hold => "H",
        }
    }
}

/// One character's row; `days` has one entry per shooting day, `None` outside its first and
/// last day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoodRow {
    pub character: String,
    pub days: Vec<Option<DayMark>>,
    pub work: usize,
    pub hold: usize,
    /// Indexes into the schedule's days.
    pub first: usize,
    pub last: usize,
}

/// A row for each character who works on a day of `schedule`, in the order they first
/// appear in shooting order. Scenes without facts are skipped.
pub fn day_out_of_days(schedule: &Schedule, facts: &[SceneFacts]) -> Vec<DoodRow> {
    let days = schedule.days.len();
    let mut working: Vec<(String, Vec<bool>)> = Vec::new();

    // Who works on which day: the characters of each scene of the day.
    for (index, day) in schedule.days.iter().enumerate() {
        let scenes = day
            .scenes()
            .filter_map(|id| facts.iter().find(|f| f.id == id));
        for character in scenes.flat_map(|f| &f.characters) {
            let at = match working.iter().position(|(c, _)| c == character) {
                Some(at) => at,
                None => {
                    working.push((character.clone(), vec![false; days]));
                    working.len() - 1
                }
            };
            working[at].1[index] = true;
        }
    }

    working
        .into_iter()
        .filter_map(|(character, on)| row(character, &on))
        .collect()
}

/// The row of a character working on the days `on`; `None` if it works on none.
fn row(character: String, on: &[bool]) -> Option<DoodRow> {
    let first = on.iter().position(|w| *w)?;
    let last = on.iter().rposition(|w| *w)?;

    let days: Vec<Option<DayMark>> = on
        .iter()
        .enumerate()
        .map(|(index, works)| mark(index, *works, first, last))
        .collect();

    Some(DoodRow {
        character,
        work: on.iter().filter(|w| **w).count(),
        hold: days.iter().filter(|d| **d == Some(DayMark::Hold)).count(),
        days,
        first,
        last,
    })
}

/// The mark of day `index` for a character working from day `first` to day `last`.
fn mark(index: usize, works: bool, first: usize, last: usize) -> Option<DayMark> {
    if !works {
        let between = index > first && index < last;
        return between.then_some(DayMark::Hold);
    }

    let mark = match (index == first, index == last) {
        (true, true) => DayMark::StartFinish,
        (true, false) => DayMark::Start,
        (false, true) => DayMark::Finish,
        (false, false) => DayMark::Work,
    };

    Some(mark)
}

#[cfg(test)]
mod tests {
    use klappe_model::{ShootDay, Strip, FIRST_UNIT};

    use super::*;

    fn schedule(days: &[&[&str]]) -> Schedule {
        let day = |(i, scenes): (usize, &&[&str])| ShootDay {
            id: format!("d{i}"),
            date: None,
            unit: FIRST_UNIT,
            strips: scenes
                .iter()
                .map(|s| Strip::Scene {
                    scene: s.to_string(),
                })
                .collect(),
        };

        Schedule {
            id: "s".into(),
            name: "A".into(),
            active: true,
            days: days.iter().enumerate().map(day).collect(),
        }
    }

    fn facts(id: &str, characters: &[&str]) -> SceneFacts {
        SceneFacts {
            id: id.into(),
            characters: characters.iter().map(|c| c.to_string()).collect(),
            ..SceneFacts::default()
        }
    }

    /// The table of the module comment: holds between working days, nothing outside.
    #[test]
    fn marks_follow_the_working_days() {
        use DayMark::*;
        let facts = [
            facts("1", &["anna"]),
            facts("2", &["vogt"]),
            facts("3", &["anna"]),
            facts("4", &["anna"]),
        ];
        let schedule = schedule(&[&["1"], &["2"], &["3"], &["4"], &[]]);

        let rows = day_out_of_days(&schedule, &facts);

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].character, "anna");
        assert_eq!(
            rows[0].days,
            [Some(Start), Some(Hold), Some(Work), Some(Finish), None]
        );
        assert_eq!((rows[0].work, rows[0].hold), (3, 1));
        assert_eq!((rows[0].first, rows[0].last), (0, 3));
        assert_eq!(rows[1].character, "vogt");
        assert_eq!(rows[1].days, [None, Some(StartFinish), None, None, None]);
    }

    /// Two scenes on one day are one working day; a scene without facts is skipped.
    #[test]
    fn a_day_counts_once() {
        let facts = [facts("1", &["anna"]), facts("2", &["anna"])];
        let schedule = schedule(&[&["1", "2", "gone"]]);

        let rows = day_out_of_days(&schedule, &facts);

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].days, [Some(DayMark::StartFinish)]);
        assert_eq!(rows[0].work, 1);
    }

    #[test]
    fn codes_are_the_usual_ones() {
        let codes: Vec<&str> = [
            DayMark::Start,
            DayMark::Work,
            DayMark::Finish,
            DayMark::StartFinish,
            DayMark::Hold,
        ]
        .into_iter()
        .map(DayMark::code)
        .collect();

        assert_eq!(codes, ["SW", "W", "WF", "SWF", "H"]);
    }
}
