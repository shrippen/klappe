//! The display list as `KanteShapeCanvas` shapes: Stellprobe's roles become Kante colour names
//! and line styles. No geometry here (agent.md): positions come as they are.

use std::path::Path;

use klappe_services::{
    look, Area, Dash, DisplayList, Hue, Item, Point, Role, Shape, Source, NOTE_TEXT_M,
};
use serde_json::{json, Value};

use crate::fileurl;

mod height;
mod key;
mod picture;
mod sweep;

use height::height_shape;
pub use height::HeightTexts;
pub use key::{grip_tip, key, parse_key, ElementKind, ParsedKey};
pub use picture::{frame_json, ppm, Palette, IMAGE_FORMAT};
use sweep::sweep_shape;
pub use sweep::Sweep;

/// Radius of the points of the scale gesture on the plan.
const GUIDE_POINT_RADIUS_M: f64 = 0.15;

/// How a role is drawn: Kante colour name, line style, fill.
struct Style {
    label: &'static str,
    stroke: &'static str,
    fill: &'static str,
}

const SOLID: &str = "solid";
const DASHED: &str = "dashed";
const DOTTED: &str = "dotted";

/// Stellprobe says what a role looks like; this says it in Kante's words.
fn style(role: Role) -> Style {
    let look = look(role);

    Style {
        label: hue_name(look.hue),
        stroke: stroke_of(look.line),
        fill: fill_of(look.area),
    }
}

fn hue_name(hue: Hue) -> &'static str {
    match hue {
        Hue::Ground => "ground",
        Hue::Text => "text",
        Hue::Muted => "muted",
        Hue::Accent => "accent",
        Hue::Surface => "surface",
        Hue::Color(c) => c.name(),
    }
}

fn stroke_of(dash: Dash) -> &'static str {
    match dash {
        Dash::Solid => SOLID,
        Dash::Dashed => DASHED,
        Dash::Dotted => DOTTED,
    }
}

fn fill_of(area: Area) -> &'static str {
    match area {
        Area::None => "none",
        Area::Tint => "tint",
        Area::Solid => SOLID,
    }
}

fn flat(points: &[Point]) -> Vec<f64> {
    points.iter().flat_map(|p| [p.x_m, p.y_m]).collect()
}

/// A `file://` URL for `file` (relative to the project folder `dir`): the canvas wants an
/// absolute URL.
fn file_url(dir: &Path, file: &str) -> String {
    let joined = dir.join(file);
    let absolute = std::path::absolute(&joined).unwrap_or(joined);

    fileurl::from_path(&absolute)
}

fn image(dir: &Path, shape: &Shape) -> Option<Value> {
    let Shape::Image {
        file,
        at,
        width_m,
        depth_m,
        rotation_deg,
        opacity,
    } = shape
    else {
        return None;
    };

    Some(json!({
        "kind": "image",
        "source": file_url(dir, file),
        "points": flat(&[*at]),
        "width": width_m,
        "height": depth_m,
        "rotation": rotation_deg,
        "opacity": opacity,
        "key": "",
    }))
}

/// How far a note's card is turned: its top edge's bearing, clockwise on screen. The caption
/// turns by it, so the text stays in the card.
fn card_deg(shape: &Shape) -> f64 {
    let Shape::Polygon { points } = shape else {
        return 0.0;
    };
    let [first, second, ..] = points.as_slice() else {
        return 0.0;
    };

    first.bearing_deg(*second)
}

/// How far above the ring around a camera its VFX tag is put in the window, in metres.
const VFX_TAG_RISE_M: f64 = 0.3;

fn shape(
    dir: &Path,
    item: &Item,
    strength: f64,
    selected: &dyn Fn(&Source) -> bool,
) -> Option<Value> {
    if let Some(mut image) = image(dir, &item.shape) {
        image["opacity"] = json!(image["opacity"].as_f64().unwrap_or(FULL_STRENGTH) * strength);
        return Some(image);
    }

    let look = style(item.role);
    // A path has no area to fill, however its role is drawn (a cone as an outline, D-48).
    let fill = match item.shape {
        Shape::Polyline { .. } => "none",
        _ => look.fill,
    };
    let (kind, points, radius, width) = match &item.shape {
        Shape::Line { from, to, width_m } => ("line", flat(&[*from, *to]), 0.0, *width_m),
        Shape::Polyline { points } => ("polyline", flat(points), 0.0, 0.0),
        Shape::Polygon { points } => ("polygon", flat(points), 0.0, 0.0),
        // The window sets a caption right of a circle, at a metre scale: a VFX tag goes to a
        // point above the ring around the body instead, where it clears body and name.
        Shape::Circle { center, radius_m } if item.role == Role::VfxTag => {
            let above = Point::new(center.x_m, center.y_m - radius_m - VFX_TAG_RISE_M);

            ("circle", flat(&[above]), 0.0, 0.0)
        }
        Shape::Circle { center, radius_m } => ("circle", flat(&[*center]), *radius_m, 0.0),
        Shape::Image { .. } => return None,
    };

    Some(json!({
        "kind": kind,
        "points": points,
        "radius": radius,
        "width": width,
        "label": look.label,
        "stroke": look.stroke,
        "fill": fill,
        "text": item.label.clone().unwrap_or_default(),
        "textAnchor": if item.role == Role::Note { "topLeft" } else { "center" },
        "captionSize": if item.role == Role::Note { NOTE_TEXT_M } else { 0.0 },
        "textRotation": if item.role == Role::Note { card_deg(&item.shape) } else { 0.0 },
        "key": item.source.as_ref().map(key).unwrap_or_default(),
        "selected": item.source.as_ref().is_some_and(selected),
        "opacity": strength,
    }))
}

