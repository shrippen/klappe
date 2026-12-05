//! Edits that take several elements at once (LH-08). Each is one `PlanEdit`, so one undo step,
//! and applies to a copy of the project: an element that cannot take part refuses the lot.

use std::cmp::Reverse;

use klappe_model::{
    Arrival, Departure, GazeTarget, LinkTarget, Mark, ObjectMark, ObjectTrack, Point,
};
use klappe_stellprobe::{Bend, ObjectGrip, Source};

use super::bound;
use super::gaze::{mark_facing, shift_from};
use super::images;
use super::marks::WALK_SPEED_M_S;
use super::props;
use super::target::{target, Target};
use super::{
    anchor_pair, carry_cameras, figure_mark, free_id, free_letter, move_to, points_mut, remove,
    snap, turn, Grid, Scope, Snapping,
};
use crate::error::ServiceError;
use crate::project_edit::copy_character;

/// Moves every element by the distance, as `shift` does for one. The distance is snapped for
/// the first element, so it lands on the grid and the others keep their place to it.
pub(super) fn shift(
    scope: &mut Scope<'_>,
    sources: &[Source],
    by_m: (f64, f64),
    snap_to: (Snapping, Grid),
) -> Result<(), ServiceError> {
    let members = movers(scope, sources);
    let placings = placings(scope, &members)?;

    // The element listed first (the one the pointer holds) snaps, wherever `movers` sorted it.
    let lead = movers(scope, &sources[..sources.len().min(1)]);
    let at = members.iter().position(|m| lead.first() == Some(m));
    let Some(first) = at.and_then(|i| placings.get(i)).or(placings.first()) else {
        return Ok(());
    };

    let anchor = first.anchor;
    let landed = snap(
        Point::new(anchor.x_m + by_m.0, anchor.y_m + by_m.1),
        snap_to.0,
        snap_to.1,
    );
    let (dx_m, dy_m) = (landed.x_m - anchor.x_m, landed.y_m - anchor.y_m);

    for (source, placing) in members.iter().zip(&placings) {
        let to = Point::new(placing.middle.x_m + dx_m, placing.middle.y_m + dy_m);
        carry_cameras(scope, source, |s| move_to(s, source, to))?;
    }

    Ok(())
}

/// Turns the group about the middle of its bounding box: every element swings to where the
/// turn puts it and turns by the same angle itself (what `spin` leaves unturned stays so: a
/// grip only swings).
pub(super) fn spin(
    scope: &mut Scope<'_>,
    sources: &[Source],
    by_deg: f64,
) -> Result<(), ServiceError> {
    let members = movers(scope, sources);
    let placings = placings(scope, &members)?;
    let middles: Vec<Point> = placings.iter().map(|p| p.middle).collect();
    let Some(centre) = Point::box_middle(&middles) else {
        return Ok(());
    };

    for (source, placing) in members.iter().zip(&placings) {
        let to = placing.middle.turned(centre, by_deg);
        carry_cameras(scope, source, |s| {
            move_to(s, source, to)?;
            let Some(facing_deg) = placing.facing_deg else {
                return Ok(());
            };

            turn(s, source, facing_deg + by_deg)
        })?;
    }

    Ok(())
}

pub(super) fn remove_all(scope: &mut Scope<'_>, sources: &[Source]) -> Result<(), ServiceError> {
    for source in removable(sources) {
        remove(scope, &source)?;
    }

    Ok(())
}

/// Whether an element had a copy to make.
enum Copied {
    Made,
    Left,
}

/// Copies what can be copied, `by_m` away from the original. The copy has an id of its own.
pub(super) fn duplicate(
    scope: &mut Scope<'_>,
    sources: &[Source],
    by_m: (f64, f64),
) -> Result<(), ServiceError> {
    let mut made = 0;
    let mut renamed = Renamed::new();

    for source in copy_order(sources) {
        if matches!(copy(scope, &source, by_m, &mut renamed)?, Copied::Made) {
            made += 1;
        }
    }
    if made == 0 {
        return Err(ServiceError::NotCopyable);
    }

    retarget_copies(scope, &renamed);

    Ok(())
}

/// Which element each copy of one `duplicate` was made from: (original, copy).
type Renamed = Vec<(GazeTarget, GazeTarget)>;

