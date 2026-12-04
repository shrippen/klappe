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
/// front of the mark, at the mark's own time (the figure turns in the last half second before
/// it arrives), in place of the one there. A
/// figure without a gaze first gets `Way` from its first mark (`way_before`), so the turn neither
/// reaches before the mark. Where the turn would hold on the way to the next mark, `Way`
/// follows it (`way_after`).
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
        at_s: mark.at_s,
        target: GazeTarget::Point {
            at: ahead(mark.at, facing_deg),
        },
    };

    if track.gaze.is_empty() && index > 0 {
        track.gaze = vec![way(track.marks[0].at_s)];
    }
    put(&mut track.gaze, turned);
    way_after(track, index);

    Ok(())
}

/// The point `AHEAD_M` from `at`, towards `facing_deg`.
fn ahead(at: Point, facing_deg: f64) -> Point {
    let (sin, cos) = facing_deg.to_radians().sin_cos();

    Point::new(at.x_m + AHEAD_M * cos, at.y_m + AHEAD_M * sin)
}

fn way(at_s: f64) -> Gaze {
    Gaze {
        at_s,
        target: GazeTarget::Way,
    }
}

/// After the turn of mark `index`, `Way`: once the turn has been shown (`SHOWN_S`, or the pause
/// if longer), no later than the arrival at the next mark, unless another gaze lies on the way
/// there. Nothing for the last mark.
fn way_after(track: &mut FigureTrack, index: usize) {
    let (Some(mark), Some(next)) = (track.marks.get(index), track.marks.get(index + 1)) else {
        return;
    };
    let shown_s = (mark.at_s + mark.hold_s).max(mark.at_s + SHOWN_S);
    let way_s = shown_s.min(next.at_s);

    // A gaze at the next mark's arrival is that mark's own turn, not one on the way; `Way`
    // must not replace it.
    let on_the_way =
        |g: &Gaze| g.at_s > mark.at_s + SAME_TIME_S && g.at_s < next.at_s - SAME_TIME_S;
    let next_turn = |g: &Gaze| (g.at_s - next.at_s).abs() <= SAME_TIME_S;
    if track.gaze.iter().any(on_the_way)
        || (way_s > next.at_s - SAME_TIME_S && track.gaze.iter().any(next_turn))
    {
        return;
    }

    put(&mut track.gaze, way(way_s));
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

/// Moves the gazes within `range` (seconds) by `by_s`, and keeps the list in order of time. A
/// moved gaze never lands on or before the gaze before it (the last one before `range` for the
/// first): a `Way` stays `SHOWN_S` behind it, so a turn is shown before the way goes on, a
/// point `SAME_TIME_S`. Nor does one move behind the end of `range`, where the next mark's gaze
/// lies.
fn shift(gazes: &mut [Gaze], range: std::ops::Range<f64>, by_s: f64) {
    let mut before_s = gazes
        .iter()
        .map(|g| g.at_s)
        .filter(|at_s| *at_s < range.start)
        .max_by(f64::total_cmp);

    for gaze in gazes.iter_mut().filter(|g| range.contains(&g.at_s)) {
        let behind_s = match gaze.target {
            GazeTarget::Way => SHOWN_S,
            _ => SAME_TIME_S,
        };
        let floor_s = before_s.map_or(f64::NEG_INFINITY, |at_s| at_s + behind_s);

        gaze.at_s = (gaze.at_s + by_s).max(floor_s).min(range.end);
        before_s = Some(gaze.at_s);
    }
    gazes.sort_by(|a, b| a.at_s.total_cmp(&b.at_s));
}

/// Takes the gaze of the mark `index` (its turn, at its arrival) and the `Way` after it, up to
/// the next mark, out of the track's gazes; call before the mark goes.
pub(super) fn drop_turn(track: &mut FigureTrack, index: usize) {
    let Some(mark) = track.marks.get(index) else {
        return;
    };
    let until_s = track.marks.get(index + 1).map_or(f64::INFINITY, |m| m.at_s);
    let at_s = mark.at_s;

    track.gaze.retain(|g| {
        let own = (g.at_s - at_s).abs() <= SAME_TIME_S;
        let way_after = g.target == GazeTarget::Way && g.at_s > at_s && g.at_s <= until_s;

        !own && !way_after
    });
}

/// A figure with gazes that gets a new last mark: unless a gaze lies after the time it
/// leaves the mark before, it looks where it goes from then on (`Way`), instead of holding the
/// old gaze while it walks. A gaze at that time (the turn of that mark) is not replaced: `Way`
/// then comes once it was shown (`SHOWN_S`), at the latest at the arrival.
pub(super) fn walk_on(track: &mut FigureTrack) {
    let Some(index) = track.marks.len().checked_sub(1).filter(|i| *i > 0) else {
        return;
    };
    let before = &track.marks[index - 1];
    let leaves_s = before.at_s + before.hold_s;

    if track.gaze.is_empty() || track.gaze.iter().any(|g| g.at_s > leaves_s + SAME_TIME_S) {
        return;
    }

    let at_leave = |g: &Gaze| (g.at_s - leaves_s).abs() <= SAME_TIME_S;
    let way_s = match track.gaze.iter().any(at_leave) {
        true => (before.at_s + SHOWN_S).max(leaves_s),
        false => leaves_s,
    };
    let way_s = way_s.min(track.marks[index].at_s);

    put(&mut track.gaze, way(way_s));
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
