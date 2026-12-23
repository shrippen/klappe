//! The marks of figures and cameras: pose, arrival, departure, hold and pace, and the mark info
//! shown for them (hold and mark info apply to cameras too); a camera mark's rig and lens.

use klappe_model::{
    is_camera_height_m, leg_rig, Arrival, CameraMark, Curve, Departure, FigureTrack, FloorPlan,
    Gaze, Mark, ObjectTrack, Point, Pose, Rig,
};
use klappe_stellprobe::{walked_ways, way_length_m, Source};

use super::gaze::{shift_after, shift_from};
use super::{bad_mark, camera_of, current_index, figure_mark, set_camera_aim, PlanEdit, Scope};
use crate::error::ServiceError;
use crate::field::Field;

/// How fast a figure goes along a way (LH-63).
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
pub enum Pace {
    Walk,
    Run,
    /// A speed in m/s typed in; refused outside 0.1 to 15 m/s.
    Speed(f64),
}

impl Pace {
    /// Every pace.
    pub const ALL: [Pace; 2] = [Pace::Walk, Pace::Run];

    /// The name QML and the catalogue (`pace.<name>`) use, e.g. `run`; a typed speed has no
    /// entry there (`speed`).
    pub fn name(self) -> &'static str {
        match self {
            Pace::Walk => "walk",
            Pace::Run => "run",
            Pace::Speed(_) => "speed",
        }
    }

    /// The pace `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    fn speed_m_s(self) -> f64 {
        match self {
            Pace::Walk => WALK_SPEED_M_S,
            Pace::Run => RUN_SPEED_M_S,
            Pace::Speed(speed_m_s) => speed_m_s,
        }
    }
}

/// What the plan says about a mark, for the fields that change it.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkInfo {
    /// `None` for a camera's mark.
    pub pose: Option<Pose>,
    /// `None` for a camera's mark.
    pub arrival: Option<Arrival>,
    /// `None` for a camera's mark.
    pub departure: Option<Departure>,
    pub hold_s: f64,
    /// Lens height; `None` for a figure's mark (LH-34).
    pub height_m: Option<f64>,
    /// Tilt up from the horizon; `None` for a figure's mark (LH-34).
    pub tilt_deg: Option<f64>,
    /// How the camera comes to the mark; `None` for a figure's mark (LH-33).
    pub rig: Option<Rig>,
    /// The lens the mark states; `None` for a figure's mark and for a camera mark that
    /// states none (LH-33).
    pub lens_mm: Option<f64>,
    /// The figure walks a way to the mark: not the first of its track, not one it appears at or
    /// is gone at after leaving (LH-26).
    pub has_way: bool,
    /// Speed along that way; `None` when it takes no time.
    pub pace_m_s: Option<f64>,
    /// The way's shape (LH-108); `None` where the mark has no way.
    pub curve: Option<Curve>,
    /// The figure that carries the object from this mark on (LH-24); `None` for any other
    /// mark and for an object that is set down.
    pub carried_by: Option<String>,
}

/// Walking speed that sets the time of a new mark: an easy pace on set, 5 km/h.
pub(super) const WALK_SPEED_M_S: f64 = 1.4;

/// How long a way of `from` to `to` takes at walking pace, as the straight line.
pub(super) fn walk_s(from: Point, to: Point) -> f64 {
    from.distance_m(to) / WALK_SPEED_M_S
}

/// When a figure or object arrives after a way that takes `way_s`: it arrived at the mark
/// before at `prev_at_s`, waited `prev_hold_s` there, then walked.
pub(super) fn arrival_s(prev_at_s: f64, prev_hold_s: f64, way_s: f64) -> f64 {
    prev_at_s + prev_hold_s + way_s
}

/// Running speed for `Pace::Run`: 14.4 km/h, a jog to a sprint's lower end.
const RUN_SPEED_M_S: f64 = 4.0;

/// Slowest and fastest speed a typed pace may have: a crawl to a sprint.
const MIN_SPEED_M_S: f64 = 0.1;
const MAX_SPEED_M_S: f64 = 15.0;