/// A gaze of a copied figure at an element copied with it looks at that element's copy.
fn retarget_copies(scope: &mut Scope<'_>, renamed: &Renamed) {
    for (_, copy) in renamed {
        let GazeTarget::Figure { id } = copy else {
            continue;
        };
        let Some(track) = scope.plan.figures.iter_mut().find(|f| f.character == *id) else {
            continue;
        };

        for gaze in &mut track.gaze {
            if let Some((_, copy)) = renamed.iter().find(|(old, _)| *old == gaze.target) {
                gaze.target = copy.clone();
            }
        }
    }
}

/// `sources` without repeats, in their order.
fn distinct(sources: &[Source]) -> Vec<Source> {
    let mut found: Vec<Source> = Vec::new();

    for source in sources {
        if !found.contains(source) {
            found.push(source.clone());
        }
    }

    found
}

/// `sources` without repeats, the marks last and from the back: a copy of a mark shifts the
/// index of those behind it.
fn copy_order(sources: &[Source]) -> Vec<Source> {
    let mut found = distinct(sources);

    found.sort_by_key(|s| match s {
        Source::Mark { index, .. } | Source::ObjectMark { index, .. } => (1, Reverse(*index)),
        _ => (0, Reverse(0)),
    });

    found
}

/// The elements a move or turn works on. A figure is the mark it stands at, or it and that
/// mark would move twice. The order matters: a figure carries the cameras that follow it
/// (LH-37) along, so cameras come after the figures, and each element is set to a place
/// worked out beforehand, not moved by a distance, or a camera of the group would move twice.
/// Grips come last: their bend follows the marks it lies between, which have to be in place.
fn movers(scope: &Scope<'_>, sources: &[Source]) -> Vec<Source> {
    let named = |source: &Source| match figure_mark(scope, source) {
        Some((character, index)) => Source::Mark { character, index },
        None => source.clone(),
    };
    let mut members = distinct(&sources.iter().map(named).collect::<Vec<_>>());

    members.sort_by_key(|m| match m {
        Source::Camera(_) => 1,
        Source::FigureVia { .. } | Source::CameraVia { .. } => 2,
        // After its wall, which carries it: the wall's move already took the opening along.
        Source::Opening { .. } => 3,
        _ => 0,
    });

    members
}

/// What `shift` and `spin` read off an element before anything moves.
struct Placing {
    /// The point that snaps.
    anchor: Point,
    /// The point that moves and turns.
    middle: Point,
    /// Where it faces, if it can turn.
    facing_deg: Option<f64>,
}

fn placings(scope: &mut Scope<'_>, sources: &[Source]) -> Result<Vec<Placing>, ServiceError> {
    sources
        .iter()
        .map(|source| {
            // A figure's mark faces as its figure looks at the mark's time (`gaze.rs`).
            let looking = figure_mark(scope, source)
                .and_then(|(character, index)| mark_facing(scope, &character, index));
            let held = target(scope, source)?;
            let facing_deg = match &held {
                Target::Place {
                    facing_deg: Some(facing_deg),
                    ..
                } => Some(**facing_deg),
                Target::Place {
                    facing_deg: None, ..
                } => looking,
                Target::Wall(wall) => Some(wall.from.bearing_deg(wall.to)),
                Target::Drawing(drawing) => Some(drawing.rotation_deg),
                _ => None,
            };
            let (anchor, middle) = anchor_pair(held)?;

            Ok(Placing {
                anchor,
                middle,
                facing_deg,
            })
        })
        .collect()
}

/// What a removal takes, in the order it takes it. A grip goes first (it only takes a bend
/// out of a way, by an index the removals would shift, as an opening does by its wall's);
/// marks and walls go from the back, so the indices of those still to go stay right. What a
/// whole figure or camera takes with it is not removed a second time.
fn removable(sources: &[Source]) -> Vec<Source> {
    let members = distinct(sources);
    let gone_figure = |character: &str| members.contains(&Source::Figure(character.to_owned()));
    let gone_camera = |id: &str| members.contains(&Source::Camera(id.to_owned()));
    let gone_object = |id: &str| members.contains(&Source::Object(id.to_owned()));

    let mut kept: Vec<Source> = members
        .iter()
        .filter(|m| match m {
            Source::Mark { character, .. } | Source::FigureVia { character, .. } => {
                !gone_figure(character)
            }
            Source::CameraVia { camera, .. } => !gone_camera(camera),
            Source::ObjectMark { object, .. } => !gone_object(object),
            _ => true,
        })
        .cloned()
        .collect();

    // Grips of one way or drawing go from the back too: each removal shifts the ones behind.
    kept.sort_by_key(|m| match m {
        Source::FigureVia { index, bend, .. } | Source::CameraVia { index, bend, .. } => {
            (0, Reverse(*index), Reverse(bend_number(*bend)))
        }
        Source::Opening { index, .. } => (0, Reverse(*index), Reverse(0)),
        Source::DrawingPoint { index, .. }
        | Source::ObjectGrip {
            grip: ObjectGrip::Point(index),
            ..
        } => (0, Reverse(0), Reverse(*index)),
        Source::Mark { index, .. } | Source::ObjectMark { index, .. } | Source::Wall(index) => {
            (1, Reverse(*index), Reverse(0))
        }
        _ => (1, Reverse(0), Reverse(0)),
    });

    kept
}

