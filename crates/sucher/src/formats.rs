//! The camera formats offered as a choice (E-30). Sizes are the sensor's image area in mm.

use crate::model::Format;

/// The name of the format that holds when no file names one.
pub const DEFAULT_FORMAT: &str = "Super 35";

/// Name, width, height in mm. Sources: Super 35 full aperture (SMPTE 59, as in FORMAT.md),
/// Academy 35 (SMPTE 59 camera aperture), Full frame (35 mm still frame), ARRI's
/// published sensor areas for Alexa 35 (4.6K Open Gate), Alexa Mini LF (LF Open Gate) and
/// Alexa Mini (Open Gate), Super 16 (SMPTE 201 / ISO 69), Micro Four Thirds (standard).
const PRESETS: [(&str, f64, f64); 8] = [
    (DEFAULT_FORMAT, 24.89, 18.66),
    ("Academy 35", 21.94, 16.00),
    ("Vollformat", 36.00, 24.00),
    ("ARRI Alexa 35 Open Gate", 27.99, 19.22),
    ("ARRI Alexa Mini LF Open Gate", 36.70, 25.54),
    ("ARRI Alexa Mini Open Gate", 28.25, 18.17),
    ("Super 16", 12.52, 7.41),
    ("Micro Four Thirds", 17.3, 13.0),
];

/// The formats to choose from, `DEFAULT_FORMAT` first.
pub fn presets() -> Vec<Format> {
    PRESETS
        .iter()
        .map(|&(name, width_mm, height_mm)| Format {
            name: name.to_string(),
            width_mm,
            height_mm,
        })
        .collect()
}

impl Format {
    /// Super 35, the format of a project that sets none.
    pub fn standard() -> Self {
        let (name, width_mm, height_mm) = PRESETS[0];

        Self {
            name: name.to_string(),
            width_mm,
            height_mm,
        }
    }
}
