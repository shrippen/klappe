//! The length of each wall as a caption beside it (D-48), for the mode in which the room is built.

use klappe_model::{Point, SetPlan};

use super::{Item, Lengths, Role, Shape, FULL_OPACITY};

const CM_PER_M: f64 = 100.0;
/// A wall shorter than this shows no length: its caption would be wider than the wall and
/// run into its neighbours'.
const MIN_WALL_M: f64 = 1.5;
/// How far the caption's point lies off the wall's face.
const OFF_FACE_M: f64 = 0.1;

/// The caption of every wall long enough, at its middle on the side that faces up the plan
/// (a vertical wall: right), where the canvas starts the text right of the point.
///
/// ```text
///           6,61 m
///   ═════════●═══════════   the point lies clear of the wall's face
/// ```
pub(super) fn length_items(set: &SetPlan, lengths: Lengths, items: &mut Vec<Item>) {
    if lengths == Lengths::Hidden {
        return;
    }

    for wall in &set.walls {
        let length_m = wall.length_m();
        if length_m < MIN_WALL_M {
            continue;
        }

        // The wall's normal, turned to face up the plan.
        let (dx, dy) = (
            (wall.to.x_m - wall.from.x_m) / length_m,
            (wall.to.y_m - wall.from.y_m) / length_m,
        );
        let (mut nx, mut ny) = (-dy, dx);
        if ny > 0.0 || (ny == 0.0 && nx < 0.0) {
            (nx, ny) = (-nx, -ny);
        }

        let off_m = wall.thickness_m / 2.0 + OFF_FACE_M;
        let middle = wall.from.lerp(wall.to, 0.5);

        items.push(Item {
            role: Role::WallLength {
                cm: (length_m * CM_PER_M).round() as u32,
            },
            shape: Shape::Circle {
                center: Point::new(middle.x_m + nx * off_m, middle.y_m + ny * off_m),
                radius_m: 0.0,
            },
            label: None,
            source: None,
            opacity: FULL_OPACITY,
        });
    }
}
