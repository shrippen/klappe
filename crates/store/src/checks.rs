//! The checks of a loaded set and register: what a project's files may hold; refused values do
//! not load.

use std::collections::HashSet;
use std::path::Path;

use klappe_model::{
    gazes_fault, is_floor_offset_m, is_image_opacity, is_object_height_m, is_object_size_m,
    is_opening_width_m, is_outline, Binding, Location, ObjectShape, Opening, Scene, MAX_OBJECT_M,
    MIN_IMAGE_OPACITY, MIN_OBJECT_M, NOTE_MIN_WIDTH_M,
};

use crate::photos::is_photo_path;
use crate::{is_image_path, sun, team, StoreError, IMAGES_DIR};

/// The sets of `locations`: their openings and heights.
pub(super) fn check_sets(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    check_openings(path, locations)?;
    check_outlines(path, locations)?;
    check_notes(path, locations)?;
    check_images(path, locations)?;
    sun::check_sites(path, locations)?;
    check_photos(path, locations)?;
    check_times(path, locations)?;
    check_heights(path, locations)
}

/// A photo is a JPEG of `fotos/`, never a path out of the project.
fn check_photos(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    for location in locations {
        if let Some(file) = location.photos.iter().find(|f| !is_photo_path(f)) {
            return Err(StoreError::Parse {
                path: path.to_path_buf(),
                message: format!("{}: {file} is no photo of fotos/", location.id),
            });
        }
    }

    Ok(())
}

/// A location's blocked times are spans of days and hours.
fn check_times(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    for location in locations {
        team::check_blocked(&location.id, &location.blocked).map_err(|message| {
            StoreError::Parse {
                path: path.to_path_buf(),
                message,
            }
        })?;
    }

    Ok(())
}

/// A note's card is at least as wide as a drag of its grip allows (LH-16), and finite: an
/// endless width could never be saved again.
fn check_notes(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    for location in locations {
        for note in &location.set.notes {
            if !note.id.starts_with(NOTE_ID_PREFIX) {
                return Err(StoreError::Parse {
                    path: path.to_path_buf(),
                    message: format!(
                        "{}: note id {} does not start with {NOTE_ID_PREFIX}",
                        location.id, note.id
                    ),
                });
            }
            let bound = note.bound.as_deref();
            if !bound.is_none_or(|b| matches!(Binding::parse(b), Some(Binding::Object(_)))) {
                return Err(StoreError::Parse {
                    path: path.to_path_buf(),
                    message: format!(
                        "{}: note {} is bound to {bound:?}, not an object",
                        location.id, note.id
                    ),
                });
            }
            if note.width_m.is_finite() && note.width_m >= NOTE_MIN_WIDTH_M {
                continue;
            }

            return Err(StoreError::Parse {
                path: path.to_path_buf(),
                message: format!(
                    "{}: note {} is {} m wide, not a finite width of at least {NOTE_MIN_WIDTH_M} m",
                    location.id, note.id, note.width_m
                ),
            });
        }
    }

    Ok(())
}

/// Notes of a location are `n<k>` and labels of a plan `t<k>`: `Source::Note` names either by id,
/// and a scene may move to another location, so the two must never be equal.
const NOTE_ID_PREFIX: char = 'n';
const LABEL_ID_PREFIX: char = 't';

/// A plan's labels (LH-118) are as wide as a note's card, have ids of their own in the plan, and
/// are bound to a figure or a mark (`figure:<id>`, `mark:<id>:<index>`); an object's label is a
/// note of the set.
pub(super) fn check_labels(path: &Path, scenes: &[Scene]) -> Result<(), StoreError> {
    let parse = |message: String| StoreError::Parse {
        path: path.to_path_buf(),
        message,
    };

    for scene in scenes {
        for plan in &scene.plans {
            let at = format!("{}/{}", scene.id, plan.id);
            let mut seen = HashSet::new();

            for label in &plan.labels {
                if !label.width_m.is_finite() || label.width_m < NOTE_MIN_WIDTH_M {
                    return Err(parse(format!(
                        "{at}: label {} is {} m wide, not a finite width of at least {NOTE_MIN_WIDTH_M} m",
                        label.id, label.width_m
                    )));
                }
                if !seen.insert(label.id.as_str()) {
                    return Err(parse(format!("{at}: label id {} is used twice", label.id)));
                }
                if !label.id.starts_with(LABEL_ID_PREFIX) {
                    return Err(parse(format!(
                        "{at}: label id {} does not start with {LABEL_ID_PREFIX}",
                        label.id
                    )));
                }
                if !label.bound.as_deref().is_none_or(is_plan_binding) {
                    return Err(parse(format!(
                        "{at}: label {} is bound to {:?}, not an element of the plan",
                        label.id, label.bound
                    )));
                }
            }
        }
    }

    Ok(())
}