/// The points picked so far for a scale or an area, and the line or path between them: a
/// preview on top of the plan. Not part of the project.
fn guide(points: &[Point]) -> Vec<Value> {
    let mut shapes = Vec::new();

    if let [from, to] = points {
        shapes.push(json!({
            "kind": "line", "points": flat(&[*from, *to]), "radius": 0.0, "width": 0.0,
            "label": "focus", "stroke": DASHED, "fill": "none", "text": "", "key": "",
        }));
    }
    if points.len() > 2 {
        shapes.push(json!({
            "kind": "polyline", "points": flat(points), "radius": 0.0, "width": 0.0,
            "label": "focus", "stroke": DASHED, "fill": "none", "text": "", "key": "",
        }));
    }
    for point in points {
        shapes.push(json!({
            "kind": "circle", "points": flat(&[*point]), "radius": GUIDE_POINT_RADIUS_M,
            "width": 0.0, "label": "focus", "stroke": SOLID, "fill": "solid", "text": "",
            "key": "",
        }));
    }

    shapes
}

/// A measurement on the plan: its points (one or two) and, with two, the length as text.
pub struct Measure {
    pub points: Vec<Point>,
    pub caption: String,
}

/// The measuring tool's dashed line with a dot at each end, the length written on it. Not
/// part of the project.
fn measure_shapes(measure: &Measure) -> Vec<Value> {
    let mut shapes = guide(&measure.points);

    // `guide` puts the line first, when there is one; else the caption sits on the one dot.
    if let Some(first) = shapes.first_mut() {
        first["text"] = json!(measure.caption);
    }

    shapes
}

/// An item drawn at its own colour.
const FULL_STRENGTH: f64 = 1.0;

/// The display list with how strongly each item is drawn (LH-15): 1 full, less paler.
#[derive(Clone, Copy)]
pub struct Faded<'a> {
    list: &'a DisplayList,
    /// One per item, in the list's order; an item without one is full.
    fades: &'a [f64],
}

impl<'a> Faded<'a> {
    pub fn new(list: &'a DisplayList, fades: &'a [f64]) -> Self {
        Self { list, fades }
    }

    /// Every item at full strength.
    #[cfg(test)]
    pub fn full(list: &'a DisplayList) -> Self {
        Self::new(list, &[])
    }

    fn strength(&self, index: usize) -> f64 {
        self.fades.get(index).copied().unwrap_or(FULL_STRENGTH)
    }
}

/// `{ width, depth, shapes: [...] }` for the canvas; `selected` marks the shot's camera.
/// `dir` is the project folder the image files lie in; `picked` the points of a scale in
/// progress, `marquee` the box or lasso being pulled up, `measure` the measurement on screen.
pub fn shapes_json(
    drawn: Faded<'_>,
    dir: &Path,
    selected: &dyn Fn(&Source) -> bool,
    picked: &[Point],
    marquee: Option<&Sweep>,
    measure: Option<&Measure>,
    heights: &HeightTexts,
) -> String {
    let list = drawn.list;
    let mut shapes: Vec<Value> = list
        .items
        .iter()
        .enumerate()
        .filter_map(|(n, i)| match i.role {
            Role::Height { cm } => height_shape(i, cm, heights).map(|mut caption| {
                caption["opacity"] = json!(drawn.strength(n));
                caption
            }),
            Role::WallLength { cm } => height_shape(i, Some(cm), heights).map(|mut caption| {
                caption["opacity"] = json!(drawn.strength(n));
                caption
            }),
            // A drone's mark says its height, a figure's mark its pose (LH-22).
            Role::CameraMark {
                height_m: Some(_), ..
            }
            | Role::Mark(..) => shape(dir, i, drawn.strength(n), selected).map(|mut mark| {
                let caption = i.caption(heights.unit(), heights.poses());
                mark["text"] = json!(caption.unwrap_or_default());
                mark
            }),
            _ => shape(dir, i, drawn.strength(n), selected),
        })
        .collect();
    shapes.extend(guide(picked));
    shapes.extend(marquee.map(sweep_shape));
    shapes.extend(measure.map(measure_shapes).unwrap_or_default());

    json!({ "width": list.width_m, "depth": list.depth_m, "shapes": shapes }).to_string()
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod perf;