/// The edits of one field of a mark: pose, arrival, departure, pause, aim, rig, lens, pace.
pub(super) fn edit_field(scope: &mut Scope<'_>, edit: &PlanEdit) -> Result<(), ServiceError> {
    match edit {
        PlanEdit::SetPose { source, pose } => set_pose(scope, source, *pose),
        PlanEdit::SetArrival { source, arrival } => set_arrival(scope, source, *arrival),
        PlanEdit::SetDeparture { source, departure } => set_departure(scope, source, *departure),
        PlanEdit::SetHold { source, hold_s } => set_hold(scope, source, *hold_s),
        PlanEdit::SetRig { source, rig } => set_rig(scope, source, *rig),
        PlanEdit::SetMarkLens { source, lens_mm } => set_mark_lens(scope, source, *lens_mm),
        PlanEdit::SetPace { source, pace } => set_pace(scope, source, *pace),
        PlanEdit::SetCameraAim {
            source,
            height_m,
            tilt_deg,
        } => set_camera_aim(scope, source, (*height_m, *tilt_deg)),
        _ => Ok(()),
    }
}

fn set_pose(scope: &mut Scope<'_>, source: &Source, pose: Pose) -> Result<(), ServiceError> {
    let (character, index) =
        figure_mark(scope, source).ok_or_else(|| bad_mark(Field::Source, ""))?;
    let mark = scope
        .plan
        .figures
        .iter_mut()
        .find(|f| f.character == character)
        .and_then(|f| f.marks.get_mut(index))
        .ok_or(ServiceError::Gone)?;

    mark.pose = pose;

    Ok(())
}

fn set_arrival(
    scope: &mut Scope<'_>,
    source: &Source,
    arrival: Arrival,
) -> Result<(), ServiceError> {
    figure_mark_mut(scope, source)?.arrival = arrival;

    Ok(())
}

fn set_departure(
    scope: &mut Scope<'_>,
    source: &Source,
    departure: Departure,
) -> Result<(), ServiceError> {
    figure_mark_mut(scope, source)?.departure = departure;

    Ok(())
}

/// The figure mark `source` names.
fn figure_mark_mut<'a>(
    scope: &'a mut Scope<'_>,
    source: &Source,
) -> Result<&'a mut Mark, ServiceError> {
    let (character, index) =
        figure_mark(scope, source).ok_or_else(|| bad_mark(Field::Source, ""))?;

    scope
        .plan
        .figures
        .iter_mut()
        .find(|f| f.character == character)
        .and_then(|f| f.marks.get_mut(index))
        .ok_or(ServiceError::Gone)
}

/// The arrival and the pause of the mark `source` names, with those of the marks after it in
/// the same track, and the gazes of a figure's track (cameras and objects have none).
pub(in crate::plan_edit) struct Timing<'a> {
    /// Per mark of the track: `(at_s, hold_s)`.
    marks: Vec<(&'a mut f64, &'a mut f64)>,
    gaze: Option<&'a mut [Gaze]>,
    index: usize,
}

/// Which gazes go with marks that move later.
pub(in crate::plan_edit) enum Gazes {
    /// Those at and after the arrival of the first mark that moves.
    FromMark,
    /// Those after the arrival of the mark before the first that moves: its pause goes along.
    FromPause,
}

impl<'a> Timing<'a> {
    pub(in crate::plan_edit) fn new(
        marks: Vec<(&'a mut f64, &'a mut f64)>,
        gaze: Option<&'a mut [Gaze]>,
        index: usize,
    ) -> Self {
        Timing { marks, gaze, index }
    }

    /// The timing of mark `index` of a figure's track.
    pub(in crate::plan_edit) fn of_figure(track: &'a mut FigureTrack, index: usize) -> Self {
        let (marks, gaze) = figure_parts(track);

        Timing::new(marks, Some(gaze), index)
    }

