use crate::curve::Curve;
use crate::geometry::Point;
use crate::project::FigureColor;
use serde::{Deserialize, Serialize};

/// The lens of a plan's first camera, a moderate wide angle.
pub const DEFAULT_LENS_MM: f64 = 35.0;

/// The frame of a plan's first camera: CinemaScope.
pub const DEFAULT_ASPECT: f64 = 2.39;

/// A camera body with its lens (LH-30 – LH-34).
///
/// The default is for tests; code that makes one names every field, so that a new one is not
/// forgotten.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub id: String,
    /// `A`, `B`, `C`.
    pub label: String,
    pub sensor: Sensor,
    pub lens_mm: f64,
    /// Width to height of the recorded frame, e.g. 2.39 (LH-38).
    pub aspect: f64,
    pub marks: Vec<CameraMark>,
    /// A figure the camera keeps its distance and angle to when that figure is moved (LH-37).
    #[serde(default)]
    pub follows: Option<String>,
    /// The colour the camera's shots are marked in (LH-111); `None` takes the one its place in
    /// the plan gives (`FloorPlan::camera_color`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<FigureColor>,
}

impl Default for Camera {
    /// Not all zeros: a lens and a frame of 0 are none (`limits`).
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            sensor: Sensor::default(),
            lens_mm: DEFAULT_LENS_MM,
            aspect: DEFAULT_ASPECT,
            marks: Vec::new(),
            follows: None,
            color: None,
        }
    }
}

/// Camera position at a moment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraMark {
    pub at_s: f64,
    pub at: Point,
    pub facing_deg: f64,
    /// Lens height above the floor (LH-34).
    pub height_m: f64,
    /// Up from the horizon: positive looks up, negative down, 0 is level (LH-34).
    #[serde(default)]
    pub tilt_deg: f64,
    #[serde(default)]
    pub hold_s: f64,
    /// Bends of the way from the previous mark to this one: the smooth (Catmull-Rom) curve
    /// passes them in order; empty walks straight. Ignored on the first mark (LH-21).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub via: Vec<Point>,
    /// Whether the way through `via` is a smooth curve or straight pieces (LH-108).
    #[serde(default, skip_serializing_if = "crate::curve::is_smooth")]
    pub curve: Curve,
    /// How the camera comes here from the previous mark (LH-33). Ignored on the first mark.
    #[serde(default, skip_serializing_if = "Rig::is_dolly")]
    pub rig: Rig,
    /// The lens at this mark; between two marks with a lens it runs linearly with time (a
    /// zoom). `None` states nothing (LH-33).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lens_mm: Option<f64>,
}

impl CameraMark {
    /// The mark with its place and every bend of its way put through `f`.
    pub fn map_points(&self, f: impl Fn(Point) -> Point) -> CameraMark {
        CameraMark {
            at: f(self.at),
            via: self.via.iter().map(|via| f(*via)).collect(),
            ..self.clone()
        }
    }

    /// The mark with its place and its bends `by_m` (x, y) further on.
    pub fn shifted(&self, by_m: (f64, f64)) -> CameraMark {
        self.map_points(|p| p.shifted(by_m))
    }
}

/// The gear that carries a camera from one mark to the next (LH-33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rig {
    /// Stands still: pans and tilts, its place stays.
    Tripod,
    #[default]
    Dolly,
    /// A dolly on a rail.
    Track,
    /// A rickshaw: rolls freely, without rails.
    Rickshaw,
    Crane,
    Handheld,
    /// Steadicam or gimbal.
    Gimbal,
    /// A drone: flies higher than the other rigs (D-60).
    Drone,
}

impl Rig {
    /// Every rig.
    pub const ALL: [Rig; 8] = [
        Rig::Tripod,
        Rig::Dolly,
        Rig::Track,
        Rig::Rickshaw,
        Rig::Crane,
        Rig::Handheld,
        Rig::Gimbal,
        Rig::Drone,
    ];

    /// The name the file format uses, e.g. `track`; also the end of the text key.
    pub fn name(self) -> &'static str {
        match self {
            Rig::Tripod => "tripod",
            Rig::Dolly => "dolly",
            Rig::Track => "track",
            Rig::Rickshaw => "rickshaw",
            Rig::Crane => "crane",
            Rig::Handheld => "handheld",
            Rig::Gimbal => "gimbal",
            Rig::Drone => "drone",
        }
    }

    /// The rig `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.name() == name)
    }

    /// The rig of a new way that goes on from a way by `self`: the same, but a tripod does not
    /// move, so a dolly.
    pub fn onward(self) -> Rig {
        match self {
            Rig::Tripod => Rig::default(),
            rig => rig,
        }
    }

    fn is_dolly(&self) -> bool {
        *self == Rig::Dolly
    }
}

/// Sensor formats with their active width; the frame's aspect crops the height (LH-32).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sensor {
    /// Super 35, 24.89 mm wide.
    #[default]
    Super35,
    /// Full frame, 36 mm wide.
    FullFrame,
    /// Micro Four Thirds, 17.3 mm wide.
    MicroFourThirds,
    /// Any other sensor, by its width.
    Custom { width_mm: f64 },
}

impl Sensor {
    /// The sensor of this width: a named format when the width is its own, else `Custom`.
    pub fn of_width_mm(width_mm: f64) -> Sensor {
        [Sensor::Super35, Sensor::FullFrame, Sensor::MicroFourThirds]
            .into_iter()
            .find(|sensor| sensor.width_mm() == width_mm)
            .unwrap_or(Sensor::Custom { width_mm })
    }

    pub fn width_mm(self) -> f64 {
        match self {
            Sensor::Super35 => 24.89,
            Sensor::FullFrame => 36.0,
            Sensor::MicroFourThirds => 17.3,
            Sensor::Custom { width_mm } => width_mm,
        }
    }
}
