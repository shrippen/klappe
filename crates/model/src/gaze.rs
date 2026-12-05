use serde::{Deserialize, Serialize};

use crate::geometry::Point;

/// Where a figure looks from `at_s` on, until its next gaze (D-64). The body turns to it,
/// also while walking. Before the first gaze the first one holds, after the last the last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gaze {
    pub at_s: f64,
    pub target: GazeTarget,
    /// Klappe set it when a mark was turned: it belongs to the mark at the same time, moves
    /// with it, and the way after it is derived (`Way`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub turned: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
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
            turned: self.turned,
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

    #[test]
    fn a_turned_gaze_is_written_only_when_it_is_one() {
        let gaze = |turned| Gaze {
            at_s: 1.0,
            target: GazeTarget::Way,
            turned,
        };
        let read: Gaze = serde_json::from_str(r#"{"at_s":1.0,"target":{"kind":"way"}}"#).unwrap();

        assert_eq!(read, gaze(false));
        assert!(!serde_json::to_string(&gaze(false))
            .unwrap()
            .contains("turned"));
        assert!(serde_json::to_string(&gaze(true))
            .unwrap()
            .contains(r#""turned":true"#));
    }
}
