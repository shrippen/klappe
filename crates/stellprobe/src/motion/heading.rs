//! Which way a figure faces without a gaze (D-64): the way it walks. Standing, the way it came
//! last; if it never walked, towards the next mark; else 0°.

use klappe_model::{normalize_deg, Departure, FigureTrack, Point};

use super::{along, walked_ways, Key};

/// Share of a way (0 to 1) the direction of walking is measured over, each side.
const SPAN: f64 = 0.01;

/// Two places closer than this (metres) are one place; they have no direction.
const SAME_PLACE_M: f64 = 1e-9;

/// The facing of `track`'s figure at `t_s` without a gaze.
pub(super) fn heading_at(track: &FigureTrack, t_s: f64) -> f64 {
    let keys: Vec<Key<'_>> = track.marks.iter().map(Key::from).collect();
    let walked = walked_ways(track);

    if let Some(deg) = walking_deg(&keys, &walked, t_s) {
        return deg;
    }

    let here = keys.iter().rposition(|k| k.at_s <= t_s).unwrap_or(0);

    came_deg(&keys, &walked, here)
        .or_else(|| next_deg(&keys, here))
        .unwrap_or(0.0)
}

/// The direction of the way the figure is walking at `t_s`; `None` while it stands.
fn walking_deg(keys: &[Key<'_>], walked: &[bool], t_s: f64) -> Option<f64> {
    let (i, pair) = keys
        .windows(2)
        .enumerate()
        .find(|(_, pair)| t_s < pair[1].at_s)?;
    let (from, to) = (pair[0], pair[1]);

    let leave_s = (from.at_s + from.hold_s).min(to.at_s);
    if t_s <= leave_s || !walked[i + 1] || from.departure != Departure::Stay {
        return None;
    }

    way_deg(from.place.at, &to, (t_s - leave_s) / (to.at_s - leave_s))
}

/// The direction the figure last arrived in, at or before mark `here`.
fn came_deg(keys: &[Key<'_>], walked: &[bool], here: usize) -> Option<f64> {
    (1..=here)
        .rev()
        .filter(|i| walked[*i])
        .find_map(|i| way_deg(keys[i - 1].place.at, &keys[i], 1.0))
}

/// The direction to the next mark that lies elsewhere than mark `here`.
fn next_deg(keys: &[Key<'_>], here: usize) -> Option<f64> {
    let from = keys.get(here)?.place.at;

    keys[here + 1..]
        .iter()
        .find(|k| from.distance_m(k.place.at) > SAME_PLACE_M)
        .map(|k| normalize_deg(from.bearing_deg(k.place.at)))
}

/// The direction of the way from `from` to `to` at `share` (0 to 1) of it; `None` for a way
/// without length.
fn way_deg(from: Point, to: &Key<'_>, share: f64) -> Option<f64> {
    let at = |s: f64| along(from, (to.via, to.curve), to.place.at, s.clamp(0.0, 1.0));
    let (a, b) = (at(share - SPAN), at(share + SPAN));
    if a.distance_m(b) <= SAME_PLACE_M {
        return None;
    }

    Some(normalize_deg(a.bearing_deg(b)))
}
