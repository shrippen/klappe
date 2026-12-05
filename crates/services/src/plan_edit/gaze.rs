//! A figure's gaze (D-64): set at the playhead (the cross of a selected figure, dragged in the
//! plan); the `Way` around the gazes is derived after every edit.

use klappe_model::{FigureTrack, FloorPlan, Gaze, GazeTarget, Mark, SetPlan, FULL_TURN_DEG};
use klappe_stellprobe::{figure_placed, gaze_target_at};

use super::moving::turn_followers;
use super::{normalize_deg, Scope};
use crate::error::ServiceError;

/// How long after a gaze the figure still shows it before it turns back to its way: the switch
/// of `klappe_stellprobe`'s gaze (`SWITCH_S`), so the gaze is seen at its own time.
const SHOWN_S: f64 = 0.5;

/// Two facings this close (degrees) are the same: a gaze on the same line turns nothing.
const SAME_FACING_DEG: f64 = 1e-6;

/// A gaze this near (seconds) to another is the one it replaces.
const SAME_TIME_S: f64 = 0.1;

/// Makes the figure of `character` look at `target` from the playhead on, in place of a gaze
/// within `SAME_TIME_S` of the playhead (D-64).
pub(super) fn set_gaze(
    scope: &mut Scope<'_>,
    character: &str,
    target: &GazeTarget,
) -> Result<(), ServiceError> {
    if let Some(missing) = unknown(scope, character, target) {
        return Err(ServiceError::NoElement(missing));
    }

    let at_s = scope.time_s;
    let before = scope.plan.clone();
    let track = scope
        .plan
        .figures
        .iter_mut()
        .find(|f| f.character == character)
        .ok_or(ServiceError::Gone)?;

    put(
        &mut track.gaze,
        Gaze {
            at_s,
            target: target.clone(),
        },
    );
    settle_ways(track);
    // The mark it stands at or goes to; after the last one it stays there to the end.
    let last = track.marks.len().saturating_sub(1);
    let index = target_mark(&track.marks, at_s).min(last);
    let Some(mark) = track.marks.get(index) else {
        return Ok(());
    };
    let window = match index == last {
        true => mark.at_s..=f64::INFINITY,
        false => mark.at_s..=mark.at_s + mark.hold_s,
    };
    let centre = mark.at;

    // The cameras that follow the figure turn with it about its mark (LH-37); the one it looks
    // into stays, or the look would carry it away.
    let looked_at = match target {
        GazeTarget::Camera { id } => Some(id.as_str()),
        _ => None,
    };
    let set = scope.set.as_deref().cloned().unwrap_or_default();
    let after = scope.plan.clone();

    // How far the gaze turned the figure at a camera mark's time: nothing before the gaze; from
    // the gaze on, which it faces fully (its body turns in the half second before). A later gaze
    // keeps its own turn.
    let turn_at = |t_s: f64| {
        if t_s < at_s - SAME_TIME_S {
            return 0.0;
        }
        let t_s = t_s.max(at_s);
        let facing = |plan: &FloorPlan| facing_at(&set, plan, character, t_s);

        let (Some(was), Some(now)) = (facing(&before), facing(&after)) else {
            return 0.0;
        };
        // A turn of a rounding error is none: it would move a locked camera by nothing.
        let deg = normalize_deg(now - was);
        match deg.min(FULL_TURN_DEG - deg) < SAME_FACING_DEG {
            true => 0.0,
            false => deg,
        }
    };
    turn_followers(
        scope.plan,
        (character, looked_at),
        (centre, window, &turn_at),
    );

    Ok(())
}

/// Where the figure of `character` faces at `t_s` in `plan`.
fn facing_at(set: &SetPlan, plan: &FloorPlan, character: &str, t_s: f64) -> Option<f64> {
    let track = plan.figure(character)?;

    figure_placed(set, plan, track, t_s).map(|p| p.facing_deg)
}

/// The id of what `target` names when the figure of `character` cannot look at it: itself, an
/// element the plan or its set lacks, or `way` (derived, never set).
fn unknown(scope: &Scope<'_>, character: &str, target: &GazeTarget) -> Option<String> {
    let plan = &*scope.plan;
    let known = match target {
        GazeTarget::Point { .. } => true,
        GazeTarget::Figure { id } => id != character && plan.figure(id).is_some(),
        GazeTarget::Camera { id } => plan.cameras.iter().any(|c| c.id == *id),
        GazeTarget::Object { id } => scope
            .set
            .as_deref()
            .is_some_and(|set| set.objects.iter().any(|o| o.id == *id)),
        GazeTarget::Way => return Some("way".into()),
    };
    let id = match target {
        GazeTarget::Figure { id } | GazeTarget::Camera { id } | GazeTarget::Object { id } => id,
        _ => return None,
    };

    (!known).then(|| id.clone())
}

fn way(at_s: f64) -> Gaze {
    Gaze {
        at_s,
        target: GazeTarget::Way,
    }
}

/// Moves the gazes that lie after the arrival of a mark (`arrival_s`, as it was) by `by_s`: the
/// marks after it moved, and the gazes of its pause and of the marks behind go with them.
pub(super) fn shift_after(gazes: &mut [Gaze], arrival_s: f64, by_s: f64) {
    shift(gazes, arrival_s + SAME_TIME_S..f64::INFINITY, by_s);
}