/// A figure's gazes (D-64) are in order of time, finite and within the bounds of the plan.
pub(super) fn check_gazes(path: &Path, scenes: &[Scene]) -> Result<(), StoreError> {
    for scene in scenes {
        for plan in &scene.plans {
            for track in &plan.figures {
                let Some(fault) = gazes_fault(&track.gaze) else {
                    continue;
                };

                return Err(StoreError::Parse {
                    path: path.to_path_buf(),
                    message: format!(
                        "{}/{}: gaze of {} is not usable ({fault:?}): times in order, finite, within the set",
                        scene.id, plan.id, track.character
                    ),
                });
            }
        }
    }

    Ok(())
}

/// A shot's picture (LH-74) is a file of `bilder/`, never one outside the project.
pub(super) fn check_shot_images(path: &Path, scenes: &[Scene]) -> Result<(), StoreError> {
    let shots = scenes.iter().flat_map(|s| &s.plans).flat_map(|p| &p.shots);

    for shot in shots {
        let Some(image) = shot.image.as_deref().filter(|f| !is_image_path(f)) else {
            continue;
        };

        return Err(StoreError::Parse {
            path: path.to_path_buf(),
            message: format!(
                "shot {}: image {image} is not a file of {IMAGES_DIR}/",
                shot.id
            ),
        });
    }

    Ok(())
}

/// Whether `bound` is what a plan's label has: a figure, a camera, a lamp or a mark of one
/// (`klappe_model::Binding`), not an object.
fn is_plan_binding(bound: &str) -> bool {
    Binding::parse(bound).is_some_and(|b| b.is_plan())
}

/// An image (LH-18) has a width a drag of its grip allows and the plan can draw: finite, within
/// the object limits; and an opacity the card allows.
fn check_images(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    for location in locations {
        for image in &location.set.images {
            let bad = |message: String| StoreError::Parse {
                path: path.to_path_buf(),
                message: format!("{}: image {} {message}", location.id, image.id),
            };

            if !is_object_size_m(image.width_m) {
                return Err(bad(format!(
                    "is {} m wide, not a width between {MIN_OBJECT_M} m and {MAX_OBJECT_M} m",
                    image.width_m
                )));
            }
            if !is_image_opacity(image.opacity) {
                return Err(bad(format!(
                    "has opacity {}, not one between {MIN_IMAGE_OPACITY} and 1",
                    image.opacity
                )));
            }
        }
    }

    Ok(())
}

/// A free form (LH-92) has an outline an edit would accept: three or more finite points
/// round an area.
fn check_outlines(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    for location in locations {
        for object in &location.set.objects {
            let ObjectShape::Polygon { points } = &object.shape else {
                continue;
            };
            if is_outline(points) {
                continue;
            }

            return Err(StoreError::Parse {
                path: path.to_path_buf(),
                message: format!(
                    "{}: free form {} has {} points that enclose no usable area",
                    location.id,
                    object.id,
                    points.len()
                ),
            });
        }
    }

    Ok(())
}

/// An opening is a gap with a width, somewhere along its wall; `path` names the folder in the
/// message.
fn check_openings(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    for location in locations {
        let openings = location.set.walls.iter().flat_map(|w| &w.openings);

        for opening in openings {
            if is_opening_width_m(opening.width_m) && opening.at_m.is_finite() {
                continue;
            }

            return Err(StoreError::Parse {
                path: path.to_path_buf(),
                message: format!(
                    "{}: opening of {} m at {} m is not usable",
                    location.id, opening.width_m, opening.at_m
                ),
            });
        }
    }

    Ok(())
}

/// Heights an edit would refuse (LH-90, LH-91): a room, wall or head is not under the least height; a sill
/// or underside starts at the floor or above; a sill lies below its head.
fn check_heights(path: &Path, locations: &[Location]) -> Result<(), StoreError> {
    for location in locations {
        let set = &location.set;
        let walls = set.walls.iter().map(|w| w.height_m);
        let tops = std::iter::once(Some(set.wall_height_m)).chain(walls);
        let tops_ok = tops.flatten().all(is_object_height_m);
        let bases_ok = set
            .objects
            .iter()
            .filter_map(|o| o.base_m)
            .all(is_floor_offset_m);
        let openings_ok = set
            .walls
            .iter()
            .flat_map(|w| &w.openings)
            .all(opening_heights_ok);
        if tops_ok && bases_ok && openings_ok {
            continue;
        }

        return Err(StoreError::Parse {
            path: path.to_path_buf(),
            message: format!("{}: a height of the set is not usable", location.id),
        });
    }

    Ok(())
}

fn opening_heights_ok(opening: &Opening) -> bool {
    let (sill_m, head_m) = opening.sill_head_m();

    is_floor_offset_m(sill_m) && is_object_height_m(head_m) && sill_m < head_m
}
