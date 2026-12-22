//! Bounds of the numbers a user can enter. An edit, a template file and a filed template all
//! stay within them, so that no value is saved that cannot be read back or drawn.

use crate::{CameraMark, Rig};

/// Largest side of a set, and furthest a place lies from the origin: a stadium fits; 1e300 m
/// would not draw.
pub const MAX_SET_M: f64 = 1000.0;

/// Highest a lens can be on any rig but a drone: a crane, not a satellite.
pub const MAX_CAMERA_HEIGHT_M: f64 = 50.0;

/// Highest a drone flies: the EU open category's 120 m (D-60).
pub const MAX_DRONE_HEIGHT_M: f64 = 120.0;

/// Whether `height_m` is a lens height for `rig`: from the floor up to a crane's, a drone's up
/// to the drone limit. Excludes NaN.
pub fn is_camera_height_m(height_m: f64, rig: Rig) -> bool {
    let top_m = match rig {
        Rig::Drone => MAX_DRONE_HEIGHT_M,
        _ => MAX_CAMERA_HEIGHT_M,
    };

    (0.0..=top_m).contains(&height_m)
}

/// The rig whose height limit holds for mark `index` of a camera: that of the leg that leads
/// to it, the mark's own `rig`. The first mark has no such leg, so it takes the rig of the leg
/// that leaves it; one mark alone, its own.
pub fn leg_rig(marks: &[CameraMark], index: usize) -> Rig {
    let at = if index == 0 && marks.len() > 1 {
        1
    } else {
        index
    };

    marks[at].rig
}

/// A camera looks straight down at -90° and straight up at 90°.
pub const MAX_TILT_DEG: f64 = 90.0;

/// Whether `tilt_deg` is a tilt a camera can have. Excludes NaN.
pub fn is_tilt_deg(tilt_deg: f64) -> bool {
    (-MAX_TILT_DEG..=MAX_TILT_DEG).contains(&tilt_deg)
}

/// Widest sensor; beyond, a number is a typing error.
pub const MAX_SENSOR_WIDTH_MM: f64 = 500.0;

/// Whether `width_mm` is a sensor width: more than nothing, not absurd. Excludes NaN.
pub fn is_sensor_width_mm(width_mm: f64) -> bool {
    width_mm > 0.0 && width_mm <= MAX_SENSOR_WIDTH_MM
}

/// Range of lenses a camera can have; beyond, a number is a typing error (1e-300 mm is ~180
/// degrees of view). A shot's own lens has a narrower range, kept in the session.
pub const MIN_CAMERA_LENS_MM: f64 = 1.0;
pub const MAX_CAMERA_LENS_MM: f64 = 5000.0;

/// Whether `lens_mm` is a focal length a camera can have. Excludes NaN.
pub fn is_camera_lens_mm(lens_mm: f64) -> bool {
    (MIN_CAMERA_LENS_MM..=MAX_CAMERA_LENS_MM).contains(&lens_mm)
}

/// Widest frame, width to height; real ones stay below 4.
pub const MAX_ASPECT: f64 = 20.0;

/// Whether `aspect` is a frame ratio: more than nothing, not absurd. Excludes NaN.
pub fn is_aspect(aspect: f64) -> bool {
    aspect > 0.0 && aspect <= MAX_ASPECT
}

/// Whether `hold_s` is a pause: a finite time, not negative.
pub fn is_hold_s(hold_s: f64) -> bool {
    hold_s.is_finite() && hold_s >= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CameraMark, Point};

    fn marks(rigs: &[Rig]) -> Vec<CameraMark> {
        rigs.iter()
            .map(|rig| CameraMark {
                at_s: 0.0,
                at: Point::new(0.0, 0.0),
                facing_deg: 0.0,
                height_m: 1.6,
                tilt_deg: 0.0,
                hold_s: 0.0,
                via: Vec::new(),
                curve: Default::default(),
                rig: *rig,
                lens_mm: None,
            })
            .collect()
    }

    /// D-60: a drone may fly up to 120 m, every other rig up to 50 m.
    #[test]
    fn a_drone_flies_higher_than_other_rigs() {
        assert!(is_camera_height_m(120.0, Rig::Drone));
        assert!(!is_camera_height_m(120.1, Rig::Drone));
        assert!(is_camera_height_m(50.0, Rig::Crane));
        assert!(!is_camera_height_m(50.1, Rig::Crane));
        assert!(!is_camera_height_m(-0.1, Rig::Drone));
        assert!(!is_camera_height_m(f64::NAN, Rig::Drone));
    }

    /// The first mark has no leg of its own: it counts with the leg that leaves it.
    #[test]
    fn the_first_mark_takes_the_rig_of_its_leg() {
        let to_drone = marks(&[Rig::Dolly, Rig::Drone]);
        assert_eq!(leg_rig(&to_drone, 0), Rig::Drone);
        assert_eq!(leg_rig(&to_drone, 1), Rig::Drone);

        let from_drone = marks(&[Rig::Drone, Rig::Dolly]);
        assert_eq!(leg_rig(&from_drone, 0), Rig::Dolly);
        assert_eq!(leg_rig(&from_drone, 1), Rig::Dolly);

        let alone = marks(&[Rig::Drone]);
        assert_eq!(leg_rig(&alone, 0), Rig::Drone);
    }

    /// The camera a test starts from must pass the bounds an edit keeps.
    #[test]
    fn the_default_camera_is_within_bounds() {
        let camera = crate::Camera::default();

        assert!(is_camera_lens_mm(camera.lens_mm));
        assert!(is_aspect(camera.aspect));
        assert!(is_sensor_width_mm(camera.sensor.width_mm()));
    }

    /// A new way goes on by the rig of the last, but a tripod does not move.
    #[test]
    fn a_way_goes_on_by_its_rig() {
        assert_eq!(Rig::Tripod.onward(), Rig::Dolly);
        assert_eq!(Rig::Rickshaw.onward(), Rig::Rickshaw);
        assert_eq!(Rig::Drone.onward(), Rig::Drone);
    }
}
