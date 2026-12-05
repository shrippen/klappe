use std::path::Path;

use klappe_model::{normalize_deg, Character, FloorPlan, LibraryItem, Project, Scene, SetPlan};
use klappe_stellprobe::Source;

use crate::camera_edit;
use crate::error::ServiceError;
use crate::field::Field;

mod add;
mod background;
mod bound;
mod check;
mod drawings;
mod edge_snap;
mod edit;
mod gaze;
mod grid;
mod group;
mod heights;
mod images;
mod mark_bounds;
mod marks;
mod moving;
mod object;
mod openings;
mod picking;
mod props;
mod remove;
mod target;

pub(crate) use add::free_letter;
use add::{
    add_camera, add_camera_mark, add_drawing, add_mark, add_note, add_objects, add_walls,
    edit_light, edit_note, free_id,
};
use background::edit_background;
pub use bound::can_label;
use check::check;
use drawings::set_drawing_style;
pub(crate) use edge_snap::snap_to_edges;
pub(crate) use gaze::{settle_all, shift_between};
pub(crate) use grid::snap;
pub use grid::Grid;
use heights::edit_height;
use images::edit_image;
pub(crate) use mark_bounds::{check_mark_bounds, refused};
use marks::edit_field;
pub(crate) use marks::{check_rig_heights, check_tripods, mark_info, way_curve};
pub use marks::{MarkInfo, Pace};
use moving::{anchor_pair, carry_cameras, edit_way, move_to, place_edit, points_mut, turn};
pub use object::ObjectChange;
use openings::edit_opening;
use remove::remove;

use edit::Area;
pub use edit::{layer_of_source, PlanEdit, Snapping};
pub(crate) use picking::{pick, pick_in, pick_lasso, point_grips};

/// The parts of the project one edit works on, borrowed apart.
struct Scope<'a> {
    plan: &'a mut FloorPlan,
    /// `None` when the plan's location is missing.
    set: Option<&'a mut SetPlan>,
    /// Id of the location the plan is drawn on, for the error when it is missing.
    location: &'a str,
    characters: &'a mut Vec<Character>,
    /// The project's own library entries, for what a new object looks like.
    library: &'a [LibraryItem],
    time_s: f64,
    /// Ids of the objects any plan on this set has a track for, taken or not.
    tracked: &'a [String],
}

/// The set the plan at `at` is drawn on (DB-51), not where the scene is shot now.
/// Empty when there is no such plan: `apply` then finds no plan.
fn drawn_on(project: &Project, (scene, plan): (usize, usize)) -> String {
    project
        .scenes
        .get(scene)
        .and_then(|s| s.plans.get(plan))
        .map(|p| p.location.clone())
        .unwrap_or_default()
}

/// Applies `edit` to the plan `plan` of scene `scene` at playhead `time_s`; `snap_to` is for
/// `Shift`, the other edits take their points as given. `dir` is the project folder, where
/// `SetBackground` copies its image to. On an error the project may be half changed: the
/// caller works on a copy.
pub(crate) fn apply(
    dir: &Path,
    project: &mut Project,
    scene: usize,
    plan: usize,
    time_s: f64,
    snap_to: (Snapping, Grid),
    edit: &PlanEdit,
) -> Result<(), ServiceError> {
    check(edit)?;

    let at = (scene, plan);
    let held = bound::held(project, at, time_s);
    let location = drawn_on(project, at);
    let tracked = props::tracked_ids(project, &location);
    let removing = props::watch_removal(project, &location, edit);
    let Project {
        characters,
        locations,
        scenes,
        library,
        ..
    } = project;
    let Scene { plans, .. } = scenes
        .get_mut(scene)
        .ok_or_else(|| ServiceError::NoScene(scene.to_string()))?;
    let plan = plans
        .get_mut(plan)
        .ok_or_else(|| ServiceError::NoScene(scene.to_string()))?;
    let set = locations
        .iter_mut()
        .find(|l| l.id == location)
        .map(|l| &mut l.set);

    let mut scope = Scope {
        plan,
        set,
        location: &location,
        characters,
        library,
        time_s,
        tracked: &tracked,
    };

    let done = match edit.area() {
        Area::Arrange => arrange(&mut scope, snap_to, edit),
        Area::Create => create(&mut scope, dir, edit),
        Area::Change => change(&mut scope, dir, edit),
    };

    if done.is_ok() {
        gaze::settle_all(scope.plan);
    }
    props::forget_removed(project, &location, removing.as_ref());
    bound::follow(project, at, time_s, &held);

    done
}

