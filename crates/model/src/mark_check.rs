//! Whether a mark is one the editor, a template file and a project file all take: every number
//! finite and within the bounds of `limits`. One place for the three, so that what an edit
//! allows can always be filed as a template.

use crate::limits::{
    is_camera_height_m, is_camera_lens_mm, is_hold_s, is_tilt_deg, leg_rig, MAX_SET_M,
};
use crate::{CameraMark, Gaze, GazeTarget, Mark, ObjectMark, Point};

/// The part of a mark that is out of bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MarkFault {
    /// The place or a bend of the way: the first one out of bounds.
    Place(Point),
    /// The time of arrival.
    Time,
    Facing,
    Hold,
    Tilt,
    Height,
    Lens,
}

/// A place within the set's bounds. Excludes NaN.
fn is_place(point: &Point) -> bool {
    point.x_m.abs() <= MAX_SET_M && point.y_m.abs() <= MAX_SET_M
}

/// What the figure's and the camera's mark have in common.
fn common_fault(
    at_s: f64,
    facing_deg: f64,
    hold_s: f64,
    at: &Point,
    via: &[Point],
) -> Option<MarkFault> {
    if !at_s.is_finite() {
        return Some(MarkFault::Time);
    }
    if !facing_deg.is_finite() {
        return Some(MarkFault::Facing);
    }
    if !is_hold_s(hold_s) {
        return Some(MarkFault::Hold);
    }
    let far = std::iter::once(at).chain(via).find(|p| !is_place(p));

    far.map(|p| MarkFault::Place(*p))
}

/// What is wrong with a figure's mark, if anything: `nan`, `inf` and `1e307` are valid TOML
/// but cannot be saved again or drawn.
pub fn figure_mark_fault(mark: &Mark) -> Option<MarkFault> {
    common_fault(mark.at_s, 0.0, mark.hold_s, &mark.at, &mark.via)
}

/// What is wrong with a figure's gaze (D-64), if anything: as `figure_mark_fault`.
pub fn gaze_fault(gaze: &Gaze) -> Option<MarkFault> {
    if !gaze.at_s.is_finite() {
        return Some(MarkFault::Time);
    }

    match &gaze.target {
        GazeTarget::Point { at } if !is_place(at) => Some(MarkFault::Place(*at)),
        _ => None,
    }
}

/// What is wrong with a figure's gazes, if anything: a gaze `gaze_fault` refuses, or times that
/// are not in order (the gaze at a time is found by it, `figure_placed`).
pub fn gazes_fault(gazes: &[Gaze]) -> Option<MarkFault> {
    if let Some(fault) = gazes.iter().find_map(gaze_fault) {
        return Some(fault);
    }

    gazes
        .windows(2)
        .any(|pair| pair[0].at_s > pair[1].at_s)
        .then_some(MarkFault::Time)
}

/// What is wrong with a set object's mark (LH-24), if anything: as `figure_mark_fault`, the
/// turn counting as the facing.
pub fn object_mark_fault(mark: &ObjectMark) -> Option<MarkFault> {
    common_fault(mark.at_s, mark.rotation_deg, mark.hold_s, &mark.at, &[])
}

/// Like `figure_mark_fault` for a camera's mark, but for its height (which rig it counts with
/// depends on the marks around it): the tilt within straight down and up, a lens set at the
/// mark within the lens bounds.
pub fn camera_mark_fault_no_height(mark: &CameraMark) -> Option<MarkFault> {
    let common = common_fault(mark.at_s, mark.facing_deg, mark.hold_s, &mark.at, &mark.via);
    if common.is_some() {
        return common;
    }
    if !is_tilt_deg(mark.tilt_deg) {
        return Some(MarkFault::Tilt);
    }
    if !mark.lens_mm.is_none_or(is_camera_lens_mm) {
        return Some(MarkFault::Lens);
    }

    None
}

/// What is wrong with mark `index` of `marks` for a template file: as
/// `camera_mark_fault_no_height`, and the lens height from the floor up to a crane's (a
/// drone's, up to the drone limit).
pub fn camera_mark_fault(marks: &[CameraMark], index: usize) -> Option<MarkFault> {
    let mark = &marks[index];

    camera_mark_fault_no_height(mark).or_else(|| {
        let fits = is_camera_height_m(mark.height_m, leg_rig(marks, index));

        (!fits).then_some(MarkFault::Height)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark_at(x_m: f64, y_m: f64) -> Mark {
        Mark {
            at_s: 0.0,
            at: Point::new(x_m, y_m),
            pose: Default::default(),
            hold_s: 0.0,
            via: Vec::new(),
            curve: Default::default(),
            arrival: Default::default(),
            departure: Default::default(),
        }
    }

    #[test]
    fn gazes_are_in_order_and_within_bounds() {
        let point = |at_s: f64, x_m: f64| Gaze {
            at_s,
            target: GazeTarget::Point {
                at: Point::new(x_m, 0.0),
            },
        };

        assert_eq!(gazes_fault(&[point(0.0, 1.0), point(2.0, 1.0)]), None);
        assert_eq!(
            gazes_fault(&[point(2.0, 1.0), point(0.0, 1.0)]),
            Some(MarkFault::Time)
        );
        assert_eq!(
            gazes_fault(&[point(0.0, 1e307)]),
            Some(MarkFault::Place(Point::new(1e307, 0.0)))
        );
    }

    #[test]
    fn a_place_is_finite_and_within_the_set() {
        assert_eq!(figure_mark_fault(&mark_at(MAX_SET_M, -MAX_SET_M)), None);
        assert_eq!(
            figure_mark_fault(&mark_at(MAX_SET_M + 1.0, 0.0)),
            Some(MarkFault::Place(Point::new(MAX_SET_M + 1.0, 0.0)))
        );
        // NaN equals nothing, so only the variant can be asked for.
        assert!(matches!(
            figure_mark_fault(&mark_at(f64::NAN, 0.0)),
            Some(MarkFault::Place(_))
        ));
        assert_eq!(
            figure_mark_fault(&mark_at(0.0, f64::INFINITY)),
            Some(MarkFault::Place(Point::new(0.0, f64::INFINITY)))
        );
    }
}