fn bend_number(bend: Bend) -> usize {
    match bend {
        Bend::At(n) | Bend::New(n) => n,
    }
}

fn copy(
    scope: &mut Scope<'_>,
    source: &Source,
    by_m: (f64, f64),
    renamed: &mut Renamed,
) -> Result<Copied, ServiceError> {
    match source {
        Source::Object(id) => copy_object(scope, id, by_m, renamed)?,
        Source::Light(id) => {
            let lights = &mut scope.plan.lights;
            let mut light = lights
                .iter()
                .find(|l| l.id == *id)
                .cloned()
                .ok_or(ServiceError::Gone)?;

            light.id = free_id("l", lights.iter().map(|l| l.id.as_str()));
            light.label = light.id.to_uppercase();
            light.at = light.at.shifted(by_m);
            lights.push(light);
        }
        Source::Note(id) => bound::copy_note(scope, id, by_m)?,
        Source::Image(id) => images::copy_image(scope, id, by_m)?,
        Source::Drawing(id) => {
            let drawings = &mut scope.plan.drawings;
            let mut drawing = drawings
                .iter()
                .find(|d| d.id == *id)
                .cloned()
                .ok_or(ServiceError::Gone)?;

            drawing.id = free_id("d", drawings.iter().map(|d| d.id.as_str()));
            for p in points_mut(&mut drawing.shape) {
                *p = p.shifted(by_m);
            }
            drawings.push(drawing);
        }
        Source::Wall(index) => {
            let set = scope.set.as_deref_mut().ok_or(ServiceError::Gone)?;
            let mut wall = set.walls.get(*index).cloned().ok_or(ServiceError::Gone)?;

            wall.from = wall.from.shifted(by_m);
            wall.to = wall.to.shifted(by_m);
            set.walls.push(wall);
        }
        Source::Camera(id) => {
            let mut camera = scope.plan.camera(id).cloned().ok_or(ServiceError::Gone)?;
            let letter = free_letter(&scope.plan.cameras)?;

            let old = std::mem::replace(&mut camera.id, letter.to_ascii_lowercase().to_string());
            renamed.push((
                GazeTarget::Camera { id: old },
                GazeTarget::Camera {
                    id: camera.id.clone(),
                },
            ));
            camera.label = letter.to_string();
            for mark in &mut camera.marks {
                *mark = mark.shifted(by_m);
            }
            scope.plan.cameras.push(camera);
        }
        _ => return copy_track(scope, source, by_m, renamed),
    }

    Ok(Copied::Made)
}

/// `copy` for what has a track of its own: a figure and a mark, an object's mark. A grip is
/// no element.
fn copy_track(
    scope: &mut Scope<'_>,
    source: &Source,
    by_m: (f64, f64),
    renamed: &mut Renamed,
) -> Result<Copied, ServiceError> {
    match source {
        Source::Figure(character) => copy_figure(scope, character, by_m, renamed)?,
        Source::Mark { character, index } => copy_mark(scope, character, *index, by_m)?,
        Source::ObjectMark { object, index } => copy_object_mark(scope, object, *index, by_m)?,
        _ => return Ok(Copied::Left),
    }

    Ok(Copied::Made)
}

