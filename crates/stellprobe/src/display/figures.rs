//! The figures of a plan: ways, marks with their signs, bodies and the facing wedge.

use klappe_model::{
    Arrival, Departure, FigureColor, FigureTrack, FloorPlan, Mark, Point, Project, SetPlan,
};

use crate::figure::{body_radius_m, group_dots, GROUP_DOT_RADIUS_M, GROUP_RADIUS_M};
use crate::gaze::figure_placed;
use crate::motion::{figure_opacity_at, path, walked_ways};

use super::{
    Item, Role, Shape, Source, CHEVRON_DEG, FULL_OPACITY, MARK_RADIUS_M, NOSE_HALF_DEG, NOSE_M,
    SIGN_ARM_M, SIGN_GAP_M,
};

/// The way of a figure and its numbered marks.
fn way_items(
    set: &SetPlan,
    plan: &FloorPlan,
    track: &FigureTrack,
    color: FigureColor,
    items: &mut Vec<Item>,
) {
    // A way the figure does not walk (to a mark it appears at, or after it left) is not
    // drawn: the path breaks there (LH-26).
    let walked = walked_ways(track);
    let marks: Vec<_> = track.marks.iter().zip(&walked).collect();
    for way in marks.chunk_by(|_, (_, walked)| **walked) {
        if way.len() < 2 {
            continue;
        }

        items.push(Item {
            role: Role::FigurePath(color),
            shape: Shape::Polyline {
                points: path(way.iter().map(|(m, _)| (m.at, m.via.as_slice(), m.curve))),
            },
            label: None,
            source: Some(Source::Figure(track.character.clone())),
            opacity: FULL_OPACITY,
        });
    }

    // Numbered marks 1, 2, 3 …, with a chevron towards an appearing one and away from a
    // leaving one.
    for (index, mark) in track.marks.iter().enumerate() {
        let source = Some(Source::Mark {
            character: track.character.clone(),
            index,
        });
        let facing_deg = figure_placed(set, plan, track, mark.at_s).map_or(0.0, |p| p.facing_deg);
        items.extend(sign_items(mark, facing_deg, color, &source));
        items.push(Item {
            role: Role::Mark(color, mark.pose),
            shape: Shape::Circle {
                center: mark.at,
                radius_m: MARK_RADIUS_M,
            },
            label: Some((index + 1).to_string()),
            source,
            opacity: FULL_OPACITY,
        });
    }
}

pub(super) fn figure_items(
    project: &Project,
    set: &SetPlan,
    plan: &FloorPlan,
    t_s: f64,
    items: &mut Vec<Item>,
) {
    for track in &plan.figures {
        let Some(character) = project.character(&track.character) else {
            continue;
        };
        let color = character.color;

        way_items(set, plan, track, color, items);

        let Some(place) = figure_placed(set, plan, track, t_s) else {
            continue;
        };
        let opacity = figure_opacity_at(track, t_s);
        if opacity <= 0.0 {
            continue;
        }
        let source = Some(Source::Figure(track.character.clone()));
        let radius_m = body_radius_m(character);
        items.push(Item {
            role: Role::Figure(color),
            shape: Shape::Polygon {
                points: nose(place.at, place.facing_deg, radius_m),
            },
            label: None,
            source: source.clone(),
            opacity,
        });
        items.push(Item {
            role: Role::Figure(color),
            shape: Shape::Circle {
                center: place.at,
                radius_m,
            },
            label: Some(character.title()),
            source: source.clone(),
            opacity,
        });

        // Dots inside the body mark a group; a click on one still takes the whole group.
        if character.group.is_none() {
            continue;
        }
        let scale = radius_m / GROUP_RADIUS_M;
        for center in group_dots(place.at, scale) {
            items.push(Item {
                role: Role::GroupDot,
                shape: Shape::Circle {
                    center,
                    radius_m: GROUP_DOT_RADIUS_M * scale,
                },
                label: None,
                source: source.clone(),
                opacity,
            });
        }
    }
}

/// The chevrons of a mark (LH-26): one behind the ring pointing at it where the figure
/// appears, one in front pointing away from it where it leaves, along the figure's facing
/// (`facing_deg`) at the mark's time.
fn sign_items(
    mark: &Mark,
    facing_deg: f64,
    color: FigureColor,
    source: &Option<Source>,
) -> Vec<Item> {
    let mut signs = Vec::new();
    let heading = facing_deg.to_radians();
    let at = |reach_m: f64| {
        Point::new(
            mark.at.x_m + reach_m * heading.cos(),
            mark.at.y_m + reach_m * heading.sin(),
        )
    };
    let tips = [
        (
            mark.arrival == Arrival::Appear,
            -(MARK_RADIUS_M + SIGN_GAP_M),
        ),
        (
            mark.departure == Departure::Leave,
            MARK_RADIUS_M + SIGN_GAP_M + SIGN_ARM_M,
        ),
    ];

    for (shown, reach_m) in tips {
        if !shown {
            continue;
        }

        signs.push(Item {
            role: Role::Mark(color, mark.pose),
            shape: Shape::Polyline {
                points: chevron(at(reach_m), facing_deg),
            },
            label: None,
            source: source.clone(),
            opacity: FULL_OPACITY,
        });
    }

    signs
}

/// A `>` pointing where `facing_deg` says, its tip at `tip`.
fn chevron(tip: Point, facing_deg: f64) -> Vec<Point> {
    let arm = |deg: f64| {
        let a = deg.to_radians();
        Point::new(
            tip.x_m - SIGN_ARM_M * a.cos(),
            tip.y_m - SIGN_ARM_M * a.sin(),
        )
    };

    vec![
        arm(facing_deg - CHEVRON_DEG),
        tip,
        arm(facing_deg + CHEVRON_DEG),
    ]
}

/// A wedge in front of a body of `radius_m`, pointing where it faces.
pub(super) fn nose(at: Point, facing_deg: f64, radius_m: f64) -> Vec<Point> {
    let point = |deg: f64, r: f64| {
        let a = deg.to_radians();
        Point::new(at.x_m + r * a.cos(), at.y_m + r * a.sin())
    };

    vec![
        point(facing_deg - NOSE_HALF_DEG, radius_m),
        point(facing_deg, radius_m + NOSE_M),
        point(facing_deg + NOSE_HALF_DEG, radius_m),
    ]
}
