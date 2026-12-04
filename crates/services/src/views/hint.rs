//! The tooltip over an element of the plan.

use klappe_model::{Dash, DoorSide, FigureColor, Fill, Hinge, OpeningKind};
use serde::Serialize;

/// What a tooltip over an element of the plan says; the surface puts it into words.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Hint {
    Camera {
        label: String,
        /// The lens at the playhead.
        #[serde(rename = "lens")]
        lens_mm: f64,
        /// The camera's own lens.
        #[serde(rename = "ownLens")]
        own_lens_mm: f64,
        #[serde(rename = "sensor")]
        sensor_mm: f64,
        aspect: f64,
        /// Id of the body with this sensor; empty for a custom sensor.
        body: String,
        /// Horizontal angle of view, to a tenth of a degree.
        #[serde(rename = "fov")]
        fov_deg: f64,
        /// How the camera came to its mark at the playhead, e.g. `crane`; empty at the first
        /// mark (LH-33).
        rig: String,
        /// Lens height at the playhead (it runs between marks, LH-33).
        #[serde(rename = "height")]
        height_m: f64,
        /// Numbers of the shots from this camera, comma separated.
        shots: String,
        /// Name of the character the camera follows, else empty.
        follows: String,
        /// The colour its shots are marked in, as a Kante label name (LH-111).
        color: String,
        /// The colour is the camera's own, not the one its place in the plan gives.
        #[serde(rename = "ownColor")]
        own_color: bool,
    },
    Figure {
        name: String,
        index: Option<usize>,
        #[serde(rename = "time")]
        at_s: Option<f64>,
    },
    Mark {
        name: String,
        /// 1-based.
        index: Option<usize>,
        #[serde(rename = "time")]
        at_s: Option<f64>,
        /// `walk` or `appear`; empty for a mark without a figure (LH-26).
        arrival: String,
        /// `stay` or `leave`; empty for a mark without a figure.
        departure: String,
        /// `standing`, `sitting` or `lying`; empty for a mark without a figure (LH-22).
        pose: String,
        /// Name of the figure that carries an object from this mark on; empty for none and
        /// for a figure's mark, and then left out (LH-24).
        #[serde(skip_serializing_if = "String::is_empty")]
        carrier: String,
    },
    /// A bend of a way.
    Bend {
        /// 1-based.
        index: Option<usize>,
    },
    Light {
        label: String,
        /// The lamp kind's file name, e.g. `led-panel`.
        #[serde(rename = "type")]
        light_kind: String,
        #[serde(rename = "facing")]
        facing_deg: f64,
        #[serde(rename = "beam")]
        beam_deg: f64,
        /// Whether the colour temperature can be set (an LED).
        tunable: bool,
        /// Whether the lamp makes light of its own: not a bounce or a flag.
        gives_light: bool,
        #[serde(rename = "temp")]
        temp_k: f64,
        #[serde(rename = "power")]
        power_w: f64,
    },
    Object {
        label: String,
        /// What the object's `kind` is, e.g. `table`.
        library: String,
        #[serde(rename = "width")]
        width_m: f64,
        #[serde(rename = "depth")]
        depth_m: f64,
        #[serde(rename = "height")]
        height_m: Option<f64>,
        /// Where it begins above the floor (LH-90): its own, else what it stands on.
        #[serde(rename = "base")]
        base_m: f64,
        #[serde(rename = "baseDefault")]
        base_default: bool,
        /// Flipped left to right (LH-115).
        mirrored: bool,
    },
    /// A door or window in a wall (LH-10).
    Opening {
        #[serde(rename = "type")]
        opening: OpeningKind,
        #[serde(rename = "width")]
        width_m: f64,
        /// Sill and head above the floor (LH-90): its own, else its kind's.
        #[serde(rename = "sill")]
        sill_m: f64,
        #[serde(rename = "head")]
        head_m: f64,
        #[serde(rename = "sillDefault")]
        sill_default: bool,
        #[serde(rename = "headDefault")]
        head_default: bool,
        /// How a door swings (LH-10); a window shows it too and ignores it.
        side: DoorSide,
        hinge: Hinge,
    },
    /// A wall, for the card that sets its height (LH-90).
    Wall {
        /// Its own height, else the room's.
        #[serde(rename = "height")]
        height_m: f64,
        #[serde(rename = "heightDefault")]
        height_default: bool,
    },
    Note {
        text: String,
        /// Bound to an element, which it follows (LH-118).
        bound: bool,
    },
    /// A photo or sketch (LH-18): the name of its file, and what its card shows.
    Image {
        file: String,
        /// 0.1 to 1.
        opacity: f64,
    },
    /// A drawing, for the card that changes its style (LH-19).
    Drawing {
        color: FigureColor,
        dash: Dash,
        fill: Fill,
        /// Whether the shape has an inside, so a fill means something.
        closed: bool,
    },
}
