//! The marks that make two devices' data joinable (LF-61): a hybrid logical clock value per
//! change, and the register that holds one value with the mark of its last change.
//!
//! ```text
//! Mark = (secs, n, device)   ordered in that order; unique per device and edit
//! Reg<T> = { v, at }         the later `at` wins; equal marks compare the JSON of `v`
//! ```
//! `secs` is the wall clock but never behind a mark already seen, `n` counts edits within
//! one second, so a device's marks only go up even when its clock is wrong.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::SetError;
use crate::stamp::Stamp;

/// Length of a device id as text.
const DEVICE_HEX_LEN: usize = 8;
const MARK_PARTS: usize = 3;

/// Tells one device's marks from another's: 8 hex characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(u32);

impl DeviceId {
    pub const ZERO: DeviceId = DeviceId(0);

    pub fn new(raw: u32) -> Self {
        Self(raw)
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:0width$x}", self.0, width = DEVICE_HEX_LEN)
    }
}

impl FromStr for DeviceId {
    type Err = SetError;

    fn from_str(text: &str) -> Result<Self, SetError> {
        let bad = || SetError::Mark(text.to_string());
        if text.len() != DEVICE_HEX_LEN {
            return Err(bad());
        }

        u32::from_str_radix(text, 16).map(Self).map_err(|_| bad())
    }
}

impl Serialize for DeviceId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for DeviceId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;

        text.parse().map_err(serde::de::Error::custom)
    }
}

/// When and where a value was last changed. Text form `<secs>-<n>-<device>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mark {
    secs: i64,
    n: u32,
    device: DeviceId,
}

impl Mark {
    /// Older than every edit: the standard template and an untouched sheet.
    pub const ZERO: Mark = Mark {
        secs: 0,
        n: 0,
        device: DeviceId::ZERO,
    };

    pub fn new(secs: i64, n: u32, device: DeviceId) -> Self {
        Self { secs, n, device }
    }

    /// The wall-clock second the mark was made in.
    pub fn secs(&self) -> i64 {
        self.secs
    }

    /// The device that made the change.
    pub fn device(&self) -> DeviceId {
        self.device
    }

    /// The mark of the next edit on `device`: later than `high`, the highest mark the
    /// sheet holds, and than the clock `now_secs` if that is ahead.
    pub fn after(high: Mark, now_secs: i64, device: DeviceId) -> Self {
        if now_secs > high.secs {
            return Self::new(now_secs, 0, device);
        }

        Self::new(high.secs, high.n + 1, device)
    }
}

impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}-{}", self.secs, self.n, self.device)
    }
}

impl FromStr for Mark {
    type Err = SetError;

    fn from_str(text: &str) -> Result<Self, SetError> {
        let bad = || SetError::Mark(text.to_string());
        // From the right, so a negative `secs` keeps its sign.
        let mut parts = text.rsplitn(MARK_PARTS, '-');
        let device = parts.next().ok_or_else(bad)?.parse()?;
        let n = parts.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
        let secs = parts.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;

        Ok(Self { secs, n, device })
    }
}

impl Serialize for Mark {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Mark {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;

        text.parse().map_err(serde::de::Error::custom)
    }
}

/// The moment of an edit: the wall clock with its offset (for what is shown and dated) and
/// the mark every change of the edit carries.
#[derive(Debug, Clone, Copy)]
pub struct Now {
    pub stamp: Stamp,
    pub mark: Mark,
}

/// A value and the mark of its last change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reg<T> {
    pub v: T,
    pub at: Mark,
}

impl<T> Reg<T> {
    pub fn new(v: T, at: Mark) -> Self {
        Self { v, at }
    }

    /// A value older than every edit.
    pub fn zero(v: T) -> Self {
        Self::new(v, Mark::ZERO)
    }
}

impl<T: Serialize + Clone> Reg<T> {
    /// The later change; equal marks (a bug or a cloned device) go by the JSON of the
    /// value, so both devices still pick the same one.
    pub fn join(&self, other: &Self) -> Self {
        let json = |r: &Self| serde_json::to_string(&r.v).unwrap_or_default();
        let a = (self.at, json(self));
        let b = (other.at, json(other));

        if a >= b {
            return self.clone();
        }

        other.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_only_go_up_and_read_back() {
        let device = DeviceId::new(0xa1b2_c3d4);
        let high = Mark::new(100, 5, DeviceId::new(7));

        // A clock ahead: the clock. Equal or behind: the same second, the next count.
        assert_eq!(Mark::after(high, 200, device), Mark::new(200, 0, device));
        assert_eq!(Mark::after(high, 100, device), Mark::new(100, 6, device));
        assert_eq!(Mark::after(high, 50, device), Mark::new(100, 6, device));
        assert!(Mark::after(high, 50, device) > high);

        let text = Mark::new(1_780_000_000, 3, device).to_string();
        assert_eq!(text, "1780000000-3-a1b2c3d4");
        assert_eq!(
            text.parse::<Mark>().unwrap(),
            Mark::new(1_780_000_000, 3, device)
        );
        assert!(Mark::ZERO < Mark::new(0, 1, DeviceId::ZERO));
        assert!("1-2".parse::<Mark>().is_err());
        assert!("1-2-xyz".parse::<Mark>().is_err());
    }

    #[test]
    fn the_later_value_wins_and_equal_marks_agree_both_ways() {
        let at = |secs| Mark::new(secs, 0, DeviceId::new(1));
        let old = Reg::new("b", at(1));
        let new = Reg::new("a", at(2));
        let twin = Reg::new("c", at(2));

        assert_eq!(old.join(&new), new);
        assert_eq!(new.join(&old), new);
        assert_eq!(new.join(&twin), twin.join(&new));
    }
}
