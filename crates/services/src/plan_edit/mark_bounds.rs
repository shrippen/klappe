//! The marks and gaze of a plan after an edit are ones a template file takes (audit 22, finding 3).

use klappe_model::{
    camera_mark_fault_no_height, figure_mark_fault, gazes_fault, FigureTrack, FloorPlan, MarkFault,
};

use super::bad_mark;
use crate::error::ServiceError;
use crate::field::Field;

/// Refuses a plan `after` an edit in which a figure or a camera holds more marks outside the
/// bounds of `klappe_model` than before: a far place (a drag to 5000 m), a tilt beyond straight
/// down. Counted per track, so a project saved with an old violation stays editable (D-60),
/// and an edit that leaves it alone is no new violation. A camera's height is
/// `check_rig_heights`'s: it counts with the rig.
pub(crate) fn check_mark_bounds(before: &FloorPlan, after: &FloorPlan) -> Result<(), ServiceError> {
    for track in &after.figures {
        let faults = figure_faults(track);
        let known = before
            .figures
            .iter()
            .find(|t| t.character == track.character)
            .map_or_else(Vec::new, figure_faults);

        if faults.len() > known.len() {
            return Err(refused(new_fault(&faults, &known)));
        }
    }

    for camera in &after.cameras {
        let faults: Vec<_> = camera
            .marks
            .iter()
            .filter_map(camera_mark_fault_no_height)
            .collect();
        let known: Vec<_> = before.camera(&camera.id).map_or_else(Vec::new, |c| {
            c.marks
                .iter()
                .filter_map(camera_mark_fault_no_height)
                .collect()
        });

        if faults.len() > known.len() {
            return Err(refused(new_fault(&faults, &known)));
        }
    }

    Ok(())
}

/// What is out of bounds in a figure's marks and its gaze.
fn figure_faults(track: &FigureTrack) -> Vec<MarkFault> {
    let marks = track.marks.iter().filter_map(figure_mark_fault);

    marks.chain(gazes_fault(&track.gaze)).collect()
}

/// The first of `faults` that was not there before, so the refusal does not name an old one;
/// else the first (the same fault twice).
fn new_fault(faults: &[MarkFault], known: &[MarkFault]) -> MarkFault {
    let new = faults.iter().find(|f| !known.contains(f));

    *new.unwrap_or(&faults[0])
}

/// The error that names the part of the mark that fails.
pub(crate) fn refused(fault: MarkFault) -> ServiceError {
    let value = match fault {
        MarkFault::Place(at) => format!("{}, {}", at.x_m, at.y_m),
        _ => String::new(),
    };
    let field = match fault {
        MarkFault::Place(_) => Field::Point,
        MarkFault::Time => Field::SceneTime,
        MarkFault::Facing => Field::Angle,
        MarkFault::Hold => Field::HoldS,
        MarkFault::Tilt => Field::Tilt,
        MarkFault::Height => Field::Height,
        MarkFault::Lens => Field::Lens,
    };

    bad_mark(field, &value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mark's time is in seconds of the scene, not the time of day (`Field::Time`).
    #[test]
    fn a_bad_time_is_the_scenes_not_the_days() {
        let refused = refused(MarkFault::Time);

        let ServiceError::BadValue { field, .. } = refused else {
            unreachable!("{refused:?}");
        };
        assert_eq!(field.name(), "scene time");
    }
}
