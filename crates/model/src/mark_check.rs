//! Whether a mark is one the editor, a template file and a project file all take: every number
//! finite and within the bounds of `limits`. One place for the three, so that what an edit
//! allows can always be filed as a template.

use crate::limits::{
    is_camera_height_m, is_camera_lens_mm, is_hold_s, is_tilt_deg, leg_rig, MAX_SET_M,
};
use crate::{CameraMark, Mark, Point};

/// A place within the set's bounds. Excludes NaN.
pub fn is_place(point: &Point) -> bool {
    point.x_m.abs() <= MAX_SET_M && point.y_m.abs() <= MAX_SET_M
}

/// Whether every number of a figure's mark is one the editor takes: `nan`, `inf` and `1e307`
/// are valid TOML but cannot be saved again or drawn.
pub fn is_figure_mark(mark: &Mark) -> bool {
    mark.at_s.is_finite()
        && mark.facing_deg.is_finite()
        && is_hold_s(mark.hold_s)
        && is_place(&mark.at)
        && mark.via.iter().all(is_place)
}

/// Like `is_figure_mark` for a camera's mark, but for its height (which rig it counts with
/// depends on the marks around it): the tilt within straight down and up, a lens set at the
/// mark within the lens bounds.
pub fn is_camera_mark_no_height(mark: &CameraMark) -> bool {
    mark.at_s.is_finite()
        && mark.facing_deg.is_finite()
        && is_tilt_deg(mark.tilt_deg)
        && is_hold_s(mark.hold_s)
        && is_place(&mark.at)
        && mark.via.iter().all(is_place)
        && mark.lens_mm.is_none_or(is_camera_lens_mm)
}

/// Whether mark `index` of `marks` is one a template file takes: `is_camera_mark_no_height`,
/// and the lens height from the floor up to a crane's (a drone's, up to the drone limit).
pub fn is_camera_mark(marks: &[CameraMark], index: usize) -> bool {
    let mark = &marks[index];

    is_camera_mark_no_height(mark) && is_camera_height_m(mark.height_m, leg_rig(marks, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_finite_and_within_the_set() {
        assert!(is_place(&Point::new(MAX_SET_M, -MAX_SET_M)));
        assert!(!is_place(&Point::new(MAX_SET_M + 1.0, 0.0)));
        assert!(!is_place(&Point::new(f64::NAN, 0.0)));
        assert!(!is_place(&Point::new(0.0, f64::INFINITY)));
    }
}
