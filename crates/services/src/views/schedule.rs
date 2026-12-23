//! A version of the shooting schedule as the surfaces show it (Drehplan, DP-01 to DP-06).

use klappe_model::{DayKind, DayMeasure, FreeKind, SortKey};
use serde::Serialize;

use super::StrandMark;

/// A version as the list of versions names it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScheduleName {
    pub id: String,
    pub name: String,
    pub active: bool,
}

/// One version with its days, the scenes on no day and the Day out of Days.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScheduleView {
    pub id: String,
    pub name: String,
    pub active: bool,
    pub days: Vec<DayView>,
    /// Register entries on no day, in register order.
    pub unscheduled: Vec<StripRow>,
    /// The scene ids of the register in book order.
    pub book: Vec<String>,
    /// The calendar days the marks of `dood` stand for, e.g. two units on one date once.
    pub dood_days: Vec<DoodDayView>,
    pub dood: Vec<DoodLine>,
    /// The project's kept free lines, the same for every version.
    pub templates: Vec<TemplateLine>,
}

/// A kept free line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TemplateLine {
    pub kind: FreeKind,
    pub note: String,
    /// `h:mm`; empty without.
    pub duration: String,
    pub no_print: bool,
}

/// A shooting day with its strips and sums.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DayView {
    pub id: String,
    pub date: Option<String>,
    pub kind: DayKind,
    /// The number as a shooting day; none for a day without shooting.
    pub number: Option<usize>,
    pub unit: u8,
    pub strips: Vec<StripRow>,
    pub scenes: usize,
    pub eighths: u64,
    pub prestop_s: u64,
    pub planned_min: u64,
    /// The part of `planned_min` that is free lines.
    pub free_min: u64,
    /// The sums as printed: pages `2 3/8`, pre-stop `m:ss`, planned and free time `h:mm`;
    /// empty for none.
    pub pages: String,
    pub prestop: String,
    pub planned: String,
    /// The head count of the groups of extras in its scenes, each group once (N-25).
    pub extras: u64,
    pub free: String,
    /// Who and what its scenes need and cannot have on its date (N-51), each once.
    pub blocked: Vec<BlockedRow>,
}

/// A strip: a scene with what the board prints, or a free line with its note and time.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StripRow {
    /// `scene`, or a free line's `move`, `break`, `rebuild`, `costume` or `banner`.
    pub kind: &'static str,
    /// The scene's id; empty for a free line.
    pub scene: String,
    pub number: String,
    pub heading: String,
    /// The heading's location, without prefix and time of day.
    pub place: String,
    /// `INT`, `EXT` or `INT/EXT` as the heading says; empty without.
    pub setting: &'static str,
    /// The heading's time of day as written; empty without.
    pub time: String,
    /// The strip colour: `int-day`, `ext-day`, `int-night`, `ext-night`; empty for any other.
    pub tone: &'static str,
    /// The first synopsis of the scene in the book.
    pub synopsis: String,
    /// The length as printed, `1 3/8`; empty without.
    pub length: String,
    /// The scene is no longer in the book.
    pub not_in_book: bool,
    pub eighths: u32,
    /// The cast numbers of its characters, ascending; characters without one are left out.
    pub cast: Vec<u32>,
    /// A free line's note; a banner's text.
    pub note: String,
    /// The strands of the scene (K-43), in the project's order.
    pub strands: Vec<StrandMark>,
    /// The word stamped on the scene (K-43); empty for none.
    pub stamp: String,
    /// A free line's time, `h:mm`; empty without.
    pub duration: String,
    /// The free line is left out of the printed schedule.
    pub no_print: bool,
    /// What the scene needs and cannot have on the date of its day (N-51).
    pub blocked: Vec<BlockedRow>,
}

/// Whether a blocked time is a location's or a person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockedKind {
    Location,
    Person,
}

/// A location or person that cannot be had on a day.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BlockedRow {
    pub kind: BlockedKind,
    pub name: String,
    /// A location's reason; always empty for a person (D-74).
    pub title: String,
    /// The hours, `HH:MM`; empty for the whole day.
    pub start: String,
    pub end: String,
}

/// A column of the Day out of Days.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DoodDayView {
    pub date: Option<String>,
    /// The ids of the shooting days on it, one per unit.
    pub days: Vec<String>,
}

/// A character's row of the Day out of Days.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DoodLine {
    pub character: String,
    pub name: String,
    pub cast_number: Option<u32>,
    /// One code per `dood_days` (`SW`, `W`, `WF`, `SWF`, `H`); empty outside its first and last day.
    pub marks: Vec<&'static str>,
    pub work: usize,
    pub hold: usize,
    /// Its first and last working day, as indexes into `dood_days`.
    pub first: usize,
    pub last: usize,
}

/// What the dialogs of the rough plan and of the splitting offer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScheduleChoices {
    pub sort_keys: [SortKey; 6],
    /// The keys a rough plan starts with.
    pub rough_sort: [SortKey; 4],
    pub measures: Vec<MeasureChoice>,
}

/// A way to fill a day, with the limit offered, as typed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MeasureChoice {
    pub name: DayMeasure,
    pub limit: &'static str,
}

impl Default for ScheduleChoices {
    fn default() -> Self {
        let offered = |name| {
            let limit = match name {
                DayMeasure::Scenes => "6",
                DayMeasure::Planned => "10:00",
                DayMeasure::Prestop => "4:00",
                DayMeasure::Pages => "4",
            };
            MeasureChoice { name, limit }
        };

        Self {
            sort_keys: SortKey::ALL,
            rough_sort: SortKey::ROUGH,
            measures: DayMeasure::ALL.map(offered).into(),
        }
    }
}

/// What a rough plan or a splitting would give, in numbers.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlanPreview {
    /// Shooting days.
    pub days: usize,
    /// Scenes counted with `fallback`.
    pub without_length: usize,
    /// What such a scene counts as: `0:30`, `0:30` or `1/8`.
    pub fallback: String,
    /// The numbers of the scenes longer than a day.
    pub oversize: Vec<String>,
    /// Scenes struck from the book: kept on their strips, counted as nothing.
    pub struck: usize,
    /// A shooting day of the version has a date.
    pub dated: bool,
}
