//! Which figures a camera sees at the start of a shot (D-49), for the shot list's chips.

use klappe_model::{Camera, FigureTrack, Shot};

use crate::motion::{camera_at, figure_at};
use crate::optics::{horizontal_fov_deg, shot_lens};

/// The characters whose figure stands in the camera's frame at the start of `shot`, in the
/// order of `figures`: the angle between the camera's facing and the way to the figure is at
/// most half the horizontal angle of view. Height and walls are not considered.
///
/// ```text
///        figure (seen)        figure (not seen)
///          •                       •
///           \  fov/2
///    camera ──►──────
/// ```
pub fn seen_at_start<'a>(camera: &Camera, shot: &Shot, figures: &'a [FigureTrack]) -> Vec<&'a str> {
    let Some(eye) = camera_at(camera, shot.from_s) else {
        return Vec::new();
    };
    let half_deg = horizontal_fov_deg(camera.sensor, shot_lens(camera, shot).from_mm) / 2.0;

    figures
        .iter()
        .filter(|track| {
            let Some(place) = figure_at(track, shot.from_s) else {
                return false;
            };
            let (dx_m, dy_m) = (place.at.x_m - eye.at.x_m, place.at.y_m - eye.at.y_m);
            if dx_m == 0.0 && dy_m == 0.0 {
                return false;
            }

            let toward_deg = dy_m.atan2(dx_m).to_degrees();
            let off = (toward_deg - eye.facing_deg).rem_euclid(360.0);

            off.min(360.0 - off) <= half_deg
        })
        .map(|track| track.character.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_model::{CameraMark, Mark, Movement, Point, Sensor, ShotSize};

    fn camera() -> Camera {
        Camera {
            id: "a".into(),
            label: "A".into(),
            sensor: Sensor::Super35,
            lens_mm: 35.0,
            aspect: 2.39,
            marks: vec![CameraMark {
                at_s: 0.0,
                at: Point::new(0.0, 0.0),
                facing_deg: 0.0,
                height_m: 1.6,
                tilt_deg: 0.0,
                hold_s: 0.0,
                via: Vec::new(),
                curve: Default::default(),
                rig: Default::default(),
                lens_mm: None,
            }],
            follows: None,
            color: None,
        }
    }

    fn figure(id: &str, x_m: f64, y_m: f64) -> FigureTrack {
        FigureTrack {
            character: id.into(),
            marks: vec![Mark {
                at_s: 0.0,
                at: Point::new(x_m, y_m),
                facing_deg: 0.0,
                pose: Default::default(),
                hold_s: 0.0,
                via: Vec::new(),
                curve: Default::default(),
                arrival: Default::default(),
                departure: Default::default(),
            }],
        }
    }

    fn shot() -> Shot {
        Shot {
            id: "s".into(),
            number: "1.1".into(),
            camera: "a".into(),
            size: ShotSize::Wide,
            angle: Default::default(),
            movement: Movement::Static,
            lens_mm: None,
            from_s: 0.0,
            to_s: 5.0,
            description: String::new(),
            props: String::new(),
            gear: String::new(),
            crew: String::new(),
            note: String::new(),
            setup_of: None,
            short_name: String::new(),
            image: None,
            version_of: None,
            vfx: Default::default(),
        }
    }

    /// Super 35 with 35 mm sees about 39°: a figure 10° off the axis is in, one at 90° is out,
    /// one behind the camera is out.
    #[test]
    fn a_figure_in_the_cone_is_seen() {
        let figures = [
            figure("ahead", 5.0, 0.0),
            figure("near_edge", 5.0, 0.8),
            figure("side", 0.0, 5.0),
            figure("behind", -5.0, 0.0),
        ];

        assert_eq!(
            seen_at_start(&camera(), &shot(), &figures),
            ["ahead", "near_edge"]
        );
    }

    #[test]
    fn a_camera_without_marks_sees_nothing() {
        let mut cam = camera();
        cam.marks.clear();

        assert!(seen_at_start(&cam, &shot(), &[figure("a", 5.0, 0.0)]).is_empty());
    }
}
