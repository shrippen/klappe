//! A version of the shooting schedule as the surfaces show it (Drehplan, DP-01 to DP-06).

use serde::Serialize;

/// One version with its days, the scenes on no day and the Day out of Days.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScheduleView {
    pub id: String,
    pub name: String,
    pub active: bool,
    pub days: Vec<DayView>,
    /// Register entries on no day, in register order.
    pub unscheduled: Vec<StripRow>,
    /// The calendar days the marks of `dood` stand for, e.g. two units on one date once.
    pub dood_days: Vec<DoodDayView>,
    pub dood: Vec<DoodLine>,
}

/// A shooting day with its strips and sums.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DayView {
    pub id: String,
    pub date: Option<String>,
    pub unit: u8,
    pub strips: Vec<StripRow>,
    pub scenes: usize,
    pub eighths: u64,
    pub prestop_s: u64,
    pub planned_min: u64,
}

/// A strip: a scene with what the board prints, or a move or break with its note.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StripRow {
    /// `scene`, `move` or `break`.
    pub kind: &'static str,
    /// The scene's id; empty for a move or break.
    pub scene: String,
    pub number: String,
    pub heading: String,
    /// The scene is no longer in the book.
    pub not_in_book: bool,
    pub eighths: u32,
    /// The cast numbers of its characters, ascending; characters without one are left out.
    pub cast: Vec<u32>,
    /// A move's or break's note.
    pub note: String,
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
