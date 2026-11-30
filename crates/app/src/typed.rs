//! Measures and counts typed in the forms, read for the session (LH-01 to LH-03).

use klappe_services::{read_number, Field, Range, ServiceError, Unit};

/// What the bridge and the form use for "a single person".
const NO_GROUP: u32 = 0;

/// The head count as the model has it: `None` for a single person.
pub(crate) fn group_of(count: u32) -> Option<u32> {
    match count {
        NO_GROUP => None,
        n => Some(n),
    }
}

/// The diameter typed in the character form (LH-25): blank is the standard size. The session
/// sets the range.
pub fn figure_size(text: &str) -> Result<Option<f64>, ServiceError> {
    if text.trim().is_empty() {
        return Ok(None);
    }

    read_number(Field::Size, text, Unit::Metre, Range::Positive).map(Some)
}

/// Width, depth and room height typed in the location form, `"8,5"` or `"8.5 m"`; the session
/// sets the range.
pub fn sizes(width: &str, depth: &str, height: &str) -> Result<(f64, f64, f64), ServiceError> {
    let width_m = read_number(Field::Width, width, Unit::Metre, Range::Any)?;
    let depth_m = read_number(Field::Depth, depth, Unit::Metre, Range::Any)?;
    let height_m = read_number(Field::RoomHeight, height, Unit::Metre, Range::Any)?;

    Ok((width_m, depth_m, height_m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_services::FigureColor;

    #[test]
    fn lengths_take_commas_and_units() {
        assert_eq!(sizes("8,5", " 12 m ", "2,6").ok(), Some((8.5, 12.0, 2.6)));
        assert!(matches!(
            sizes("8", "breit", "2,6"),
            Err(ServiceError::BadValue {
                field: Field::Depth,
                ..
            })
        ));
        assert!(matches!(
            sizes("8", "5", "hoch"),
            Err(ServiceError::BadValue {
                field: Field::RoomHeight,
                ..
            })
        ));
    }

    /// Audit, Fund 2: no range here (the session sets it), but never NaN or infinity.
    #[test]
    fn lengths_have_no_range_here() {
        assert_eq!(sizes("0", "-3", "0").ok(), Some((0.0, -3.0, 0.0)));
        assert!(sizes("", "1", "1").is_err());
        assert!(sizes("inf", "1", "1").is_err());
        assert!(sizes("8 s", "1", "1").is_err());
        assert!(sizes("1", "1", "").is_err());
    }

    #[test]
    fn colours_go_by_their_role_name() {
        assert_eq!(FigureColor::from_name("purple"), Some(FigureColor::Purple));
        assert_eq!(FigureColor::from_name("magenta"), None);
        assert_eq!(FigureColor::Cyan.name(), "cyan");
    }

    /// LH-25: a blank size field is the standard, a number is metres, anything else is refused.
    #[test]
    fn a_typed_figure_size_is_metres_or_standard() {
        assert_eq!(figure_size("  ").unwrap(), None);
        assert_eq!(figure_size("2,4 m").unwrap(), Some(2.4));
        assert_eq!(figure_size("0.7").unwrap(), Some(0.7));
        assert!(figure_size("gross").is_err());
        assert!(figure_size("-1").is_err());
    }
}
