//! A figure's gaze (D-64) as the turn of a mark sets it: the grip and the tool turn a mark,
//! and the figure then looks that way at the mark's time.

use klappe_model::{FigureTrack, FloorPlan, Gaze, GazeTarget, Mark, Point, SetPlan};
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
/// it arrives), in place of the one there. The `Way` around it is derived (`settle_ways`).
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
        turned: true,
        at_s: mark.at_s,
        target: GazeTarget::Point {
            at: ahead(mark.at, facing_deg),
        },
    };

    put(&mut track.gaze, turned);

    Ok(())
}

/// The point `AHEAD_M` from `at`, towards `facing_deg`.
fn ahead(at: Point, facing_deg: f64) -> Point {
    let (sin, cos) = facing_deg.to_radians().sin_cos();

    Point::new(at.x_m + AHEAD_M * cos, at.y_m + AHEAD_M * sin)
}

fn way(at_s: f64) -> Gaze {
    Gaze {
        turned: false,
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

/// Takes the turn of the mark `index` (its gaze at its arrival) out of the track's gazes; call
/// before the mark goes.
pub(super) fn drop_turn(track: &mut FigureTrack, index: usize) {
    let Some(mark) = track.marks.get(index) else {
        return;
    };
    let at_s = mark.at_s;

    track
        .gaze
        .retain(|g| !g.turned || (g.at_s - at_s).abs() > SAME_TIME_S);
}

/// A turned gaze (`Gaze::turned`) goes with its mark when an edit moved the mark in the plan:
/// the figures `before` the edit against the plan after it. Only a turn the edit left as it was
/// moves; one the edit set again (a group moved and turned) already has its place.
pub(crate) fn follow_marks(before: &[FigureTrack], plan: &mut FloorPlan) {
    for track in &mut plan.figures {
        let was = before.iter().find(|t| t.character == track.character);
        let Some(was) = was.filter(|t| t.marks.len() == track.marks.len()) else {
            continue;
        };

        for (old, mark) in was.marks.iter().zip(&track.marks) {
            let by_m = (mark.at.x_m - old.at.x_m, mark.at.y_m - old.at.y_m);
            if by_m == (0.0, 0.0) || (mark.at_s - old.at_s).abs() > SAME_TIME_S {
                continue;
            }

            let at_mark = |g: &Gaze| g.turned && (g.at_s - old.at_s).abs() <= SAME_TIME_S;
            let held = was.gaze.iter().filter(|g| at_mark(g));

            for turn in held {
                let now = track.gaze.iter_mut().find(|g| *g == turn);

                if let Some(now) = now {
                    *now = now.shifted(by_m);
                }
            }
        }
    }
}

/// Makes every `Way` gaze of the plan's figures what the marks and the turns say (`settle_ways`).
pub(crate) fn settle_all(plan: &mut FloorPlan) {
    plan.figures.iter_mut().for_each(settle_ways);
}

/// Derives the `Way` gazes ("looks where it goes") of a figure from its marks and its other
/// gazes, which are the turns: every `Way` is dropped and set again. Called after every edit, so
/// no edit has to keep them in place.
///
/// - R1: the first gaze lies after the first mark: `Way` from that mark.
/// - R2: a gaze `g` holds until the figure arrives at the mark after the one it stands at or goes
///   to (`target_mark`, j): `Way` once `g` was shown (`SHOWN_S`) and the figure left j (pause),
///   at the latest on arrival at j + 1. Not when another gaze lies on that way, or when `Way`
///   would replace the turn of j + 1 at its arrival.
///
/// ```text
///  marks     0 ────────── 1 ─────────────── 2
///  turn of 1               ● (10 s)
///  derived   Way(0 s)      └ Way(10.5 s)
///  looks     where it goes │ at the turn │ where it goes
/// ```
fn settle_ways(track: &mut FigureTrack) {
    track.gaze.retain(|g| g.target != GazeTarget::Way);

    let (Some(first), Some(start)) = (track.gaze.first(), track.marks.first()) else {
        return;
    };
    let mut ways = Vec::new();

    if first.turned && first.at_s > start.at_s + SAME_TIME_S {
        ways.push(way(start.at_s));
    }
    ways.extend(
        track
            .gaze
            .iter()
            .filter(|g| g.turned)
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
    let next_turn = gazes
        .iter()
        .any(|o| (o.at_s - next.at_s).abs() <= SAME_TIME_S);
    if on_the_way || (way_s > next.at_s - SAME_TIME_S && next_turn) {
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
                    turned: false,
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
