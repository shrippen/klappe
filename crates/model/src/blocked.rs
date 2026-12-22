//! A time a person or a shooting location cannot be had (Sperrzeit, N-51): whole days, or the
//! same hours on each day of a span.
//!
//! ```text
//! Theater Hamburg   2027-03-30 ─► 2027-04-02            every day, all day
//! Führung           2027-03-15 ─► 2027-03-16  10–12 h   both days, two hours each
//! ```

use serde::{Deserialize, Serialize};

use crate::version::is_version_date;

/// The length of a time of day written as `HH:MM`.
const CLOCK_LEN: usize = 5;
const LAST_HOUR: u8 = 23;
const LAST_MINUTE: u8 = 59;

/// One blocked time. Days are `YYYY-MM-DD`, times `HH:MM`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocked {
    /// The first day.
    pub from: String,
    /// The last day; the first one again for a single day.
    pub to: String,
    /// The hours on each of these days; both or neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Why, e.g. `Theater Hamburg`; confidential for a person.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
}

impl Blocked {
    /// Both days exist and do not end before they begin.
    pub fn has_valid_days(&self) -> bool {
        is_version_date(&self.from) && is_version_date(&self.to) && self.from <= self.to
    }

    /// No hours, or two times of day of which the second is later.
    pub fn has_valid_hours(&self) -> bool {
        match (&self.start, &self.end) {
            (None, None) => true,
            (Some(start), Some(end)) => is_clock(start) && is_clock(end) && start < end,
            _ => false,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.has_valid_days() && self.has_valid_hours()
    }

    /// Whether the day `date` (`YYYY-MM-DD`) is one of its days.
    pub fn covers(&self, date: &str) -> bool {
        self.from.as_str() <= date && date <= self.to.as_str()
    }
}

/// `00:00` to `23:59`.
fn is_clock(text: &str) -> bool {
    let Some((hour, minute)) = text.split_once(':') else {
        return false;
    };
    let within = |part: &str, last: u8| {
        part.bytes().all(|b| b.is_ascii_digit()) && part.parse::<u8>().is_ok_and(|v| v <= last)
    };

    text.len() == CLOCK_LEN
        && hour.len() == 2
        && within(hour, LAST_HOUR)
        && within(minute, LAST_MINUTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(from: &str, to: &str) -> Blocked {
        Blocked {
            from: from.into(),
            to: to.into(),
            ..Blocked::default()
        }
    }

    fn hours(start: Option<&str>, end: Option<&str>) -> Blocked {
        Blocked {
            start: start.map(Into::into),
            end: end.map(Into::into),
            ..days("2027-03-15", "2027-03-15")
        }
    }

    /// First and last day count, across the end of a month too.
    #[test]
    fn covers_its_first_and_last_day() {
        let span = days("2027-03-30", "2027-04-02");

        for date in ["2027-03-30", "2027-03-31", "2027-04-01", "2027-04-02"] {
            assert!(span.covers(date), "{date}");
        }
        assert!(!span.covers("2027-03-29"));
        assert!(!span.covers("2027-04-03"));
    }

    /// A span must not end before it begins; a day must exist.
    #[test]
    fn an_end_before_the_beginning_is_invalid() {
        assert!(days("2027-03-15", "2027-03-15").is_valid());
        assert!(!days("2027-03-15", "2027-03-14").is_valid());
        assert!(!days("2027-02-30", "2027-03-01").is_valid());
        assert!(!days("2027-03-15", "").is_valid());
    }

    #[test]
    fn hours_are_both_or_neither_and_in_order() {
        assert!(hours(Some("09:00"), Some("12:30")).is_valid());
        assert!(!hours(Some("12:30"), Some("09:00")).is_valid());
        assert!(!hours(Some("09:00"), Some("09:00")).is_valid());
        assert!(!hours(Some("09:00"), None).is_valid());
        assert!(!hours(Some("9:00"), Some("12:00")).is_valid());
        assert!(!hours(Some("09:00"), Some("24:00")).is_valid());
    }
}