    /// Moves the marks from `first` on by `delta_s`, and the gazes `gazes` names with them.
    pub(in crate::plan_edit) fn shift_from(&mut self, first: usize, delta_s: f64, gazes: Gazes) {
        self.shift_gazes(first, delta_s, gazes);

        for (at_s, _) in self.marks.iter_mut().skip(first) {
            **at_s += delta_s;
        }
    }

    /// Moves the gazes before the marks move, as their arrivals are still the old ones.
    fn shift_gazes(&mut self, first: usize, delta_s: f64, gazes: Gazes) {
        let Some(gaze) = self.gaze.as_deref_mut() else {
            return;
        };

        match gazes {
            Gazes::FromMark => {
                if let Some((at_s, _)) = self.marks.get(first) {
                    shift_from(gaze, **at_s, delta_s);
                }
            }
            Gazes::FromPause => {
                let before = first.checked_sub(1).and_then(|i| self.marks.get(i));
                if let Some((at_s, _)) = before {
                    shift_after(gaze, **at_s, delta_s);
                }
            }
        }
    }
}

/// Per mark `(at_s, hold_s)`, and the gazes of a figure's track.
fn figure_parts(track: &mut FigureTrack) -> (Vec<(&mut f64, &mut f64)>, &mut [Gaze]) {
    let marks = track.marks.iter_mut();

    (
        marks.map(|m| (&mut m.at_s, &mut m.hold_s)).collect(),
        &mut track.gaze,
    )
}

fn timing<'a>(scope: &'a mut Scope<'_>, source: &Source) -> Result<Timing<'a>, ServiceError> {
    let time_s = scope.time_s;
    let (index, marks, gaze) = match source {
        Source::Mark { character, index } => {
            let track = scope
                .plan
                .figures
                .iter_mut()
                .find(|f| f.character == *character)
                .ok_or(ServiceError::Gone)?;
            let (marks, gaze) = figure_parts(track);

            (Some(*index), marks, Some(gaze))
        }
        Source::Figure(character) => {
            let track = scope
                .plan
                .figures
                .iter_mut()
                .find(|f| f.character == *character)
                .ok_or(ServiceError::Gone)?;
            let index = current_index(track.marks.iter().map(|m| m.at_s), time_s);
            let (marks, gaze) = figure_parts(track);

            (index, marks, Some(gaze))
        }
        Source::ObjectMark { object, index } => {
            let track = object_track_mut(scope, object)?;
            let marks = track.marks.iter_mut();

            (
                Some(*index),
                marks.map(|m| (&mut m.at_s, &mut m.hold_s)).collect(),
                None,
            )
        }
        Source::Object(object) => {
            let track = object_track_mut(scope, object)?;
            let index = current_index(track.marks.iter().map(|m| m.at_s), time_s);
            let marks = track.marks.iter_mut();

            (
                index,
                marks.map(|m| (&mut m.at_s, &mut m.hold_s)).collect(),
                None,
            )
        }
        Source::Camera(_) | Source::CameraMark { .. } => {
            let (id, held) = camera_of(source).ok_or(ServiceError::Gone)?;
            let camera = scope
                .plan
                .cameras
                .iter_mut()
                .find(|c| c.id == *id)
                .ok_or(ServiceError::Gone)?;
            let index = held.or_else(|| current_index(camera.marks.iter().map(|m| m.at_s), time_s));
            let marks = camera.marks.iter_mut();

            (
                index,
                marks.map(|m| (&mut m.at_s, &mut m.hold_s)).collect(),
                None,
            )
        }
        _ => return Err(bad_mark(Field::Source, "")),
    };
    let index = index
        .filter(|i| *i < marks.len())
        .ok_or(ServiceError::Gone)?;

    Ok(Timing::new(marks, gaze, index))
}

fn object_track_mut<'a>(
    scope: &'a mut Scope<'_>,
    object: &str,
) -> Result<&'a mut ObjectTrack, ServiceError> {
    scope
        .plan
        .object_tracks
        .iter_mut()
        .find(|t| t.object == object)
        .ok_or(ServiceError::Gone)
}

