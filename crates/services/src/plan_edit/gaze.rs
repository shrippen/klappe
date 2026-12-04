//! A figure's gaze (D-64) as the turn of a mark sets it: the grip and the tool turn a mark,
//! and the figure then looks that way at the mark's time.

use klappe_model::{Gaze, GazeTarget, Point, SetPlan};
use klappe_stellprobe::figure_placed;

use super::Scope;
use crate::error::ServiceError;

/// How far ahead of a turned mark the gaze's point lies, in metres.
const AHEAD_M: f64 = 2.0;

/// A gaze this near (seconds) to a mark's time is the one the turn replaces.
const SAME_TIME_S: f64 = 0.1;

/// Where the figure of `character` faces at the time of its mark `index`; `None` for a mark
/// the plan lacks.
pub(super) fn mark_facing(scope: &Scope<'_>, character: &str, index: usize) -> Option<f64> {
    let track = scope.plan.figure(character)?;
    let at_s = track.marks.get(index)?.at_s;
    let set = scope.set.as_deref();

    figure_placed(set.unwrap_or(&SetPlan::default()), scope.plan, track, at_s).map(|p| p.facing_deg)
}

/// Makes the figure look `facing_deg` at the time of its mark `index`: a gaze there, on a free
/// point `AHEAD_M` in front of the mark, in place of the one the mark's time has.
pub(super) fn turn_mark(
    scope: &mut Scope<'_>,
    character: &str,
    index: usize,
    facing_deg: f64,
) -> Result<(), ServiceError> {
    let track = scope
        .plan
        .figures
        .iter_mut()
        .find(|f| f.character == character)
        .ok_or(ServiceError::Gone)?;
    let mark = track.marks.get(index).ok_or(ServiceError::Gone)?;
    let (sin, cos) = facing_deg.to_radians().sin_cos();
    let gaze = Gaze {
        at_s: mark.at_s,
        target: GazeTarget::Point {
            at: Point::new(mark.at.x_m + AHEAD_M * cos, mark.at.y_m + AHEAD_M * sin),
        },
    };

    track
        .gaze
        .retain(|g| (g.at_s - gaze.at_s).abs() > SAME_TIME_S);
    let before = track.gaze.partition_point(|g| g.at_s < gaze.at_s);
    track.gaze.insert(before, gaze);

    Ok(())
}
