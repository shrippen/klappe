//! Gaze targets of a template: put on a plan, and filed from one (LH-07).

use klappe_model::{FloorPlan, Gaze, GazeTarget, Point, Project, SetPlan, TemplateFigure};
use klappe_stellprobe::gaze_target_at;

use super::{bound_to, filed};

/// A gaze target of a template put on a plan: a point shifted by `by_m`, a figure or a camera of
/// the template at the one made for it (`bound`, `cameras`: old id and new id); `None` for one
/// that has none and for an object.
pub(super) fn placed_target(
    target: &GazeTarget,
    by_m: (f64, f64),
    bound: &[(&str, String)],
    cameras: &[(&str, String)],
) -> Option<GazeTarget> {
    match target {
        GazeTarget::Point { at } => Some(GazeTarget::Point {
            at: at.shifted(by_m),
        }),
        GazeTarget::Figure { id } => bound_to(bound, id).map(|id| GazeTarget::Figure { id }),
        GazeTarget::Camera { id } => cameras
            .iter()
            .find(|(old, _)| old == id)
            .map(|(_, id)| GazeTarget::Camera { id: id.clone() }),
        GazeTarget::Way => Some(GazeTarget::Way),
        // An object id of another set means nothing here; templates file them as points.
        GazeTarget::Object { .. } => None,
    }
}

/// A gaze target of a plan filed in a template: a point relative to `back`, a figure as its
/// placeholder (`slots`: character and slot), a camera as it is when the plan has it; `None`
/// for one the template cannot hold (an object: `file_gaze` makes it a point first).
fn filed_target(
    target: &GazeTarget,
    back: Point,
    slots: &[(String, String)],
    plan: &FloorPlan,
) -> Option<GazeTarget> {
    match target {
        GazeTarget::Point { at } => Some(GazeTarget::Point {
            at: filed(*at, back),
        }),
        GazeTarget::Figure { id } => {
            let found = slots.iter().find(|(character, _)| character == id);
            found.map(|(_, slot)| GazeTarget::Figure { id: slot.clone() })
        }
        GazeTarget::Camera { id } => plan.camera(id).map(|_| target.clone()),
        GazeTarget::Way => Some(target.clone()),
        // `file_gaze` made it a point before.
        GazeTarget::Object { .. } => None,
    }
}

/// Gives each of `figures` the gaze of the figure of `plan` it was made from, filed as
/// `filed_target` says; a gaze whose target the template cannot hold is dropped. A gaze at an
/// object of the plan's set is filed as a free point where the object is at the gaze's time (an id
/// means nothing in another set); with no such place it is dropped.
pub(super) fn file_gaze(
    figures: &mut [TemplateFigure],
    (project, plan): (&Project, &FloorPlan),
    back: Point,
    slots: &[(String, String)],
) {
    let none = SetPlan::default();
    let set = project
        .locations
        .iter()
        .find(|l| l.id == plan.location)
        .map_or(&none, |l| &l.set);
    let filed_gaze = |t: &GazeTarget| filed_target(t, back, slots, plan);
    let at_place = |g: &Gaze| match g.target {
        GazeTarget::Object { .. } => gaze_target_at(set, plan, &g.target, g.at_s).map(|at| Gaze {
            at_s: g.at_s,
            target: GazeTarget::Point { at },
        }),
        _ => Some(g.clone()),
    };

    for (figure, track) in figures.iter_mut().zip(&plan.figures) {
        let gaze: Vec<Gaze> = track.gaze.iter().filter_map(at_place).collect();

        figure.gaze = retarget(&gaze, &filed_gaze);
    }
}

/// `gaze` with each target put through `f`; a gaze whose target `f` has no answer for is dropped.
pub(super) fn retarget(gaze: &[Gaze], f: &dyn Fn(&GazeTarget) -> Option<GazeTarget>) -> Vec<Gaze> {
    gaze.iter()
        .filter_map(|g| {
            Some(Gaze {
                at_s: g.at_s,
                target: f(&g.target)?,
            })
        })
        .collect()
}