/// Area: moving, turning, removing and grouping what is there.
fn arrange(
    scope: &mut Scope<'_>,
    snap_to: (Snapping, Grid),
    edit: &PlanEdit,
) -> Result<(), ServiceError> {
    match edit {
        PlanEdit::Move { .. }
        | PlanEdit::Shift { .. }
        | PlanEdit::Spin { .. }
        | PlanEdit::Turn { .. } => place_edit(scope, edit, snap_to),
        PlanEdit::Remove { source } => remove(scope, source),
        PlanEdit::ShiftGroup {
            sources,
            dx_m,
            dy_m,
        } => group::shift(scope, sources, (*dx_m, *dy_m), snap_to),
        PlanEdit::SpinGroup { sources, by_deg } => group::spin(scope, sources, *by_deg),
        PlanEdit::RemoveGroup { sources } => group::remove_all(scope, sources),
        PlanEdit::Duplicate {
            sources,
            dx_m,
            dy_m,
        } => group::duplicate(scope, sources, (*dx_m, *dy_m)),
        PlanEdit::Straighten { source } => straighten(scope, source),
        PlanEdit::AddMarkBefore { .. } | PlanEdit::ShiftWay { .. } | PlanEdit::SetCurve { .. } => {
            edit_way(scope, edit, snap_to)
        }
        // Routed by `PlanEdit::area`: no other edit comes here.
        _ => Ok(()),
    }
}

/// Area: putting something new on the plan.
fn create(scope: &mut Scope<'_>, dir: &Path, edit: &PlanEdit) -> Result<(), ServiceError> {
    match edit {
        PlanEdit::AddMark { character, at } => add_mark(scope, character, *at),
        PlanEdit::AddCamera { at, facing_deg } => add_camera(scope, *at, *facing_deg),
        PlanEdit::AddCameraMark { camera, at } => add_camera_mark(scope, camera, *at),
        PlanEdit::AddObjectMark { .. } | PlanEdit::SetCarrier { .. } => props::edit(scope, edit),
        PlanEdit::AddLight { .. } | PlanEdit::SetLight { .. } => edit_light(scope, edit),
        PlanEdit::AddObject { .. } | PlanEdit::AddShape { .. } => add_objects(scope, edit),
        PlanEdit::AddWall { .. } | PlanEdit::AddRoom { .. } => add_walls(scope, edit),
        PlanEdit::AddOpening { .. } => edit_opening(scope, edit),
        PlanEdit::AddNote { at, text } => add_note(scope, *at, text),
        PlanEdit::AddDrawing { .. } => add_drawing(scope, edit),
        PlanEdit::AddImage { .. } | PlanEdit::AddImages { .. } => edit_image(scope, dir, edit),
        // Routed by `PlanEdit::area`: no other edit comes here.
        _ => Ok(()),
    }
}

/// Area: changing a value of what is there.
fn change(scope: &mut Scope<'_>, dir: &Path, edit: &PlanEdit) -> Result<(), ServiceError> {
    match edit {
        PlanEdit::Resize { .. } | PlanEdit::SetObject { .. } => object::edit(scope, edit),
        PlanEdit::SetOpeningWidth { .. } | PlanEdit::SetOpeningSwing { .. } => {
            edit_opening(scope, edit)
        }
        PlanEdit::SetWallHeight { .. }
        | PlanEdit::SetObjectHeight { .. }
        | PlanEdit::SetObjectBase { .. }
        | PlanEdit::SetOpeningSill { .. }
        | PlanEdit::SetOpeningHead { .. } => edit_height(scope, edit),
        PlanEdit::SetDrawingStyle { .. } => set_drawing_style(scope, edit),
        PlanEdit::EditNote { id, text } => edit_note(scope, id, text),
        PlanEdit::SetImageOpacity { .. } | PlanEdit::ReplaceImage { .. } => {
            edit_image(scope, dir, edit)
        }
        PlanEdit::SetBackground { .. }
        | PlanEdit::Calibrate { .. }
        | PlanEdit::MoveBackground { .. }
        | PlanEdit::RemoveBackground => edit_background(scope, dir, edit),
        PlanEdit::Follow { camera, figure } => follow(scope, camera, figure.as_deref()),
        PlanEdit::SetSensor { .. }
        | PlanEdit::SetLens { .. }
        | PlanEdit::SetAspect { .. }
        | PlanEdit::SetCameraColor { .. } => camera_edit::apply(scope.plan, edit),
        PlanEdit::SetPose { .. }
        | PlanEdit::SetArrival { .. }
        | PlanEdit::SetDeparture { .. }
        | PlanEdit::SetHold { .. }
        | PlanEdit::SetRig { .. }
        | PlanEdit::SetMarkLens { .. }
        | PlanEdit::SetPace { .. }
        | PlanEdit::SetCameraAim { .. } => edit_field(scope, edit),
        PlanEdit::SetGaze { character, target } => gaze::set_gaze(scope, character, target),
        // Routed by `PlanEdit::area`: no other edit comes here.
        _ => Ok(()),
    }
}

