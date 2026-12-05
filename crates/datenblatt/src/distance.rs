//! A focus distance (LF-14): a number in metres or feet, or ∞, which is not the same as no
//! value. The value carries the unit it was entered in; a later change of the project's
//! unit counts only for new input.
//!
//! ```text
//! stored:  {reach: 2.4, unit: m}    {reach: "inf", unit: ft}
//! shown:   2,4 m                    ∞
//! ```

use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

/// ∞ as stored and as typed back.
const INFINITE: &str = "inf";
/// LF-18: old focus text is read in metres, to two places.
const ROUND: f64 = 100.0;
/// A value converted for the export, to a thousandth.
const CONVERTED_ROUND: f64 = 1000.0;
const FOOT_M: f64 = 0.3048;
const CM_M: f64 = 0.01;

/// The unit a distance is entered in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    #[default]
    M,
    Ft,
}

impl Unit {
    /// `m`, `ft`: the stored name and the export's `fokus.einheit`.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Unit::M => "m",
            Unit::Ft => "ft",
        }
    }

    /// One of this unit in metres.
    fn metres(&self) -> f64 {
        match self {
            Unit::M => 1.0,
            Unit::Ft => FOOT_M,
        }
    }
}

/// How far: a finite, non-negative number, or ∞.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reach {
    Finite(f64),
    Infinite,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Distance {
    pub reach: Reach,
    pub unit: Unit,
}

impl Distance {
    /// The same distance in `unit`, ∞ staying ∞: 8 ft is 2.438 m. A converted value is
    /// rounded to a thousandth (a millimetre), so a round trip reads as typed: 2.4384 m is 8 ft,
    /// not 7.999999999999999.
    pub(crate) fn in_unit(&self, unit: Unit) -> Distance {
        if unit == self.unit {
            return *self;
        }
        let reach = match self.reach {
            Reach::Finite(n) => {
                let exact = n * self.unit.metres() / unit.metres();
                Reach::Finite((exact * CONVERTED_ROUND).round() / CONVERTED_ROUND)
            }
            Reach::Infinite => Reach::Infinite,
        };

        Distance { reach, unit }
    }

    /// LF-18: focus text of the data before schema 7, in metres: `2,4 m` is 2.4, `8 ft` or
    /// `8'` is 2.44, `240 cm` is 2.4, a bare number counts as metres, `∞` or `unendlich` is
    /// ∞. `None` for text that is no distance.
    pub(crate) fn from_old_text(text: &str) -> Option<Distance> {
        let text = text.trim().to_lowercase();
        if ["∞", "unendlich", INFINITE].contains(&text.as_str()) {
            return Some(Distance {
                reach: Reach::Infinite,
                unit: Unit::M,
            });
        }

        let units = [("ft", FOOT_M), ("'", FOOT_M), ("cm", CM_M), ("m", 1.0)];
        let (number, factor) = units
            .iter()
            .find_map(|(end, factor)| text.strip_suffix(end).map(|n| (n, *factor)))
            .unwrap_or((text.as_str(), 1.0));
        let n: f64 = number.trim().replace(',', ".").parse().ok()?;
        if !n.is_finite() || n < 0.0 {
            return None;
        }

        let metres = (n * factor * ROUND).round() / ROUND;
        Some(Distance {
            reach: Reach::Finite(metres),
            unit: Unit::M,
        })
    }
}

impl Serialize for Reach {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        match self {
            Reach::Finite(n) => out.serialize_f64(*n),
            Reach::Infinite => out.serialize_str(INFINITE),
        }
    }
}

impl<'de> Deserialize<'de> for Reach {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(ReachVisitor)
    }
}

/// A finite, non-negative number or the text `inf`; anything else is refused.
struct ReachVisitor;

impl ReachVisitor {
    fn finite<E: de::Error>(n: f64) -> Result<Reach, E> {
        if !n.is_finite() || n < 0.0 {
            return Err(E::custom("a distance is finite and not negative"));
        }

        Ok(Reach::Finite(n))
    }
}

impl Visitor<'_> for ReachVisitor {
    type Value = Reach;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a number or \"inf\"")
    }

    fn visit_f64<E: de::Error>(self, n: f64) -> Result<Reach, E> {
        Self::finite(n)
    }

    fn visit_u64<E: de::Error>(self, n: u64) -> Result<Reach, E> {
        Self::finite(n as f64)
    }

    fn visit_i64<E: de::Error>(self, n: i64) -> Result<Reach, E> {
        Self::finite(n as f64)
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Reach, E> {
        if text == INFINITE {
            return Ok(Reach::Infinite);
        }

        Err(E::custom("a distance is a number or \"inf\""))
    }
}
