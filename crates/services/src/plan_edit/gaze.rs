//! A figure's gaze (D-64) as the turn of a mark sets it: the grip and the tool turn a mark,
//! and the figure then looks that way at the mark's time.

use klappe_model::{FigureTrack, FloorPlan, Gaze, GazeTarget, Point, SetPlan};
use klappe_stellprobe::{figure_placed, gaze_target_at};

use super::Scope;
use crate::error::ServiceError;

/// How far ahead of a turned mark the gaze's point lies, in metres.
const AHEAD_M: f64 = 2.0;

/// How long after a turned mark's arrival its turn is still shown before the figure turns back
/// to its way: the switch of `klappe_stellprobe`'s gaze (`SWITCH_S`), so the turn is seen at the
/// mark's own time.
const SHOWN_S: f64 = 0.5;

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

/// Makes the figure look `facing_deg` at its mark `index`: a gaze on a free point `AHEAD_M` in
/// front of the mark, at the time the mark owns (`own_time_s`), in place of the one there. A
/// figure without a gaze first gets `Way` before and after (`way_around`), so the turn neither
/// reaches before the mark nor holds after it.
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
    let turned = Gaze {
        at_s: own_time_s(track, index),
        target: GazeTarget::Point {
            at: ahead(mark.at, facing_deg),
        },
    };

    if track.gaze.is_empty() {
        track.gaze = way_around(track, index);
    }
    put(&mut track.gaze, turned);

    Ok(())
}

/// The point `AHEAD_M` from `at`, towards `facing_deg`.
fn ahead(at: Point, facing_deg: f64) -> Point {
    let (sin, cos) = facing_deg.to_radians().sin_cos();

    Point::new(at.x_m + AHEAD_M * cos, at.y_m + AHEAD_M * sin)
}

/// The time a mark's gaze has: when the figure leaves the mark before it (it then turns to
/// this mark on the way), for the first mark its own time.
fn own_time_s(track: &FigureTrack, index: usize) -> f64 {
    let Some(before) = index.checked_sub(1).and_then(|i| track.marks.get(i)) else {
        return track.marks[index].at_s;
    };

    (before.at_s + before.hold_s).min(track.marks[index].at_s)
}

/// The gazes that keep a figure looking where it goes everywhere but at its mark `index`: `Way`
/// from the first mark (unless that is the one turned) and after `index`, once the turn has been
/// shown (`SHOWN_S`, or the pause if longer) but no later than the arrival at the next mark.
fn way_around(track: &FigureTrack, index: usize) -> Vec<Gaze> {
    let mut gazes = Vec::new();
    let way = |at_s| Gaze {
        at_s,
        target: GazeTarget::Way,
    };

    if index > 0 {
        gazes.push(way(track.marks[0].at_s));
    }
    if index + 1 < track.marks.len() {
        let mark = &track.marks[index];
        let shown_s = (mark.at_s + mark.hold_s).max(mark.at_s + SHOWN_S);

        put(&mut gazes, way(shown_s.min(track.marks[index + 1].at_s)));
    }

    gazes
}

/// Puts `gaze` in its place by time, replacing one within `SAME_TIME_S`.
fn put(gazes: &mut Vec<Gaze>, gaze: Gaze) {
    gazes.retain(|g| (g.at_s - gaze.at_s).abs() > SAME_TIME_S);
    let before = gazes.partition_point(|g| g.at_s < gaze.at_s);
    gazes.insert(before, gaze);
}

/// Before the element `removed` leaves the plan (or the set): each gaze of a figure at it
/// becomes a free point where it stood at that gaze's time; with no such place the gaze goes.
pub(super) fn free_gazes(plan: &mut FloorPlan, set: &SetPlan, removed: &GazeTarget) {
    let freed: Vec<Vec<Gaze>> = plan
        .figures
        .iter()
        .map(|track| {
            let freed = |g: &Gaze| {
                if g.target != *removed {
                    return Some(g.clone());
                }

                gaze_target_at(set, plan, removed, g.at_s).map(|at| Gaze {
                    at_s: g.at_s,
                    target: GazeTarget::Point { at },
                })
            };

            track.gaze.iter().filter_map(freed).collect()
        })
        .collect();

    for (track, gaze) in plan.figures.iter_mut().zip(freed) {
        track.gaze = gaze;
    }
}

#[cfg(test)]
mod tests;
