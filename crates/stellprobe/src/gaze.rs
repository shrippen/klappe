//! Where a figure looks (D-64): its body turns to the gaze target, also while walking.

use klappe_model::{normalize_deg, FigureTrack, FloorPlan, Gaze, GazeTarget, Point, SetPlan};

use crate::motion::{camera_at, figure_at, turn, Placement};
use crate::prop::{object_by, object_plain};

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
    placed(set, plan, track, t_s, Reach::Carriers)
}

/// How far a gaze at a carried object reaches.
#[derive(Clone, Copy, PartialEq)]
enum Reach {
    /// A carrier other than the looker is faced to its own gaze, as `figure_placed` has it; its
    /// gaze then reaches no further.
    Carriers,
    /// A carrier is faced as it walks, so no gaze asks another.
    Plain,
}

fn placed(
    set: &SetPlan,
    plan: &FloorPlan,
    track: &FigureTrack,
    t_s: f64,
    reach: Reach,
) -> Option<Placement> {
    let body = figure_at(track, t_s)?;
    let toward = |gaze: &Gaze| {
        target_by(set, plan, (&track.character, reach), &gaze.target, t_s)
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

/// Where a gaze target is at `t_s`, no gaze asking another (a carried object is where its
/// carrier's walk puts it); `None` when there is no such element or it is not in the scene, and
/// for `Way`, which has no place.
pub fn gaze_target_at(
    set: &SetPlan,
    plan: &FloorPlan,
    target: &GazeTarget,
    t_s: f64,
) -> Option<Point> {
    target_by(set, plan, ("", Reach::Plain), target, t_s)
}

/// Where a gaze target is at `t_s` for the figure `looker`; `None` when there is no such
/// element or it is not in the scene. A figure's place is its own, not looking at anyone. A
/// carried object is where its carrier's walk gives, or, for a carrier other than the looker,
/// where its carrier's gaze does (the looker's own gaze is what is asked, so not again).
fn target_by(
    set: &SetPlan,
    plan: &FloorPlan,
    (looker, reach): (&str, Reach),
    target: &GazeTarget,
    t_s: f64,
) -> Option<Point> {
    match target {
        GazeTarget::Point { at } => Some(*at),
        GazeTarget::Figure { id } => Some(figure_at(plan.figure(id)?, t_s)?.at),
        GazeTarget::Camera { id } => Some(camera_at(plan.camera(id)?, t_s)?.at),
        GazeTarget::Way => None,
        GazeTarget::Object { id } => match plan.object_track(id) {
            Some(track) if reach == Reach::Carriers => {
                let carrier = |figure: &FigureTrack, t_s: f64| {
                    if figure.character == looker {
                        return figure_at(figure, t_s);
                    }

                    placed(set, plan, figure, t_s, Reach::Plain)
                };

                Some(object_by(plan, track, t_s, carrier)?.at)
            }
            Some(track) => Some(object_plain(plan, track, t_s)?.at),
            None => set.objects.iter().find(|o| o.id == *id).map(|o| o.at),
        },
    }
}

#[cfg(test)]
mod tests;
