use serde::{Deserialize, Serialize};

use crate::geometry::Point;

/// Where a figure looks from `at_s` on, until its next gaze (D-64). The body turns to it,
/// also while walking. Before the first gaze the first one holds, after the last the last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gaze {
    pub at_s: f64,
    pub target: GazeTarget,
}

/// What a figure looks at: a point of the plan, an element it follows as that moves, or its
/// own way.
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
    /// Where the figure goes: it faces as it does without a gaze.
    Way,
}

impl Gaze {
    /// The gaze with a free point put through `f`; an element target stays.
    fn map_points(&self, f: impl Fn(Point) -> Point) -> Gaze {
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
        assert_eq!(figure, GazeTarget::Figure { id: "ilva".into() });
        assert_eq!(
            serde_json::from_str::<GazeTarget>(r#"{"kind":"way"}"#).unwrap(),
            GazeTarget::Way
        );
    }

    /// A gaze saved by stage 1 of D-64 still loads; its `turned` is dropped.
    #[test]
    fn an_old_turned_field_is_passed_over() {
        let gaze: Gaze =
            serde_json::from_str(r#"{"at_s":1.0,"target":{"kind":"way"},"turned":true}"#).unwrap();

        assert_eq!(gaze.target, GazeTarget::Way);
        assert!(!serde_json::to_string(&gaze).unwrap().contains("turned"));
    }
}