fn set_hold(scope: &mut Scope<'_>, source: &Source, hold_s: f64) -> Result<(), ServiceError> {
    let mut timing = timing(scope, source)?;
    let index = timing.index;
    let delta_s = hold_s - *timing.marks[index].1;

    *timing.marks[index].1 = hold_s;
    timing.shift_from(index + 1, delta_s, Gazes::FromPause);

    Ok(())
}

/// The camera mark `source` names: a camera's is the one at the playhead.
fn camera_mark_mut<'a>(
    scope: &'a mut Scope<'_>,
    source: &Source,
) -> Result<&'a mut CameraMark, ServiceError> {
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

    index
        .and_then(|i| camera.marks.get_mut(i))
        .ok_or(ServiceError::Gone)
}

fn set_rig(scope: &mut Scope<'_>, source: &Source, rig: Rig) -> Result<(), ServiceError> {
    camera_mark_mut(scope, source)?.rig = rig;

    Ok(())
}

fn set_mark_lens(
    scope: &mut Scope<'_>,
    source: &Source,
    lens_mm: Option<f64>,
) -> Result<(), ServiceError> {
    camera_mark_mut(scope, source)?.lens_mm = lens_mm;

    Ok(())
}

/// The camera marks that are on a tripod but not where the mark before is: a tripod does not
/// move (LH-33). As camera id and index.
fn moved_tripods(plan: &FloorPlan) -> Vec<(&str, usize)> {
    let mut found = Vec::new();

    for camera in &plan.cameras {
        for (i, pair) in camera.marks.windows(2).enumerate() {
            if pair[1].rig == Rig::Tripod && pair[1].at != pair[0].at {
                found.push((camera.id.as_str(), i + 1));
            }
        }
    }

    found
}

/// Refuses a plan `after` an edit in which a tripod mark has moved off the place of the mark
/// before, where it was not off before: the edit moved the mark, the mark before it, or set
/// the tripod.
pub(crate) fn check_tripods(before: &FloorPlan, after: &FloorPlan) -> Result<(), ServiceError> {
    let known = moved_tripods(before);

    match moved_tripods(after).iter().any(|t| !known.contains(t)) {
        true => Err(bad_mark(Field::Rig, Rig::Tripod.name())),
        false => Ok(()),
    }
}

/// The camera marks whose height their rig does not allow: a drone's up to 120 m, the others'
/// up to 50 m (D-60). As camera id and the marks themselves, each with the rig it counts with.
fn too_high(plan: &FloorPlan) -> Vec<(&str, Vec<(&CameraMark, Rig)>)> {
    plan.cameras
        .iter()
        .map(|camera| {
            let marks = (0..camera.marks.len())
                .filter(|&i| {
                    !is_camera_height_m(camera.marks[i].height_m, leg_rig(&camera.marks, i))
                })
                .map(|i| (&camera.marks[i], leg_rig(&camera.marks, i)))
                .collect();

            (camera.id.as_str(), marks)
        })
        .collect()
}

/// Refuses a plan `after` an edit in which a camera has more marks higher than their rig
/// allows than before: the edit lifted a mark or took the drone from one. Counted per camera,
/// so an old violation that an insert moves along the list is not new.
pub(crate) fn check_rig_heights(before: &FloorPlan, after: &FloorPlan) -> Result<(), ServiceError> {
    let known = too_high(before);
    let known_of = |id: &str| {
        known
            .iter()
            .find(|(known_id, _)| *known_id == id)
            .map_or(&[][..], |(_, marks)| marks.as_slice())
    };

    for (id, marks) in too_high(after) {
        let old = known_of(id);
        if marks.len() <= old.len() {
            continue;
        }

        // Either the edit lifted a mark, or it took the drone from a mark that stays high.
        let was_high = |height_m: f64| {
            before
                .camera(id)
                .is_some_and(|c| c.marks.iter().any(|m| m.height_m == height_m))
        };
        let new = marks.iter().find(|(m, _)| !was_high(m.height_m));

        return Err(match new {
            Some((mark, _)) => bad_mark(Field::Height, &mark.height_m.to_string()),
            // The rig of the mark that is too high only now, not of one that was before.
            None => {
                let lost = marks.iter().find(|m| !old.contains(m)).unwrap_or(&marks[0]);
                bad_mark(Field::Rig, lost.1.name())
            }
        });
    }

    Ok(())
}