/// Copies object `id` into the set, where it is shown plus `by_m`. Its way in this plan comes
/// along, `by_m` away at the same times; a carrier stays, as a copied camera follows the same
/// figure.
fn copy_object(
    scope: &mut Scope<'_>,
    id: &str,
    by_m: (f64, f64),
    renamed: &mut Renamed,
) -> Result<(), ServiceError> {
    let shown = props::shown(scope.set.as_deref(), scope.plan, id, scope.time_s);
    let set = scope.set.as_deref_mut().ok_or(ServiceError::Gone)?;
    let mut object = set
        .objects
        .iter()
        .find(|o| o.id == id)
        .cloned()
        .ok_or(ServiceError::Gone)?;

    props::put_at(&mut object, shown);
    object.id = props::free_object_id(set, scope.tracked);
    object.at = object.at.shifted(by_m);
    let copied = object.id.clone();
    renamed.push((
        GazeTarget::Object { id: id.into() },
        GazeTarget::Object { id: copied.clone() },
    ));
    set.objects.push(object);

    let Some(track) = scope.plan.object_track(id) else {
        return Ok(());
    };
    let marks = track.marks.iter().map(|m| m.shifted(by_m)).collect();
    scope.plan.object_tracks.push(ObjectTrack {
        object: copied,
        marks,
    });

    Ok(())
}

/// Makes a character like `character` and gives it a track like the figure's, `by_m` away.
fn copy_figure(
    scope: &mut Scope<'_>,
    character: &str,
    by_m: (f64, f64),
    renamed: &mut Renamed,
) -> Result<(), ServiceError> {
    let mut track = scope
        .plan
        .figure(character)
        .cloned()
        .ok_or(ServiceError::Gone)?;

    track.character = copy_character(scope.characters, character)?;
    renamed.push((
        GazeTarget::Figure {
            id: character.into(),
        },
        GazeTarget::Figure {
            id: track.character.clone(),
        },
    ));
    for mark in &mut track.marks {
        *mark = mark.shifted(by_m);
    }
    for gaze in &mut track.gaze {
        *gaze = gaze.shifted(by_m);
    }
    scope.plan.figures.push(track);

    Ok(())
}

/// Sets a mark `by_m` from mark `index` of `character`, right after it on the way. It comes
/// as a next mark does: a walk away, facing along it. The marks behind it move later by that
/// walk, so their ways keep their duration.
fn copy_mark(
    scope: &mut Scope<'_>,
    character: &str,
    index: usize,
    by_m: (f64, f64),
) -> Result<(), ServiceError> {
    let track = scope
        .plan
        .figures
        .iter_mut()
        .find(|f| f.character == character);
    let track = track.ok_or(ServiceError::Gone)?;
    let marks = &mut track.marks;
    let origin = marks.get(index).cloned().ok_or(ServiceError::Gone)?;

    let at = origin.at.shifted(by_m);
    let walk_s = origin.at.distance_m(at) / WALK_SPEED_M_S;
    if let Some(next) = marks.get(index + 1) {
        shift_from(&mut track.gaze, next.at_s, walk_s);
    }
    let new = Mark {
        at_s: origin.at_s + origin.hold_s + walk_s,
        at,
        hold_s: 0.0,
        via: Vec::new(),
        curve: Default::default(),
        arrival: Arrival::Walk,
        ..origin
    };

    for later in &mut track.marks[index + 1..] {
        later.at_s += walk_s;
    }
    track.marks.insert(index + 1, new);
    // The figure leaves at the copy, behind the way, not at the mark it was copied from.
    track.marks[index].departure = Departure::Stay;

    // Links to the marks behind move on by one, as removing a mark moves them up.
    for link in &mut scope.plan.links {
        let LinkTarget::Mark {
            character: c,
            index: i,
        } = &mut link.target
        else {
            continue;
        };
        if c == character && *i > index {
            *i += 1;
        }
    }

    Ok(())
}

/// Sets a mark `by_m` from mark `index` of `object`'s way, right after it, as a next mark comes:
/// a walk away, turned as the original, carried by its carrier, so a carried span stays
/// carried. The marks behind it move later by that walk, as `copy_mark` does for a figure.
fn copy_object_mark(
    scope: &mut Scope<'_>,
    object: &str,
    index: usize,
    by_m: (f64, f64),
) -> Result<(), ServiceError> {
    let track = scope
        .plan
        .object_tracks
        .iter_mut()
        .find(|t| t.object == object);
    let marks = &mut track.ok_or(ServiceError::Gone)?.marks;
    let origin = marks.get(index).cloned().ok_or(ServiceError::Gone)?;

    let at = origin.at.shifted(by_m);
    let walk_s = origin.at.distance_m(at) / WALK_SPEED_M_S;
    let new = ObjectMark {
        at_s: origin.at_s + origin.hold_s + walk_s,
        at,
        rotation_deg: origin.rotation_deg,
        hold_s: 0.0,
        carried_by: origin.carried_by.clone(),
    };

    for later in &mut marks[index + 1..] {
        later.at_s += walk_s;
    }
    marks.insert(index + 1, new);

    Ok(())
}
