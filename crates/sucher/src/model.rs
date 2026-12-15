//! The device file `unterwegs/sucher/<device>.yaml` (FORMAT.md, E-30):
//!
//! ```text
//! schema: 1
//! format: { v: {name, width_mm, height_mm}, at }    the project's camera format (a register)
//! stills: [ { id, born, deleted, taken, focal_mm, format, frame?, lut?, position?,
//!             place, name, note } ]                 place, name, note are registers
//! ```

use klappe_unterwegs::{Deleted, Entity, Mark, Reg, Stamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The schema this crate writes and the newest it reads.
pub const SCHEMA: u32 = 1;
/// The folder of the device files inside a Klappe project.
pub const DEVICE_FOLDER: &str = "unterwegs/sucher";

/// A sensor's image area.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Format {
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
}

/// The frame shown when the still was taken, as the person entered it (`2.39` by `1`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub width: f64,
    pub height: f64,
}

/// A position in degrees, WGS 84.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub lat: f64,
    pub lon: f64,
}

/// A saved picture. What it was taken with never changes, so it is no register; its place,
/// name and note are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Still {
    pub id: Uuid,
    pub born: Mark,
    pub deleted: Deleted,
    pub taken: Stamp,
    /// Relative to `format`.
    pub focal_mm: f64,
    pub format: Format,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<Frame>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lut: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
    /// A location of the Klappe project (`drehorte/<id>.toml`), none while unassigned.
    /// The id of a location (`drehorte/<id>.toml`), a short text.
    pub place: Reg<Option<String>>,
    pub name: Reg<String>,
    pub note: Reg<String>,
}

impl Entity for Still {
    fn id(&self) -> Uuid {
        self.id
    }

    fn born(&self) -> Mark {
        self.born
    }

    fn deleted(&self) -> Option<Mark> {
        self.deleted.v
    }
}

/// One device's file, or the union of several.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub schema: u32,
    /// `None` while no file sets it; `Sheet::format` then gives Super 35.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Reg<Format>>,
    #[serde(default)]
    pub stills: Vec<Still>,
}

impl Default for Sheet {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            format: None,
            stills: Vec::new(),
        }
    }
}

impl Format {
    /// Both sizes above 0 (and so neither NaN nor 0).
    pub fn is_valid(&self) -> bool {
        self.width_mm > 0.0
            && self.height_mm > 0.0
            && self.width_mm.is_finite()
            && self.height_mm.is_finite()
    }
}

/// The ratios a frame may have: 0.2 to 10.
const RATIO_RANGE: std::ops::RangeInclusive<f64> = 0.2..=10.0;

impl Frame {
    pub(crate) fn is_valid(&self) -> bool {
        self.width > 0.0 && self.height > 0.0 && RATIO_RANGE.contains(&(self.width / self.height))
    }
}

impl Still {
    /// Whether the entry lies inside the bounds of FORMAT.md; others are skipped on reading.
    pub(crate) fn is_valid(&self) -> bool {
        let frame_ok = self.frame.is_none_or(|f| f.is_valid());

        self.focal_mm > 0.0 && self.focal_mm.is_finite() && self.format.is_valid() && frame_ok
    }

    /// The location the still is read at: `None` if it has none or the location is gone,
    /// `places` being the ids of the locations that exist.
    pub fn place_in(&self, places: &[String]) -> Option<&str> {
        self.place
            .v
            .as_deref()
            .filter(|p| places.iter().any(|q| q == p))
    }
}
