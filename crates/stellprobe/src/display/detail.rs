//! How much of the plan a display list draws (D-48): the window thins it out by working mode,
//! a printout keeps everything.

use klappe_model::Point;

use super::Shape;

/// What a display list draws besides the plan's own elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detail {
    pub cones: Cones,
}

impl Detail {
    /// Everything, as the exports draw it.
    pub const PRINT: Detail = Detail { cones: Cones::Full };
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
