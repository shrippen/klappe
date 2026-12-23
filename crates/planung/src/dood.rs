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
//!
//! A day here is a calendar day: two units on one date are one, and dates are in order whatever
//! the order of the schedule's days. A day without a date is a day of its own, at its place.
//!
//! ```text
//! schedule   17.   15. unit 1   (none)   15. unit 2
//! here       15. (units 1, 2)   17.   (none)
//! ```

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

/// The Day out of Days of a schedule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dood {
    pub days: Vec<DoodDay>,
    pub rows: Vec<DoodRow>,
}

/// A calendar day with the schedule's days on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoodDay {
    pub date: Option<String>,
    /// Indexes into the schedule's days, one per unit.
    pub units: Vec<usize>,
}

/// One character's row; `days` has one entry per `Dood::days`, `None` outside its first and
/// last day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoodRow {
    pub character: String,
    pub days: Vec<Option<DayMark>>,
    pub work: usize,
    pub hold: usize,
    /// Indexes into `Dood::days`.
    pub first: usize,
    pub last: usize,
}

/// A row for each character who works on a day of `schedule`, in the order they first
/// appear in shooting order. Scenes without facts are skipped.
pub fn day_out_of_days(schedule: &Schedule, facts: &[SceneFacts]) -> Dood {
    let days = calendar(schedule);
    let mut working: Vec<(String, Vec<bool>)> = Vec::new();

    // Who works on which day: the characters of each scene of the day.
    for (index, day) in days.iter().enumerate() {
        // A day without shooting keeps its scenes, but nobody works them there.
        let units = day.units.iter().map(|at| &schedule.days[*at]);
        let units = units.filter(|unit| unit.kind.is_shoot());
        let scenes = units
            .flat_map(|unit| unit.scenes())
            .filter_map(|id| facts.iter().find(|f| f.id == id));
        for character in scenes.flat_map(|f| &f.characters) {
            let at = match working.iter().position(|(c, _)| c == character) {
                Some(at) => at,
                None => {
                    working.push((character.clone(), vec![false; days.len()]));
                    working.len() - 1
                }
            };
            working[at].1[index] = true;
        }
    }

    let rows = working
        .into_iter()
        .filter_map(|(character, on)| row(character, &on))
        .collect();

    Dood { days, rows }
}

/// The schedule's days as calendar days: one per date, the dates in order at the places of the
/// dated days, e.g. `17., none, 15.` gives `15., none, 17.`.
fn calendar(schedule: &Schedule) -> Vec<DoodDay> {
    let mut days: Vec<DoodDay> = Vec::new();
    for (at, day) in schedule.days.iter().enumerate() {
        let same = |d: &&mut DoodDay| d.date.is_some() && d.date == day.date;
        match days.iter_mut().find(same) {
            Some(found) => found.units.push(at),
            None => days.push(DoodDay {
                date: day.date.clone(),
                units: vec![at],
            }),
        }
    }

    // `YYYY-MM-DD` sorts as text.
    let mut dated: Vec<DoodDay> = days.iter().filter(|d| d.date.is_some()).cloned().collect();
    dated.sort_by(|a, b| a.date.cmp(&b.date));
    let places = days.iter_mut().filter(|d| d.date.is_some());
    for (place, day) in places.zip(dated) {
        *place = day;
    }

    days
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
    use klappe_model::{DayKind, ShootDay, Strip, FIRST_UNIT};

    use super::*;

    fn schedule(days: &[&[&str]]) -> Schedule {
        let day = |(i, scenes): (usize, &&[&str])| ShootDay {
            id: format!("d{i}"),
            date: None,
            kind: DayKind::Shoot,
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

        let rows = day_out_of_days(&schedule, &facts).rows;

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

        let rows = day_out_of_days(&schedule, &facts).rows;

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].days, [Some(DayMark::StartFinish)]);
        assert_eq!(rows[0].work, 1);
    }

    /// The example of the module comment: one day per date, dates in order, a day without a
    /// date where it stood.
    #[test]
    fn days_are_calendar_days() {
        let mut schedule = schedule(&[&["3"], &["1"], &[], &["2"]]);
        let dates = [
            Some("2027-03-17"),
            Some("2027-03-15"),
            None,
            Some("2027-03-15"),
        ];
        for (day, date) in schedule.days.iter_mut().zip(dates) {
            day.date = date.map(str::to_owned);
        }
        let facts = [
            facts("1", &["anna"]),
            facts("2", &["anna"]),
            facts("3", &["anna"]),
        ];

        let dood = day_out_of_days(&schedule, &facts);

        let units: Vec<&[usize]> = dood.days.iter().map(|d| d.units.as_slice()).collect();
        assert_eq!(units, [&[1, 3][..], &[0], &[2]]);
        assert_eq!(dood.days[0].date.as_deref(), Some("2027-03-15"));
        let anna = &dood.rows[0];
        assert_eq!(
            anna.days,
            [Some(DayMark::Start), Some(DayMark::Finish), None]
        );
        assert_eq!((anna.work, anna.first, anna.last), (2, 0, 1));
    }

    /// Scenes left on a day without shooting are no work there.
    #[test]
    fn a_day_off_is_no_work() {
        let mut schedule = schedule(&[&["1"], &["2"]]);
        schedule.days[1].kind = DayKind::Off;
        let facts = [facts("1", &["anna"]), facts("2", &["anna"])];

        let rows = day_out_of_days(&schedule, &facts).rows;

        assert_eq!(rows[0].days, [Some(DayMark::StartFinish), None]);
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
