//! Walls and rooms typed by their size (LH-95, LH-96): the corners are worked out here, so a
//! surface hands over only the points of the gesture and the text.

use crate::error::ServiceError;
use crate::field::Field;
use crate::number::{read_number, Range, Unit};
use crate::plan_edit::PlanEdit;
use klappe_model::Point;

/// The edit a typed value makes. `None` while there is nothing to build, `Some(Err)` for a
/// value that is not a length.
pub type TypedEdit = Option<Result<PlanEdit, ServiceError>>;

/// Between the width and the depth of a typed room.
const ROOM_SIZE_SEPARATOR: char = ';';

/// A length in metres as typed, more than zero.
fn read_length(field: Field, text: &str) -> Result<f64, ServiceError> {
    read_number(field, text, Unit::Metre, Range::Positive)
}

/// A wall typed by its length (LH-95): from `from` toward the pointer at `toward`, `text`
/// metres long (comma or point). `None` while the pointer stands on the start: no direction.
pub fn wall_of_length(from: Point, toward: Point, text: &str) -> TypedEdit {
    if from == toward {
        return None;
    }

    let (dx_m, dy_m) = (toward.x_m - from.x_m, toward.y_m - from.y_m);
    let reach_m = dx_m.hypot(dy_m);
    let typed = read_length(Field::Distance, text);

    Some(typed.map(|length_m| PlanEdit::AddWall {
        from,
        to: Point::new(
            from.x_m + dx_m / reach_m * length_m,
            from.y_m + dy_m / reach_m * length_m,
        ),
    }))
}

/// A room typed by its size (LH-96): `text` is `width;depth` in metres (comma or point). The
/// room spans from `from` toward the pointer at `toward`, the width along x and the depth
/// along y, each to the side the pointer is on. `None` while the pointer stands on the start.
pub fn room_of_size(from: Point, toward: Point, text: &str) -> TypedEdit {
    if from == toward {
        return None;
    }

    let sides = text.split_once(ROOM_SIZE_SEPARATOR);
    let Some((width, depth)) = sides else {
        return Some(Err(ServiceError::BadValue {
            field: Field::Distance,
            value: text.to_owned(),
        }));
    };
    let sizes = read_length(Field::Distance, width)
        .and_then(|w| Ok((w, read_length(Field::Distance, depth)?)));

    // A pointer straight above or below the start still builds to the right, or down.
    let side = |pointer_m: f64, start_m: f64| if pointer_m < start_m { -1.0 } else { 1.0 };
    let (x_side, y_side) = (side(toward.x_m, from.x_m), side(toward.y_m, from.y_m));

    Some(sizes.map(|(width_m, depth_m)| PlanEdit::AddRoom {
        from,
        to: Point::new(from.x_m + x_side * width_m, from.y_m + y_side * depth_m),
    }))
}
