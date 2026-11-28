//! The length of each wall as a caption beside it (D-48), for the mode in which the room is built.

use klappe_model::{Point, SetPlan};

use super::plates::{anchor_for, measure_chars, plate_size_m};
use super::{Item, Lengths, Role, Shape, FULL_OPACITY};

const CM_PER_M: f64 = 100.0;

/// The caption of every wall that has a length, centred beside the wall's middle on the side
/// that faces up the plan, clear of the wall and its thickness.
///
/// ```text
///        ┌────────┐
///        │ 6,61 m │   the box lies beside the wall, not on it
///        └────────┘
///   ═════════════════════════
/// ```
pub(super) fn length_items(set: &SetPlan, lengths: Lengths, items: &mut Vec<Item>) {
    if lengths == Lengths::Hidden {
        return;
    }

    for wall in &set.walls {
        let length_m = wall.length_m();
        if length_m == 0.0 {
            continue;
        }

        let cm = (length_m * CM_PER_M).round() as u32;
        let chars = measure_chars(Some(cm));
        let (width_m, height_m) = plate_size_m(chars, 1);

        // The wall's normal, turned to face up the plan (a vertical wall: to the right).
        let (dx, dy) = (
            (wall.to.x_m - wall.from.x_m) / length_m,
            (wall.to.y_m - wall.from.y_m) / length_m,
        );
        let (mut nx, mut ny) = (-dy, dx);
        if ny > 0.0 || (ny == 0.0 && nx < 0.0) {
            (nx, ny) = (-nx, -ny);
        }

        // How far the box reaches along the normal, so a steep wall clears the text's width.
        let reach_m = wall.thickness_m / 2.0 + (nx.abs() * width_m + ny.abs() * height_m) / 2.0;
        let middle = wall.from.lerp(wall.to, 0.5);
        let centre = Point::new(middle.x_m + nx * reach_m, middle.y_m + ny * reach_m);

        items.push(Item {
            role: Role::WallLength { cm },
            shape: Shape::Circle {
                center: anchor_for(centre, chars),
                radius_m: 0.0,
            },
            label: None,
            source: None,
            opacity: FULL_OPACITY,
        });
    }
}