fn set_pace(scope: &mut Scope<'_>, source: &Source, pace: Pace) -> Result<(), ServiceError> {
    let speed_m_s = pace.speed_m_s();
    if !(MIN_SPEED_M_S..=MAX_SPEED_M_S).contains(&speed_m_s) {
        return Err(bad_mark(Field::Pace, &speed_m_s.to_string()));
    }

    let (character, index) =
        figure_mark(scope, source).ok_or_else(|| bad_mark(Field::Source, ""))?;
    let before = index
        .checked_sub(1)
        .ok_or_else(|| bad_mark(Field::Pace, "first mark"))?;
    let marks = &scope
        .plan
        .figure(&character)
        .ok_or(ServiceError::Gone)?
        .marks;
    let (Some(prev), Some(mark)) = (marks.get(before), marks.get(index)) else {
        return Err(ServiceError::Gone);
    };

    // A way the figure does not walk (it appears there, or left before) has no pace (LH-26).
    let track = scope.plan.figure(&character).ok_or(ServiceError::Gone)?;
    if !walked_ways(track).get(index).copied().unwrap_or(false) {
        return Err(bad_mark(Field::Pace, "no way"));
    }

    // Arrive after the pause at the mark before and the walk along the way.
    let way_s = way_length_m(prev.at, (&mark.via, mark.curve), mark.at) / speed_m_s;
    let arrives_s = mark.at_s;
    let delta_s = arrival_s(prev.at_s, prev.hold_s, way_s) - arrives_s;

    timing(scope, source)?.shift_from(index, delta_s, Gazes::FromMark);

    Ok(())
}

/// What the fields of a mark show: `source` is a figure's mark, or a figure or camera for
/// its mark at the playhead. `None` for anything else.
pub(crate) fn mark_info(plan: &FloorPlan, time_s: f64, source: &Source) -> Option<MarkInfo> {
    match source {
        Source::Mark { character, index } => figure_info(plan.figure(character)?, *index),
        Source::Figure(character) => {
            let track = plan.figure(character)?;
            let index = current_index(track.marks.iter().map(|m| m.at_s), time_s)?;

            figure_info(track, index)
        }
        Source::Camera(_) | Source::CameraMark { .. } => {
            let (id, held) = camera_of(source)?;
            let marks = &plan.camera(id)?.marks;
            let index = held.or_else(|| current_index(marks.iter().map(|m| m.at_s), time_s))?;
            let mark = marks.get(index)?;
            let pace_m_s = index
                .checked_sub(1)
                .and_then(|before| marks.get(before))
                .and_then(|prev| {
                    pace_to(
                        (prev.at, prev.at_s + prev.hold_s),
                        (mark.at, (&mark.via, mark.curve), mark.at_s),
                    )
                });

            Some(MarkInfo {
                pose: None,
                arrival: None,
                departure: None,
                hold_s: mark.hold_s,
                height_m: Some(mark.height_m),
                tilt_deg: Some(mark.tilt_deg),
                rig: Some(mark.rig),
                lens_mm: mark.lens_mm,
                has_way: index > 0,
                pace_m_s,
                curve: (index > 0).then_some(mark.curve),
                carried_by: None,
            })
        }
        Source::ObjectMark { .. } | Source::Object(_) => object_info(plan, time_s, source),
        _ => None,
    }
}

/// The fields of an object's mark: its pause and who carries it (LH-24).
fn object_info(plan: &FloorPlan, time_s: f64, source: &Source) -> Option<MarkInfo> {
    let (object, index) = match source {
        Source::ObjectMark { object, index } => (object, *index),
        Source::Object(object) => {
            let track = plan.object_track(object)?;
            (
                object,
                current_index(track.marks.iter().map(|m| m.at_s), time_s)?,
            )
        }
        _ => return None,
    };
    let mark = plan.object_track(object)?.marks.get(index)?;

    Some(MarkInfo {
        pose: None,
        arrival: None,
        departure: None,
        hold_s: mark.hold_s,
        height_m: None,
        tilt_deg: None,
        rig: None,
        lens_mm: None,
        has_way: false,
        pace_m_s: None,
        curve: None,
        carried_by: mark.carried_by.clone(),
    })
}