/// The mark a figure or camera stands at, or is leaving, at `time_s`: the last one that has
/// begun, else the first.
fn current_index(times_s: impl Iterator<Item = f64>, time_s: f64) -> Option<usize> {
    let times: Vec<f64> = times_s.collect();
    if times.is_empty() {
        return None;
    }

    Some(times.iter().rposition(|t| *t <= time_s).unwrap_or(0))
}

/// Takes the bends out of the way the source names: to one mark (a mark or its grip), or all
/// ways of a figure or camera. Anything else has no way.
fn straighten(scope: &mut Scope<'_>, source: &Source) -> Result<(), ServiceError> {
    let plan = &mut *scope.plan;
    let find = |id: &str| plan.figures.iter().position(|f| f.character == id);

    match source {
        Source::Mark { character, index }
        | Source::FigureVia {
            character, index, ..
        } => {
            let track = find(character).ok_or(ServiceError::Gone)?;
            let mark = plan.figures[track].marks.get_mut(*index);
            mark.ok_or(ServiceError::Gone)?.via.clear();
        }
        Source::Figure(character) => {
            let track = find(character).ok_or(ServiceError::Gone)?;
            plan.figures[track]
                .marks
                .iter_mut()
                .for_each(|m| m.via.clear());
        }
        Source::CameraMark { camera, index } | Source::CameraVia { camera, index, .. } => {
            let camera = plan.cameras.iter_mut().find(|c| c.id == *camera);
            let mark = camera.ok_or(ServiceError::Gone)?.marks.get_mut(*index);
            mark.ok_or(ServiceError::Gone)?.via.clear();
        }
        Source::Camera(id) => {
            let camera = plan.cameras.iter_mut().find(|c| c.id == *id);
            camera
                .ok_or(ServiceError::Gone)?
                .marks
                .iter_mut()
                .for_each(|m| m.via.clear());
        }
        _ => {}
    }

    Ok(())
}

/// The mark of a figure that `source` names, as its character and index.
fn figure_mark(scope: &Scope<'_>, source: &Source) -> Option<(String, usize)> {
    match source {
        Source::Mark { character, index } => Some((character.clone(), *index)),
        Source::Figure(character) => {
            let track = scope.plan.figure(character)?;
            let index = current_index(track.marks.iter().map(|m| m.at_s), scope.time_s)?;
            Some((character.clone(), index))
        }
        _ => None,
    }
}

fn bad_mark(field: Field, value: &str) -> ServiceError {
    ServiceError::BadValue {
        field,
        value: value.to_owned(),
    }
}

/// The camera `source` names, and the index of its mark when `source` is one (else the mark
/// at the playhead is meant).
fn camera_of(source: &Source) -> Option<(&str, Option<usize>)> {
    match source {
        Source::Camera(id) => Some((id, None)),
        Source::CameraMark { camera, index } => Some((camera, Some(*index))),
        _ => None,
    }
}

fn set_camera_aim(
    scope: &mut Scope<'_>,
    source: &Source,
    (height_m, tilt_deg): (f64, f64),
) -> Result<(), ServiceError> {
    let Some((id, held)) = camera_of(source) else {
        return Err(bad_mark(Field::Source, ""));
    };
    let time_s = scope.time_s;
    let camera = scope
        .plan
        .cameras
        .iter_mut()
        .find(|c| c.id == *id)
        .ok_or(ServiceError::Gone)?;
    let index = held.or_else(|| current_index(camera.marks.iter().map(|m| m.at_s), time_s));
    let mark = index
        .and_then(|i| camera.marks.get_mut(i))
        .ok_or(ServiceError::Gone)?;

    mark.height_m = height_m;
    mark.tilt_deg = tilt_deg;

    Ok(())
}

/// Couples `camera` to `figure`, a figure of this plan, or lets it go.
fn follow(scope: &mut Scope<'_>, camera: &str, figure: Option<&str>) -> Result<(), ServiceError> {
    if let Some(character) = figure {
        if scope.plan.figure(character).is_none() {
            return Err(ServiceError::BadValue {
                field: Field::Follows,
                value: character.to_owned(),
            });
        }
    }

    let camera = scope
        .plan
        .cameras
        .iter_mut()
        .find(|c| c.id == camera)
        .ok_or(ServiceError::Gone)?;
    camera.follows = figure.map(str::to_owned);

    Ok(())
}

#[cfg(test)]
mod tests;
