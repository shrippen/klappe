//! The cameras of the plan: view cone, path, body, the tag of its VFX shots (LH-127), and for the
//! window its numbered marks and the tag with its shots (D-48).

use klappe_model::{Camera, FloorPlan, Point};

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
/// The VFX tag's point lies this far above the body's top, so its caption, which hangs below
/// the point, stands over the camera and clear of its name (right of the body) and of the shot
/// tag (below it).
const VFX_RISE_M: f64 = 0.3;
const VFX_WORD: &str = "VFX";

pub(super) fn camera_items(
    plan: &FloorPlan,
    t_s: f64,
    reach_m: f64,
    detail: Detail,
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

        if detail.aids == Aids::On {
            camera_mark_items(camera, source.clone(), items);
        }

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

        items.extend(vfx_tag(plan, camera, place.at, source.clone()));
        if detail.aids == Aids::On {
            items.extend(shot_tag(plan, camera, place.at, source));
        }
    }
}

/// The numbered marks of a camera that has a way: one mark is the camera's own place, and
/// numbering it would only be noise. The path between them is drawn by the caller.
fn camera_mark_items(camera: &Camera, source: Option<Source>, items: &mut Vec<Item>) {
    if camera.marks.len() < 2 {
        return;
    }

    for (index, mark) in camera.marks.iter().enumerate() {
        items.push(Item {
            role: Role::CameraMark,
            shape: Shape::Circle {
                center: mark.at,
                radius_m: MARK_RADIUS_M,
            },
            label: Some((index + 1).to_string()),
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

/// "VFX" and the numbers of the shots shot with `camera` that ask for VFX, above its body at
/// `at`; none when no such shot uses it. The same on screen and on paper.
fn vfx_tag(plan: &FloorPlan, camera: &Camera, at: Point, source: Option<Source>) -> Option<Item> {
    let numbers: Vec<&str> = plan
        .shots
        .iter()
        .filter(|s| s.camera == camera.id && s.vfx.is_set() && !s.number.is_empty())
        .map(|s| s.number.as_str())
        .collect();
    if numbers.is_empty() {
        return None;
    }

    let text = format!("{VFX_WORD} {}", numbers.join(SHOT_JOIN));
    let above = Point::new(at.x_m, at.y_m - BODY_RADIUS_M - NOSE_M - VFX_RISE_M);

    Some(Item {
        role: Role::VfxTag,
        shape: Shape::Circle {
            center: above,
            radius_m: 0.0,
        },
        label: Some(text),
        source,
        opacity: FULL_OPACITY,
    })
}