/// Moves the gazes at and after the arrival of a mark (`arrival_s`, as it was) by `by_s`: the
/// mark itself moved with the ones behind it.
pub(super) fn shift_from(gazes: &mut [Gaze], arrival_s: f64, by_s: f64) {
    shift(gazes, arrival_s - SAME_TIME_S..f64::INFINITY, by_s);
}

/// Moves the gazes of one mark by `by_s`: from its arrival (`arrival_s`, as it was) up to the
/// arrival of the next one, if there is one.
pub(crate) fn shift_between(
    gazes: &mut [Gaze],
    (arrival_s, next_s): (f64, Option<f64>),
    by_s: f64,
) {
    let until_s = next_s.map_or(f64::INFINITY, |s| s - SAME_TIME_S);

    shift(gazes, arrival_s - SAME_TIME_S..until_s, by_s);
}

/// Moves the gazes within `range` (seconds) by `by_s` and keeps the list in order of time. `Way`
/// gazes stay: they are derived again (`settle_ways`). A moved gaze never lands on or before the
/// one before it (the last one before `range` for the first) and stays below the end of `range`,
/// where the next mark's gaze lies, each by `SAME_TIME_S`.
fn shift(gazes: &mut [Gaze], range: std::ops::Range<f64>, by_s: f64) {
    let moved = |g: &Gaze| g.target != GazeTarget::Way && range.contains(&g.at_s);
    let mut before_s = gazes
        .iter()
        .filter(|g| g.target != GazeTarget::Way && g.at_s < range.start)
        .map(|g| g.at_s)
        .max_by(f64::total_cmp);

    for gaze in gazes.iter_mut().filter(|g| moved(g)) {
        let floor_s = before_s.map_or(f64::NEG_INFINITY, |at_s| at_s + SAME_TIME_S);

        gaze.at_s = (gaze.at_s + by_s).max(floor_s).min(range.end - SAME_TIME_S);
        before_s = Some(gaze.at_s);
    }
    gazes.sort_by(|a, b| a.at_s.total_cmp(&b.at_s));
}

/// Makes every `Way` gaze of the plan's figures what the marks and the other gazes say (`settle_ways`).
pub(crate) fn settle_all(plan: &mut FloorPlan) {
    plan.figures.iter_mut().for_each(settle_ways);
}

/// Derives the `Way` gazes ("looks where it goes") of a figure from its marks and its other
/// gazes: every `Way` is dropped and set again. Called after every edit, so
/// no edit has to keep them in place.
///
/// - R1: the first gaze lies after the first mark: `Way` from that mark.
/// - R2: a gaze `g` holds until the figure arrives at the mark after the one it stands at or goes
///   to (`target_mark`, j): `Way` once `g` was shown (`SHOWN_S`) and the figure left j (pause),
///   at the latest on arrival at j + 1. Not when another gaze lies on that way, or when `Way`
///   would replace a gaze at the arrival at j + 1.
///
/// ```text
///  marks     0 ────────── 1 ─────────────── 2
///  gaze at 1               ● (10 s)
///  derived   Way(0 s)      └ Way(10.5 s)
///  looks     where it goes │ at the gaze │ where it goes
/// ```
fn settle_ways(track: &mut FigureTrack) {
    track.gaze.retain(|g| g.target != GazeTarget::Way);

    let (Some(first), Some(start)) = (track.gaze.first(), track.marks.first()) else {
        return;
    };
    let mut ways = Vec::new();

    if first.at_s > start.at_s + SAME_TIME_S {
        ways.push(way(start.at_s));
    }
    ways.extend(
        track
            .gaze
            .iter()
            .filter_map(|g| way_after(&track.marks, &track.gaze, g))
            .map(way),
    );

    track.gaze.extend(ways);
    track.gaze.sort_by(|a, b| a.at_s.total_cmp(&b.at_s));
}

/// R2 of `settle_ways`: when the `Way` after the gaze `g` comes, if it does.
fn way_after(marks: &[Mark], gazes: &[Gaze], g: &Gaze) -> Option<f64> {
    let j = target_mark(marks, g.at_s);
    let (mark, next) = (marks.get(j)?, marks.get(j + 1)?);
    let way_s = (mark.at_s + mark.hold_s)
        .max(g.at_s + SHOWN_S)
        .min(next.at_s);

    let on_the_way = gazes
        .iter()
        .any(|o| o.at_s > g.at_s && o.at_s < next.at_s - SAME_TIME_S);
    let next_gaze = gazes
        .iter()
        .any(|o| (o.at_s - next.at_s).abs() <= SAME_TIME_S);
    if on_the_way || (way_s > next.at_s - SAME_TIME_S && next_gaze) {
        return None;
    }

    Some(way_s)
}

/// The mark a figure stands at, or goes to, at `t_s`: the last that has begun, unless it is left
/// by then (the pause is over; without a pause, any time after arrival), then the next one. A
/// time before the first mark: the first.
fn target_mark(marks: &[Mark], t_s: f64) -> usize {
    let Some(k) = marks.iter().rposition(|m| m.at_s <= t_s + SAME_TIME_S) else {
        return 0;
    };
    let mark = &marks[k];
    let left = match mark.hold_s > SAME_TIME_S {
        true => t_s >= mark.at_s + mark.hold_s - SAME_TIME_S,
        false => t_s > mark.at_s + SAME_TIME_S,
    };

    k + usize::from(left)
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
mod settle_tests;
#[cfg(test)]
mod tests;
