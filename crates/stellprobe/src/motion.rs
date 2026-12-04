use klappe_model::{
    Arrival, Camera, CameraMark, Curve, Departure, FigureTrack, Mark, ObjectMark, ObjectTrack,
    Point,
};

mod heading;
mod presence;

pub use presence::figure_opacity_at;

/// Where something is and where it faces at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub at: Point,
    pub facing_deg: f64,
}

/// Steps each piece of a curve (between two points it passes) is measured in, to walk it at an
/// even pace.
const ARC_STEPS: usize = 64;

/// Straight pieces each piece of a curve is drawn with.
const CURVE_SEGMENTS: usize = 24;

/// The common part of figure and camera marks: arrive at `at_s`, stay `hold_s`, then walk on.
#[derive(Debug, Clone, Copy)]
struct Key<'a> {
    at_s: f64,
    hold_s: f64,
    /// Bends of the way to this mark, see `Mark::via`.
    via: &'a [Point],
    /// Shape of the way, see `Mark::curve`.
    curve: Curve,
    /// Always `Walk` and `Stay` for a camera.
    arrival: Arrival,
    departure: Departure,
    place: Placement,
}

impl<'a> From<&'a Mark> for Key<'a> {
    fn from(m: &'a Mark) -> Self {
        Key {
            at_s: m.at_s,
            hold_s: m.hold_s,
            via: &m.via,
            curve: m.curve,
            arrival: m.arrival,
            departure: m.departure,
            // The facing of a figure is `heading::heading_at`, not a mark's.
            place: Placement {
                at: m.at,
                facing_deg: 0.0,
            },
        }
    }
}

impl<'a> From<&'a CameraMark> for Key<'a> {
    fn from(m: &'a CameraMark) -> Self {
        Key {
            at_s: m.at_s,
            hold_s: m.hold_s,
            via: &m.via,
            curve: m.curve,
            arrival: Arrival::Walk,
            departure: Departure::Stay,
            place: Placement {
                at: m.at,
                facing_deg: m.facing_deg,
            },
        }
    }
}

impl<'a> From<&'a ObjectMark> for Key<'a> {
    fn from(m: &'a ObjectMark) -> Self {
        Key {
            at_s: m.at_s,
            hold_s: m.hold_s,
            via: &[],
            curve: Curve::default(),
            arrival: Arrival::Walk,
            departure: Departure::Stay,
            place: Placement {
                at: m.at,
                facing_deg: m.rotation_deg,
            },
        }
    }
}

/// An object on its track at `t_s`, as its marks give it (LH-24); `None` without marks.
pub(crate) fn track_at(track: &ObjectTrack, t_s: f64) -> Option<Placement> {
    let keys: Vec<Key<'_>> = track.marks.iter().map(Key::from).collect();
    place_at(&keys, t_s)
}

/// A figure at time `t_s` (LH-60); `None` without marks, and while it is not in the scene
/// (LH-26). It faces as it does without a gaze (D-64); `gaze::figure_placed` turns it to its
/// gaze.
pub fn figure_at(track: &FigureTrack, t_s: f64) -> Option<Placement> {
    let at = presence::presence_at(track, t_s)?.place.at;

    Some(Placement {
        at,
        facing_deg: heading::heading_at(track, t_s),
    })
}

/// For each mark of `track`, whether the figure walks the way to it (LH-26): not to the
/// first mark, nor to one it appears at, nor to one it is gone at after leaving earlier.
///
/// ```text
///  marks     1      2 (leave)   3 (walk)   4 (appear)   5
///  walked    no     yes         no         no           yes
/// ```
pub fn walked_ways(track: &FigureTrack) -> Vec<bool> {
    let keys: Vec<Key<'_>> = track.marks.iter().map(Key::from).collect();
    let gone = gone_on_arrival(&keys);

    keys.iter()
        .zip(gone)
        .enumerate()
        .map(|(i, (k, gone))| i > 0 && k.arrival == Arrival::Walk && !gone)
        .collect()
}

/// A camera at time `t_s`; `None` without marks.
pub fn camera_at(camera: &Camera, t_s: f64) -> Option<Placement> {
    let keys: Vec<Key<'_>> = camera.marks.iter().map(Key::from).collect();
    place_at(&keys, t_s)
}

/// Lens height and tilt of a camera at `t_s`, in that order (LH-34, LH-33); `None` without
/// marks. They run linearly between two marks on the clock of the place: after the pause at
/// the first mark until the arrival at the next; before the first and after the last they hold.
pub fn aim_at(camera: &Camera, t_s: f64) -> Option<(f64, f64)> {
    let first = camera.marks.first()?;
    if t_s < first.at_s {
        return Some((first.height_m, first.tilt_deg));
    }

    for pair in camera.marks.windows(2) {
        let (from, to) = (&pair[0], &pair[1]);
        if t_s >= to.at_s {
            continue;
        }

        let t = progress(from, to, t_s);
        return Some((
            from.height_m + (to.height_m - from.height_m) * t,
            from.tilt_deg + (to.tilt_deg - from.tilt_deg) * t,
        ));
    }

    camera.marks.last().map(|m| (m.height_m, m.tilt_deg))
}