/// The shape of the way `source` names: a mark, a figure or a camera (its mark at the
/// playhead) or a grip on the way (LH-108); `None` for anything else and for a first mark.
pub(crate) fn way_curve(plan: &FloorPlan, time_s: f64, source: &Source) -> Option<Curve> {
    let at = |marks: Vec<Curve>, index: usize| marks.get(index).copied().filter(|_| index > 0);

    match source {
        Source::FigureVia {
            character, index, ..
        } => at(
            plan.figure(character)?
                .marks
                .iter()
                .map(|m| m.curve)
                .collect(),
            *index,
        ),
        Source::CameraVia { camera, index, .. } => at(
            plan.camera(camera)?.marks.iter().map(|m| m.curve).collect(),
            *index,
        ),
        _ => mark_info(plan, time_s, source)?.curve,
    }
}

fn figure_info(track: &FigureTrack, index: usize) -> Option<MarkInfo> {
    let mark = track.marks.get(index)?;
    let has_way = walked_ways(track).get(index).copied().unwrap_or(false);
    let pace_m_s = index
        .checked_sub(1)
        .filter(|_| has_way)
        .and_then(|before| track.marks.get(before))
        .and_then(|prev| {
            pace_to(
                (prev.at, prev.at_s + prev.hold_s),
                (mark.at, (&mark.via, mark.curve), mark.at_s),
            )
        });

    Some(MarkInfo {
        pose: Some(mark.pose),
        arrival: Some(mark.arrival),
        departure: Some(mark.departure),
        hold_s: mark.hold_s,
        height_m: None,
        tilt_deg: None,
        rig: None,
        lens_mm: None,
        has_way,
        pace_m_s,
        curve: has_way.then_some(mark.curve),
        carried_by: None,
    })
}

/// Speed of the way from where and when a mark is left to the next mark's place, bend and
/// arrival; `None` when the way takes no time.
fn pace_to(leave: (Point, f64), arrive: (Point, (&[Point], Curve), f64)) -> Option<f64> {
    let walk_s = arrive.2 - leave.1;
    if walk_s <= 0.0 {
        return None;
    }

    Some(way_length_m(leave.0, arrive.1, arrive.0) / walk_s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Language;

    #[test]
    fn walk_takes_distance_over_pace() {
        let from = Point::new(0.0, 0.0);
        let to = Point::new(3.0, 4.0);

        assert_eq!(walk_s(from, to), 5.0 / WALK_SPEED_M_S);
        assert_eq!(walk_s(from, from), 0.0);
    }

    #[test]
    fn arrival_adds_hold_and_way() {
        assert_eq!(arrival_s(2.0, 1.5, 3.0), 6.5);
        assert_eq!(arrival_s(2.0, 0.0, 0.0), 2.0);
    }

    #[test]
    fn pace_names_read_back() {
        for pace in Pace::ALL {
            assert_eq!(Pace::from_name(pace.name()), Some(pace));
        }
        assert_eq!(Pace::from_name("crawl"), None);
    }

    /// The mark card shows `pace.<name>` and sends the name back.
    #[test]
    fn every_pace_has_a_text_in_both_languages() {
        for pace in Pace::ALL {
            let key = format!("pace.{}", pace.name());
            for language in [Language::German, Language::English] {
                assert_ne!(language.text(&key), key);
            }
        }
    }

    /// The mark card shows `rig.<name>` and sends the name back.
    #[test]
    fn every_rig_has_a_text_in_both_languages() {
        for rig in Rig::ALL {
            let key = format!("rig.{}", rig.name());
            for language in [Language::German, Language::English] {
                assert_ne!(language.text(&key), key);
            }
        }
    }
}
