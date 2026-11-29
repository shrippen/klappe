//! The cameras of the plan: view cone, path, body, the tag of its VFX shots (LH-127), and for the
//! window its numbered marks and the tag with its shots (D-48).

use klappe_model::{leg_rig, Camera, FloorPlan, Point, Rig, Shot};

use super::{
    cone, nose, Aids, Detail, Item, Role, Shape, Source, BODY_RADIUS_M, FULL_OPACITY,
    MARK_RADIUS_M, NOSE_M,
};
use crate::motion::{camera_at, path};
use crate::optics::{frustum, horizontal_fov_deg, lens_at};
use crate::rig::{rig_dash, rig_runs};

/// How far the tag's point lies below the camera's wedge; the caption starts right of it.
const TAG_DROP_M: f64 = 0.15;
/// Between the numbers of a camera's shots.
const SHOT_JOIN: &str = " · ";
const VFX_WORD: &str = "VFX";

pub(super) fn camera_items(
    plan: &FloorPlan,
    t_s: f64,
    reach_m: f64,
    detail: Detail,
    vfx: &[String],
    items: &mut Vec<Item>,
) {
    for camera in &plan.cameras {
        let source = Some(Source::Camera(camera.id.clone()));

        for run in rig_runs(&camera.marks) {
            items.push(Item {
                role: Role::CameraPath {
                    dash: rig_dash(run[1].rig),
                },
                shape: Shape::Polyline {
                    points: path(run.iter().map(|m| (m.at, m.via.as_slice(), m.curve))),
                },
                label: None,
                source: source.clone(),
                opacity: FULL_OPACITY,
            });
        }

        camera_mark_items(camera, detail.aids, source.clone(), items);

        let Some(place) = camera_at(camera, t_s) else {
            continue;
        };
        let fov = horizontal_fov_deg(camera.sensor, lens_at(camera, &plan.shots, t_s));
        let view = frustum(place.at, place.facing_deg, fov, reach_m);

        items.push(Item {
            role: Role::Frustum,
            shape: cone(view.to_vec(), detail.cones),
            label: None,
            source: source.clone(),
            opacity: FULL_OPACITY,
        });
        items.push(Item {
            role: Role::Camera,
            shape: Shape::Polygon {
                points: nose(place.at, place.facing_deg, BODY_RADIUS_M),
            },
            label: Some(camera.label.clone()),
            source: source.clone(),
            opacity: FULL_OPACITY,
        });

        items.extend(vfx_tag(plan, camera, vfx, place.at, source.clone()));
        if detail.aids == Aids::On {
            items.extend(shot_tag(plan, camera, place.at, source));
        }
    }
}

/// The numbered marks of a camera that has a way: one mark is the camera's own place, and
/// numbering it would only be noise. The path between them is drawn by the caller. A drone's
/// mark also says its height, "2 · 35 m"; on paper, where marks are not numbered, "35 m" (D-60).
fn camera_mark_items(camera: &Camera, aids: Aids, source: Option<Source>, items: &mut Vec<Item>) {
    let numbered = aids == Aids::On && camera.marks.len() >= 2;

    for (index, mark) in camera.marks.iter().enumerate() {
        let height = (leg_rig(&camera.marks, index) == Rig::Drone)
            .then(|| format!("{:.0} m", mark.height_m));
        let number = index + 1;
        let label = match (numbered, height) {
            (true, Some(height)) => format!("{number}{SHOT_JOIN}{height}"),
            (true, None) => number.to_string(),
            (false, Some(height)) => height,
            (false, None) => continue,
        };

        items.push(Item {
            role: Role::CameraMark,
            shape: Shape::Circle {
                center: mark.at,
                radius_m: MARK_RADIUS_M,
            },
            label: Some(label),
            source: source.clone(),
            opacity: FULL_OPACITY,
        });
    }
}

/// The numbers of the shots shot with `camera`, as the shot list shows them, below its body at
/// `at`; none when no shot uses it.
fn shot_tag(plan: &FloorPlan, camera: &Camera, at: Point, source: Option<Source>) -> Option<Item> {
    let numbers: Vec<&str> = plan
        .shots
        .iter()
        .filter(|s| s.camera == camera.id && !s.number.is_empty())
        .map(|s| s.number.as_str())
        .collect();
    if numbers.is_empty() {
        return None;
    }

    let text = numbers.join(SHOT_JOIN);
    let below = Point::new(at.x_m, at.y_m + BODY_RADIUS_M + NOSE_M + TAG_DROP_M);

    Some(Item {
        role: Role::ShotTag,
        shape: Shape::Circle {
            center: below,
            radius_m: 0.0,
        },
        label: Some(text),
        source,
        opacity: FULL_OPACITY,
    })
}

/// "VFX" and the numbers of the shots shot with `camera` that ask for VFX, on a ring around its
/// body at `at`; none when no such shot uses it. The surface sets the caption off the ring in its
/// own units: above it on paper, in points; the window has no points here, see `plan.rs`.
fn vfx_tag(
    plan: &FloorPlan,
    camera: &Camera,
    vfx: &[String],
    at: Point,
    source: Option<Source>,
) -> Option<Item> {
    let numbers: Vec<&str> = plan
        .shots
        .iter()
        .filter(|s| s.camera == camera.id && asks_vfx(s, vfx) && !s.number.is_empty())
        .map(|s| s.number.as_str())
        .collect();
    if numbers.is_empty() {
        return None;
    }

    let text = format!("{VFX_WORD} {}", numbers.join(SHOT_JOIN));

    Some(Item {
        role: Role::VfxTag,
        shape: Shape::Circle {
            center: at,
            radius_m: BODY_RADIUS_M + NOSE_M,
        },
        label: Some(text),
        source,
        opacity: FULL_OPACITY,
    })
}

/// Whether the shot asks for VFX: an effect, or a need on a point of the checklist in use.
fn asks_vfx(shot: &Shot, vfx: &[String]) -> bool {
    !shot.vfx.effect.is_empty() || shot.vfx.needs.iter().any(|id| vfx.contains(id))
}
