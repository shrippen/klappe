use serde::{Deserialize, Serialize};

use crate::geometry::Point;

/// Where a figure looks from `at_s` on, until its next gaze (D-64). The body turns to it,
/// also while walking. Before the first gaze the first one holds, after the last the last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gaze {
    pub at_s: f64,
    pub target: GazeTarget,
}

/// What a figure looks at: a point of the plan, or an element it follows as that moves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum GazeTarget {
    Point {
        at: Point,
    },
    /// A character's figure; in a template, a figure's `slot`.
    Figure {
        id: String,
    },
    Camera {
        id: String,
    },
    /// A set object.
    Object {
        id: String,
    },
}

impl Gaze {
    /// The gaze with a free point put through `f`; an element target stays.
    pub fn map_points(&self, f: impl Fn(Point) -> Point) -> Gaze {
        let target = match &self.target {
            GazeTarget::Point { at } => GazeTarget::Point { at: f(*at) },
            other => other.clone(),
        };

        Gaze {
            at_s: self.at_s,
            target,
        }
    }

    /// The gaze with a free point `by_m` (x, y) further on.
    pub fn shifted(&self, by_m: (f64, f64)) -> Gaze {
        self.map_points(|p| p.shifted(by_m))
    }
}

impl GazeTarget {
    /// The element's id; `None` for a point.
    pub fn element(&self) -> Option<&str> {
        match self {
            GazeTarget::Point { .. } => None,
            GazeTarget::Figure { id } | GazeTarget::Camera { id } | GazeTarget::Object { id } => {
                Some(id)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_reads_with_its_kind() {
        let point: GazeTarget =
            serde_json::from_str(r#"{"kind":"point","at":{"x_m":1.0,"y_m":2.0}}"#).unwrap();
        let figure: GazeTarget = serde_json::from_str(r#"{"kind":"figure","id":"ilva"}"#).unwrap();

        assert_eq!(
            point,
            GazeTarget::Point {
                at: Point::new(1.0, 2.0)
            }
        );
        assert_eq!(figure.element(), Some("ilva"));
    }
}