/// How far a camera is from mark `from` to mark `to` at `t_s`, 0 to 1: 0 during the pause.
pub(crate) fn progress(from: &CameraMark, to: &CameraMark, t_s: f64) -> f64 {
    let leave_s = (from.at_s + from.hold_s).min(to.at_s);
    if t_s <= leave_s {
        return 0.0;
    }

    (t_s - leave_s) / (to.at_s - leave_s)
}

/// Before the first mark: there. Between marks: waits `hold_s`, then moves along the way to
/// the next mark (straight, or the curve through its `via` points) at an even pace and turns the
/// short way round, arriving at the next mark's time. After the last: there.
///
/// ```text
///  mark 1      hold      walk        mark 2
///  |──────────|░░░░░░░░░|─────────────|
///  at_s(1)    +hold_s(1)              at_s(2)
/// ```
///
/// A figure that is not in the scene (LH-26) has no place: before the first mark if it
/// appears there, after the pause at a mark it leaves, and from the pause at the mark
/// before one it appears at, until that mark's time (it shows up instead of walking).
fn place_at(keys: &[Key<'_>], t_s: f64) -> Option<Placement> {
    let first = keys.first()?;
    if t_s < first.at_s {
        return (first.arrival == Arrival::Walk).then_some(first.place);
    }

    let gone = gone_on_arrival(keys);

    for (i, pair) in keys.windows(2).enumerate() {
        let (from, to) = (pair[0], pair[1]);
        if t_s >= to.at_s {
            continue;
        }

        let leave_s = (from.at_s + from.hold_s).min(to.at_s);
        if t_s <= leave_s {
            return (!gone[i]).then_some(from.place);
        }

        let stays = from.departure == Departure::Stay && !gone[i];
        if !stays || to.arrival == Arrival::Appear {
            return None;
        }

        let t = (t_s - leave_s) / (to.at_s - leave_s);
        return Some(Placement {
            at: along(from.place.at, (to.via, to.curve), to.place.at, t),
            facing_deg: turn(from.place.facing_deg, to.place.facing_deg, t),
        });
    }

    let last = keys.last()?;
    let left = last.departure == Departure::Leave && t_s > last.at_s + last.hold_s;
    let absent = left || gone.last().copied().unwrap_or(false);

    (!absent).then_some(last.place)
}

/// Per mark: the figure is not in the scene when it gets there, because it left at an earlier
/// mark and no mark between appeared again.
fn gone_on_arrival(keys: &[Key<'_>]) -> Vec<bool> {
    let mut gone_after = false;

    keys.iter()
        .map(|k| {
            let gone = gone_after && k.arrival == Arrival::Walk;
            gone_after = gone || k.departure == Departure::Leave;

            gone
        })
        .collect()
}

/// The points a way passes: its start, the bends, its end.
fn anchors(a: Point, via: &[Point], b: Point) -> Vec<Point> {
    std::iter::once(a)
        .chain(via.iter().copied())
        .chain(std::iter::once(b))
        .collect()
}

/// The point at `u` (0 to the number of pieces) of the Catmull-Rom curve through `anchors`:
/// piece `i` runs from anchor `i` to `i + 1`, `u - i` into it. The curve is smooth where it
/// passes an anchor; at the two ends the first and last anchor stand in for their missing
/// neighbour.
fn spline(anchors: &[Point], u: f64) -> Point {
    let last = anchors.len() - 1;
    let piece = (u.floor().max(0.0) as usize).min(last - 1);
    let t = u - piece as f64;
    let at = |i: usize| anchors[i.min(last)];
    let (p0, p1) = (at(piece.saturating_sub(1)), at(piece));
    let (p2, p3) = (at(piece + 1), at(piece + 2));

    let weigh = |c0: f64, c1: f64, c2: f64, c3: f64| {
        0.5 * (2.0 * c1
            + (c2 - c0) * t
            + (2.0 * c0 - 5.0 * c1 + 4.0 * c2 - c3) * t * t
            + (3.0 * c1 - c0 - 3.0 * c2 + c3) * t * t * t)
    };

    Point::new(
        weigh(p0.x_m, p1.x_m, p2.x_m, p3.x_m),
        weigh(p0.y_m, p1.y_m, p2.y_m, p3.y_m),
    )
}

/// The point at `u` of the way through `anchors` in the shape `curve` gives it: the smooth
/// curve, or straight pieces from anchor to anchor (LH-108).
fn shaped(anchors: &[Point], curve: Curve, u: f64) -> Point {
    if curve == Curve::Smooth {
        return spline(anchors, u);
    }

    let piece = (u.floor().max(0.0) as usize).min(anchors.len() - 2);

    anchors[piece].lerp(anchors[piece + 1], u - piece as f64)
}

/// The grips of the way from `a` to `b` through `via`: one in the middle of each piece (a
/// straight leg: its middle). Dragging one makes a new bend there (LH-21).
pub fn bend_grips(a: Point, (via, curve): (&[Point], Curve), b: Point) -> Vec<Point> {
    let anchors = anchors(a, via, b);

    (0..anchors.len() - 1)
        .map(|piece| shaped(&anchors, curve, piece as f64 + 0.5))
        .collect()
}

/// Where `via` goes when the way's ends move from `old` to `new` (start, end): it keeps its
/// place relative to the leg, so the curve keeps its shape through a move, a turn or a stretch
/// (LH-21). A leg that has no length has no frame; `via` then only moves with its middle.
pub fn bend_follow(via: Point, old: (Point, Point), new: (Point, Point)) -> Point {
    let (old_mid, new_mid) = (old.0.lerp(old.1, 0.5), new.0.lerp(new.1, 0.5));
    let (ex, ey) = (old.1.x_m - old.0.x_m, old.1.y_m - old.0.y_m);
    let (fx, fy) = (new.1.x_m - new.0.x_m, new.1.y_m - new.0.y_m);
    let len_sq = ex * ex + ey * ey;
    let (zx, zy) = (via.x_m - old_mid.x_m, via.y_m - old_mid.y_m);

    if len_sq <= f64::EPSILON {
        return Point::new(new_mid.x_m + zx, new_mid.y_m + zy);
    }

    // z * (f / e) as complex numbers: the offset from the middle turns and scales with the leg.
    let (rx, ry) = ((fx * ex + fy * ey) / len_sq, (fy * ex - fx * ey) / len_sq);

    Point::new(
        new_mid.x_m + zx * rx - zy * ry,
        new_mid.y_m + zx * ry + zy * rx,
    )
}

/// Length of the curve through `anchors` up to parameter i / `ARC_STEPS`.
fn arc_lengths(anchors: &[Point], curve: Curve) -> Vec<f64> {
    let steps = (anchors.len() - 1) * ARC_STEPS;
    let mut lengths = vec![0.0; steps + 1];
    let mut last = anchors[0];
    for i in 1..=steps {
        let next = shaped(anchors, curve, i as f64 / ARC_STEPS as f64);
        lengths[i] = lengths[i - 1] + last.distance_m(next);
        last = next;
    }

    lengths
}

/// How long the way from `a` to `b` is (straight, or the curve through `via`), in metres:
/// what a figure walks, and so what its pace is measured on.
pub fn way_length_m(a: Point, (via, curve): (&[Point], Curve), b: Point) -> f64 {
    if via.is_empty() {
        return a.distance_m(b);
    }

    arc_lengths(&anchors(a, via, b), curve)
        .last()
        .copied()
        .unwrap_or(0.0)
}

/// The point `t` (0 to 1) of the way from `a` to `b` by length, not by curve parameter: a
/// curve's parameter runs fast where it is straight and slow where it bends, which would
/// speed a figure up and down. Measures the curve in `ARC_STEPS` pieces and walks that table.
fn along(a: Point, (via, curve): (&[Point], Curve), b: Point, t: f64) -> Point {
    if via.is_empty() {
        return a.lerp(b, t);
    }

    let anchors = anchors(a, via, b);
    let lengths = arc_lengths(&anchors, curve);
    let steps = lengths.len() - 1;

    let total_m = lengths[steps];
    if total_m <= 0.0 {
        return a;
    }

    // The table step that holds the wanted length (binary search), then the share of it
    // within that step, linearly.
    let wanted_m = total_m * t;
    let step = lengths.partition_point(|l| *l < wanted_m).clamp(1, steps);
    let step_m = lengths[step] - lengths[step - 1];
    let share = if step_m > 0.0 {
        (wanted_m - lengths[step - 1]) / step_m
    } else {
        0.0
    };

    shaped(
        &anchors,
        curve,
        ((step - 1) as f64 + share) / ARC_STEPS as f64,
    )
}

/// The way through `stops` (a mark's place, its `via` and curve), as the points to draw:
/// straight legs and straight ways are their points, smooth ones `CURVE_SEGMENTS` pieces for
/// each piece of the curve.
pub(crate) fn path<'a>(stops: impl IntoIterator<Item = (Point, &'a [Point], Curve)>) -> Vec<Point> {
    let stops: Vec<_> = stops.into_iter().collect();
    let mut points: Vec<Point> = stops.first().map(|(at, ..)| *at).into_iter().collect();

    for pair in stops.windows(2) {
        let (from, (to, via, curve)) = (pair[0].0, pair[1]);
        if via.is_empty() {
            points.push(to);
            continue;
        }
        if curve == Curve::Straight {
            points.extend(via.iter().copied());
            points.push(to);
            continue;
        }

        let anchors = anchors(from, via, to);
        let segments = (anchors.len() - 1) * CURVE_SEGMENTS;
        for i in 1..=segments {
            points.push(spline(&anchors, i as f64 / CURVE_SEGMENTS as f64));
        }
    }

    points
}

/// Turns from `a` towards `b` the short way, `t` of the way (e.g. 350° → 10° passes 0°).
pub(crate) fn turn(a: f64, b: f64, t: f64) -> f64 {
    let delta = (b - a + 540.0).rem_euclid(360.0) - 180.0;
    (a + delta * t).rem_euclid(360.0)
}

#[cfg(test)]
mod tests;
