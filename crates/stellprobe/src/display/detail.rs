//! How much of the plan a display list draws (D-48): the window thins it out by working mode,
//! a printout keeps everything.

use klappe_model::Point;

use super::Shape;

/// What a display list draws besides the plan's own elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detail {
    pub cones: Cones,
    pub aids: Aids,
    pub lengths: Lengths,
}

impl Detail {
    /// Everything of the plan, none of the window's aids: as the exports draw it.
    pub const PRINT: Detail = Detail {
        cones: Cones::Full,
        aids: Aids::Off,
        lengths: Lengths::Hidden,
    };
}

/// What the window adds to read the plan by: each camera's shot tag and numbered marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aids {
    On,
    Off,
}

/// Whether each wall shows its length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lengths {
    Shown,
    Hidden,
}

/// How a view cone (camera) and a beam (lamp) is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cones {
    /// Filled.
    Full,
    /// A thin outline, no fill: the plan below stays readable.
    Outline,
}

/// The shape of a cone with corners `points`: a polygon, or the path around it.
pub(crate) fn cone(mut points: Vec<Point>, cones: Cones) -> Shape {
    if cones == Cones::Full {
        return Shape::Polygon { points };
    }

    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    Shape::Polyline { points }
}
