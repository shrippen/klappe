//! Where a figure looks (D-64): its body turns to the gaze target, also while walking.

use klappe_model::{normalize_deg, FigureTrack, FloorPlan, Gaze, GazeTarget, Point, SetPlan};

use crate::motion::{camera_at, figure_at, turn, Placement};
use crate::prop::object_plain;

/// The last seconds before a gaze's time in which the figure turns to it; before that it
/// keeps looking at the old target. Two gazes closer than this turn from the earlier one.
const SWITCH_S: f64 = 0.5;

/// A target nearer than this (metres) to the figure is at its place: no direction.
const SAME_PLACE_M: f64 = 1e-9;

/// A figure at `t_s`: its place, facing its gaze. Without a gaze, or while the target is not
/// there (unknown, not in the scene) or at its own place, it faces as `figure_at` says.
///
/// ```text
///  gaze 1               switch (SWITCH_S)    gaze 2
///  |────── old target ───|░░░░ turns ░░░░░░░|──── new target
///                        at_s(2) - SWITCH_S   at_s(2)
/// ```
pub fn figure_placed(
    set: &SetPlan,
    plan: &FloorPlan,
    track: &FigureTrack,
    t_s: f64,
) -> Option<Placement> {
    let body = figure_at(track, t_s)?;
    let toward = |gaze: &Gaze| {
        gaze_target_at(set, plan, &gaze.target, t_s)
            .filter(|at| body.at.distance_m(*at) > SAME_PLACE_M)
            .map_or(body.facing_deg, |at| normalize_deg(body.at.bearing_deg(at)))
    };

    let Some(first) = track.gaze.first() else {
        return Some(body);
    };
    let Some(index) = track.gaze.iter().rposition(|g| g.at_s <= t_s) else {
        return Some(Placement {
            facing_deg: toward(first),
            ..body
        });
    };

    let (now, next) = (&track.gaze[index], track.gaze.get(index + 1));
    let facing_deg = match next {
        Some(next) if t_s > (next.at_s - SWITCH_S).max(now.at_s) => {
            let from_s = (next.at_s - SWITCH_S).max(now.at_s);

            turn(
                toward(now),
                toward(next),
                (t_s - from_s) / (next.at_s - from_s),
            )
        }
        _ => toward(now),
    };

    Some(Placement { facing_deg, ..body })
}

/// Where a gaze target is at `t_s`; `None` when there is no such element or it is not in
/// the scene. A figure's place is its own, not looking at anyone, and a carried object's the
/// one its carrier's walk gives, so no gaze asks another.
pub fn gaze_target_at(
    set: &SetPlan,
    plan: &FloorPlan,
    target: &GazeTarget,
    t_s: f64,
) -> Option<Point> {
    match target {
        GazeTarget::Point { at } => Some(*at),
        GazeTarget::Figure { id } => Some(figure_at(plan.figure(id)?, t_s)?.at),
        GazeTarget::Camera { id } => Some(camera_at(plan.camera(id)?, t_s)?.at),
        GazeTarget::Object { id } => match plan.object_track(id) {
            Some(track) => Some(object_plain(plan, track, t_s)?.at),
            None => set.objects.iter().find(|o| o.id == *id).map(|o| o.at),
        },
    }
}

#[cfg(test)]
mod tests;
