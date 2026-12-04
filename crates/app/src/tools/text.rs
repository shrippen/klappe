//! The numbers of a measurement written with the catalogue's decimal separator and unit.

use super::ANGLE_DECIMALS;

/// Decimals a measured length shows.
const MEASURE_DECIMALS: usize = 2;

/// Between the length and the angle of a measurement caption.
pub const MEASURE_SEPARATOR: &str = " · ";

/// `value` with at most `decimals` places, no trailing zeros, the catalogue's decimal
/// separator.
fn number_text(value: f64, decimals: usize, decimal: &str) -> String {
    let fixed = format!("{value:.decimals$}");

    fixed
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', decimal)
}

/// `length_m` as the caption of a measurement: two decimals at most, the catalogue's decimal
/// separator and unit ("4,25 m").
pub fn length_text(length_m: f64, decimal: &str, unit: &str) -> String {
    format!(
        "{} {unit}",
        number_text(length_m, MEASURE_DECIMALS, decimal)
    )
}

/// `angle_deg` as the caption of a measurement: one decimal at most ("26,6°").
pub fn angle_text(angle_deg: f64, decimal: &str, unit: &str) -> String {
    format!("{}{unit}", number_text(angle_deg, ANGLE_DECIMALS, decimal))
}
