//! The shot list: rows, frames and the choices of a shot.

use klappe_stellprobe::SetupChoice;
use serde::Serialize;

/// The frame a shot shows when its camera is gone (16:9).
pub const FALLBACK_ASPECT: f64 = 16.0 / 9.0;

/// One row of the shot list (LH-71, LH-72).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShotRow {
    pub id: String,
    pub number: String,
    /// A version of another shot: it has the camera of its base (LH-76).
    pub is_version: bool,
    pub camera: String,
    /// The camera's colour as a Kante label name (LH-111), empty if the camera is gone.
    pub camera_color: String,
    /// The short name next to the number (LH-110); empty for none.
    pub short_name: String,
    /// The storyboard picture, a file of the project folder (LH-74); empty for none.
    pub image: String,
    pub camera_label: String,
    /// Width to height of the camera's frame (LH-38); `FALLBACK_ASPECT` if the camera is gone.
    pub aspect: f64,
    /// Character id of the figure the shot's camera follows (LH-37), else empty.
    pub follows: String,
    /// Model name, e.g. `close-up`; the surface translates it.
    pub size: String,
    /// Model name, e.g. `birds-eye`; the surface translates it.
    pub angle: String,
    pub movement: String,
    /// What the camera's marks do during a shot without a movement of its own (LH-33): a
    /// model name like `crane`; empty when the shot has a movement or the camera is static.
    pub movement_hint: String,
    /// The shot's lens, the smallest of a zoom (`shot_lens`).
    pub lens_mm: f64,
    /// The largest lens when it differs: a zoom; `None` for one lens.
    pub lens_to_mm: Option<f64>,
    /// The camera's marks give the lens: the shot's own field is not in use.
    pub lens_from_marks: bool,
    /// Only the shot's own lens; `None` follows the camera.
    pub own_lens_mm: Option<f64>,
    pub from_s: f64,
    pub to_s: f64,
    pub description: String,
    pub props: String,
    pub gear: String,
    pub crew: String,
    pub note: String,
    /// What the shot's VFX is (LH-124); empty for none.
    pub vfx_effect: String,
    /// Ids of the checklist points the shot needs, and of those that are done.
    pub vfx_needs: Vec<String>,
    pub vfx_done: Vec<String>,
    /// The camera is on the other side of the axis than that of another shot (LH-41).
    pub axis_jump: bool,
    /// Numbers of those shots, comma separated; empty without a jump.
    pub axis_against: String,
    /// The camera setup (1-based): same camera, place and lens (LH-72).
    pub setup: usize,
    /// The rig that carries the camera over a changed place in the shot, e.g. `crane`; empty
    /// when the camera stays (D-49).
    pub rig: String,
    /// The figures in the camera's frame at the start of the shot (D-49).
    pub figures: Vec<ShotFigure>,
    /// Id of the shot this one is shot together with, chosen by hand (LH-77); empty is computed.
    pub setup_of: String,
    /// `setup_of` names no usable shot (gone, or assigned by hand itself): computed instead.
    pub setup_lost: bool,
}

/// A figure in a shot's frame: its name and its colour as a Kante label name.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShotFigure {
    pub name: String,
    pub color: String,
}

/// A setup a shot can be assigned to (`Session::setup_options`, LH-77); `first_id` is what the
/// shot then names.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SetupOption {
    pub setup: usize,
    pub first_id: String,
    pub first_number: String,
    pub camera_label: String,
    pub lens_mm: f64,
}

impl From<SetupChoice> for SetupOption {
    fn from(c: SetupChoice) -> Self {
        SetupOption {
            setup: c.setup,
            first_id: c.first_id,
            first_number: c.first_number,
            camera_label: c.camera_label,
            lens_mm: c.lens_mm,
        }
    }
}

/// The two characters the 180° axis runs between (LH-40).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AxisChoice {
    /// Character ids.
    pub a: String,
    pub b: String,
    /// Chosen for the plan; otherwise the first two figures.
    pub own: bool,
}
