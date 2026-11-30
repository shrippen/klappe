//! The marks of a plan after an edit are ones a template file takes (audit 22, finding 3).

use klappe_model::{is_camera_mark_no_height, is_figure_mark, FloorPlan, Point};

use super::bad_mark;
use crate::error::ServiceError;
use crate::field::Field;

/// Refuses a plan `after` an edit that holds a mark outside the bounds of `klappe_model`, a
/// far place (a drag to 5000 m) or a number that is no number. A camera's height is `check_rig_heights`'s: it counts
/// with the rig, and an old violation moves along the list. A mark `before` held already, a
/// project saved with an old violation, stays: it must load and remain editable (D-60).
pub(crate) fn check_mark_bounds(before: &FloorPlan, after: &FloorPlan) -> Result<(), ServiceError> {
    for track in &after.figures {
        let known = before
            .figures
            .iter()
            .find(|t| t.character == track.character);
        let new = track
            .marks
            .iter()
            .find(|m| !is_figure_mark(m) && !known.is_some_and(|t| t.marks.contains(m)));
        if let Some(mark) = new {
            return Err(far(mark.at));
        }
    }

    for camera in &after.cameras {
        let known = before.camera(&camera.id);

        for mark in &camera.marks {
            let held = known.is_some_and(|c| c.marks.contains(mark));
            if !is_camera_mark_no_height(mark) && !held {
                return Err(far(mark.at));
            }
        }
    }

    Ok(())
}

fn far(at: Point) -> ServiceError {
    bad_mark(Field::Point, &format!("{}, {}", at.x_m, at.y_m))
}
