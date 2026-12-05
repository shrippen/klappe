//! Set objects that move through a scene (LH-24): where an object is at a time, and the set
//! with its objects put there.

use std::borrow::Cow;

use klappe_model::{normalize_deg, FigureTrack, FloorPlan, ObjectTrack, Point, SetPlan};

use crate::gaze::figure_placed;
use crate::motion::{figure_at, track_at, Placement};

/// An object on its track at `t_s`; `None` without marks. From a mark that names a carrier
/// until the next mark the object keeps the offset it had to that figure at the mark's time,
/// seen from the figure: when the figure turns, the offset and the object turn with it.
/// While the figure is not in the scene the marks give the place.
///
/// ```text
///  mark 1 (carried by Anna)           mark 2
///  |─────────── follows Anna ─────────|───── stays
///
///  Anna faces →, object at ↗ (3, -3)   Anna turned to ↓: object at ↘ (3, 3), turned 90°
/// ```
pub fn object_at(
    set: &SetPlan,
    plan: &FloorPlan,
    track: &ObjectTrack,
    t_s: f64,
) -> Option<Placement> {
    object_by(plan, track, t_s, |figure, t| {
        figure_placed(set, plan, figure, t)
    })
}

/// `object_at` with the carrier faced as it walks, not to its gaze: what a gaze at the object
/// uses, so that a carrier that looks at its own object does not ask itself.
pub(crate) fn object_plain(plan: &FloorPlan, track: &ObjectTrack, t_s: f64) -> Option<Placement> {
    object_by(plan, track, t_s, figure_at)
}

pub(crate) fn object_by(
    plan: &FloorPlan,
    track: &ObjectTrack,
    t_s: f64,
    carrier: impl Fn(&FigureTrack, f64) -> Option<Placement>,
) -> Option<Placement> {
    let index = track.marks.iter().rposition(|m| m.at_s <= t_s);
    let carried = index
        .map(|i| &track.marks[i])
        .and_then(|m| Some((m, plan.figure(m.carried_by.as_deref()?)?)))
        .and_then(|(m, figure)| Some((m, carrier(figure, m.at_s)?, carrier(figure, t_s)?)));

    let Some((mark, start, now)) = carried else {
        return track_at(track, t_s);
    };

    // The offset at the mark's time, carried along and turned about the figure as it turns.
    let turned_deg = now.facing_deg - start.facing_deg;
    let carried = Point::new(
        mark.at.x_m + now.at.x_m - start.at.x_m,
        mark.at.y_m + now.at.y_m - start.at.y_m,
    );

    Some(Placement {
        at: carried.turned(now.at, turned_deg),
        facing_deg: normalize_deg(mark.rotation_deg + turned_deg),
    })
}

/// `set` with every object that has a track in `plan` put where it is at `t_s`; the set
/// itself when none has.
pub fn set_at<'a>(set: &'a SetPlan, plan: &FloorPlan, t_s: f64) -> Cow<'a, SetPlan> {
    let moved = |id: &str| {
        plan.object_track(id)
            .and_then(|t| object_at(set, plan, t, t_s))
    };
    if !set.objects.iter().any(|o| moved(&o.id).is_some()) {
        return Cow::Borrowed(set);
    }

    let mut placed = set.clone();
    for object in &mut placed.objects {
        let Some(place) = moved(&object.id) else {
            continue;
        };

        object.at = place.at;
        object.rotation_deg = place.facing_deg;
    }

    Cow::Owned(placed)
}
