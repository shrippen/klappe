//! The marks and gaze of a plan after an edit are ones a template file takes (audit 22, finding 3).

use klappe_model::{
    camera_mark_fault_no_height, figure_mark_fault, gaze_fault, FigureTrack, FloorPlan, MarkFault,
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
            .map_or(0, |t| figure_faults(t).len());

        if faults.len() > known {
            return Err(refused(faults[0]));
        }
    }

    for camera in &after.cameras {
        let faults: Vec<_> = camera
            .marks
            .iter()
            .filter_map(camera_mark_fault_no_height)
            .collect();
        let known = before.camera(&camera.id).map_or(0, |c| {
            c.marks
                .iter()
                .filter_map(camera_mark_fault_no_height)
                .count()
        });

        if faults.len() > known {
            return Err(refused(faults[0]));
        }
    }

    Ok(())
}

/// What is out of bounds in a figure's marks and its gaze.
fn figure_faults(track: &FigureTrack) -> Vec<MarkFault> {
    let marks = track.marks.iter().filter_map(figure_mark_fault);

    marks
        .chain(track.gaze.iter().filter_map(gaze_fault))
        .collect()
}

/// The error that names the part of the mark that fails.
pub(crate) fn refused(fault: MarkFault) -> ServiceError {
    let field = match fault {
        MarkFault::Place => Field::Point,
        MarkFault::Time => Field::Time,
        MarkFault::Facing => Field::Angle,
        MarkFault::Hold => Field::HoldS,
        MarkFault::Tilt => Field::Tilt,
        MarkFault::Height => Field::Height,
        MarkFault::Lens => Field::Lens,
    };

    bad_mark(field, "")
}
