//! A point in time with the UTC offset it was written in.
//!
//! The crate never reads the clock: the caller passes a `Stamp` wherever "now" is needed.
//! The offset is kept so the local time of day (scan light, LF-21) survives a round trip.
//! Text form is ISO 8601 with offset, whole seconds: `2026-12-03T21:30:00+01:00`.

use std::fmt;
use std::str::FromStr;

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::{Offset, TimeZone};
use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::VfxError;

const FORMAT: &str = "%Y-%m-%dT%H:%M:%S%:z";
/// Length of `+01:00`.
const OFFSET_TEXT: usize = 6;
const SECS_PER_HOUR: i32 = 3600;
const SECS_PER_MINUTE: i32 = 60;

/// An instant and the offset to read it in; compares by instant.
#[derive(Debug, Clone, Copy)]
pub struct Stamp {
    at: Timestamp,
    offset: Offset,
}

impl Stamp {
    /// Whole seconds only, so a stored and a re-read stamp are equal.
    pub fn new(at: Timestamp, offset: Offset) -> Self {
        let at = Timestamp::from_second(at.as_second()).unwrap_or(at);

        Self { at, offset }
    }

    pub fn timestamp(&self) -> Timestamp {
        self.at
    }

    /// Wall clock in the stored offset.
    pub fn local(&self) -> DateTime {
        self.at.to_zoned(TimeZone::fixed(self.offset)).datetime()
    }

    /// The offset the stamp is read in.
    pub fn offset(&self) -> Offset {
        self.offset
    }

    /// `time` of `date` read in `offset`, seconds as the time has them.
    pub fn at_clock(date: Date, time: Time, offset: Offset) -> Result<Self, VfxError> {
        let bad = || VfxError::Time(format!("{date} {time}"));
        let at = offset
            .to_timestamp(date.to_datetime(time))
            .map_err(|_| bad())?;

        Ok(Self::new(at, offset))
    }

    /// Seconds from `other` to `self`.
    pub fn secs_since(&self, other: &Stamp) -> i64 {
        self.at.as_second() - other.at.as_second()
    }
}

impl PartialEq for Stamp {
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at
    }
}

impl Eq for Stamp {}

impl PartialOrd for Stamp {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Stamp {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.at.cmp(&other.at)
    }
}

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let zoned = self.at.to_zoned(TimeZone::fixed(self.offset));

        write!(f, "{}", zoned.strftime(FORMAT))
    }
}

impl FromStr for Stamp {
    type Err = VfxError;

    fn from_str(text: &str) -> Result<Self, VfxError> {
        let bad = || VfxError::Time(text.to_string());
        let at: Timestamp = text.parse().map_err(|_| bad())?;
        let offset = parse_offset(text).ok_or_else(bad)?;

        Ok(Stamp::new(at, offset))
    }
}

/// The trailing `Z` or `±HH:MM` of an ISO 8601 text.
fn parse_offset(text: &str) -> Option<Offset> {
    if text.ends_with('Z') {
        return Some(Offset::UTC);
    }

    let tail = text.get(text.len().checked_sub(OFFSET_TEXT)?..)?;
    let sign = match tail.get(..1)? {
        "+" => 1,
        "-" => -1,
        _ => return None,
    };
    let hours: i32 = tail.get(1..3)?.parse().ok()?;
    let minutes: i32 = tail.get(4..6)?.parse().ok()?;
    let secs = sign * (hours * SECS_PER_HOUR + minutes * SECS_PER_MINUTE);

    Offset::from_seconds(secs).ok()
}

impl Serialize for Stamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Stamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;

        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trip_keeps_offset() {
        let stamp: Stamp = "2026-12-03T21:30:00+01:00".parse().unwrap();

        assert_eq!(stamp.to_string(), "2026-12-03T21:30:00+01:00");
        assert_eq!(stamp.local().to_string(), "2026-12-03T21:30:00");
        assert_eq!(stamp.timestamp().to_string(), "2026-12-03T20:30:00Z");
    }

    #[test]
    fn utc_and_negative_offsets_parse() {
        let utc: Stamp = "2026-12-03T20:30:00Z".parse().unwrap();
        let west: Stamp = "2026-12-03T15:30:00-05:00".parse().unwrap();

        assert_eq!(utc, west);
        assert_eq!(west.to_string(), "2026-12-03T15:30:00-05:00");
        assert_eq!(utc.to_string(), "2026-12-03T20:30:00+00:00");
    }

    #[test]
    fn a_clock_on_a_date_in_an_offset_is_a_stamp_of_it() {
        let base: Stamp = "2026-12-03T21:30:00+05:45".parse().unwrap();
        let date = base.local().date();
        let time = Time::new(1, 10, 0, 0).unwrap();

        let made = Stamp::at_clock(date, time, base.offset()).unwrap();

        assert_eq!(made.to_string(), "2026-12-03T01:10:00+05:45");
    }

    #[test]
    fn garbage_is_an_error() {
        assert!("yesterday".parse::<Stamp>().is_err());
    }
}
