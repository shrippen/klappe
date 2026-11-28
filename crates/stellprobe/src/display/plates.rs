//! The plate behind a caption (D-48): a rectangle in the plan's ground colour, so names and
//! measures stay readable over cones and tinted objects.
//!
//! The window sets a caption in model units (`CAPTION_M`, it scales with the plan like a note's
//! text) and `KanteShapeCanvas` lays it out by fixed rules, which the numbers below follow:
//!
//! ```text
//!   circle caption:  ●┤gap├ text         polygon caption:   ┌──────┐
//!                     anchor = circle's right edge           │ text │ centred on the box
//! ```

use klappe_model::Point;

use super::{Item, Role, Shape};

/// Font size of a plated caption, in metres.
pub const CAPTION_M: f64 = 0.3;
/// Average width of a character, in font sizes.
const CHAR_EM: f64 = 0.6;
/// The canvas's gap between a circle's edge and its caption, in font sizes.
const GAP_EM: f64 = 0.3;
/// The canvas's line pitch, in font sizes.
const LINE_EM: f64 = 1.25;
/// How far the canvas sets a caption's middle above its anchor, in font sizes.
const LIFT_EM: f64 = 0.15;
/// The plate's margin around the text, in font sizes.
const PAD_EM: f64 = 0.3;
/// A measure such as "6,61 m" ends in a space and the unit.
const UNIT_CHARS: usize = 2;
/// "Höhe ?" and its English counterpart, at most.
const MISSING_CHARS: usize = 8;
const CM_PER_M: f64 = 100.0;

/// Whether the caption of an item of `role` gets a plate.
pub fn plated(role: Role) -> bool {
    matches!(
        role,
        Role::Figure(_)
            | Role::Object
            | Role::Light
            | Role::Camera
            | Role::Height { .. }
            | Role::ShotTag
            | Role::WallLength { .. }
    )
}

/// The plates of every plated caption of `items`, to lie over the cones and bodies listed so
/// far and under the captions the canvas draws on top of all shapes.
pub(super) fn add_plates(items: &mut Vec<Item>) {
    let plates: Vec<Item> = items.iter().filter_map(plate_of).collect();

    items.extend(plates);
}

fn plate_of(item: &Item) -> Option<Item> {
    if !plated(item.role) {
        return None;
    }

    let (chars, rows) = text_size(item)?;
    let centre = text_centre(&item.shape, chars)?;
    let (width_m, height_m) = plate_size_m(chars, rows);
    let (half_w, half_h) = (width_m / 2.0, height_m / 2.0);
    let corner = |dx: f64, dy: f64| Point::new(centre.x_m + dx, centre.y_m + dy);

    Some(Item {
        role: Role::Plate,
        shape: Shape::Polygon {
            points: vec![
                corner(-half_w, -half_h),
                corner(half_w, -half_h),
                corner(half_w, half_h),
                corner(-half_w, half_h),
            ],
        },
        label: None,
        source: item.source.clone(),
        opacity: item.opacity,
    })
}

/// The longest line of the caption in characters, and the lines. A height's text is made by
/// the surface (its language's number format), so its length is estimated.
fn text_size(item: &Item) -> Option<(usize, usize)> {
    match item.role {
        Role::Height { cm } => return Some((measure_chars(cm), 1)),
        Role::WallLength { cm } => return Some((measure_chars(Some(cm)), 1)),
        _ => {}
    }

    let label = item.label.as_deref().filter(|l| !l.is_empty())?;
    let longest = label.lines().map(|l| l.chars().count()).max()?;

    Some((longest, label.lines().count()))
}

/// The size of the plate behind `rows` lines of at most `chars` characters.
pub(super) fn plate_size_m(chars: usize, rows: usize) -> (f64, f64) {
    (
        (chars as f64 * CHAR_EM + 2.0 * PAD_EM) * CAPTION_M,
        (rows as f64 * LINE_EM + 2.0 * PAD_EM) * CAPTION_M,
    )
}

pub(super) fn measure_chars(cm: Option<u32>) -> usize {
    let Some(cm) = cm else {
        return MISSING_CHARS;
    };

    format!("{:.2}", f64::from(cm) / CM_PER_M).len() + UNIT_CHARS
}

/// The middle of the text the canvas sets for a caption on `shape`.
fn text_centre(shape: &Shape, chars: usize) -> Option<Point> {
    let width_m = chars as f64 * CHAR_EM * CAPTION_M;

    match shape {
        Shape::Circle { center, radius_m } => Some(Point::new(
            center.x_m + radius_m + GAP_EM * CAPTION_M + width_m / 2.0,
            center.y_m - LIFT_EM * CAPTION_M,
        )),
        Shape::Polygon { points } => {
            let first = points.first()?;
            let (mut min, mut max) = (*first, *first);
            for p in points {
                min = Point::new(min.x_m.min(p.x_m), min.y_m.min(p.y_m));
                max = Point::new(max.x_m.max(p.x_m), max.y_m.max(p.y_m));
            }
            let middle = min.lerp(max, 0.5);

            Some(Point::new(middle.x_m, middle.y_m - LIFT_EM * CAPTION_M))
        }
        Shape::Line { .. } | Shape::Polyline { .. } | Shape::Image { .. } => None,
    }
}

/// Where to put a caption's circle (radius 0) so that its text is centred on `centre`: the
/// inverse of `text_centre`.
pub(super) fn caption_anchor(centre: Point, text: &str) -> Point {
    anchor_for(centre, text.chars().count())
}

/// `caption_anchor` for a text of `chars` characters.
pub(super) fn anchor_for(centre: Point, chars: usize) -> Point {
    let width_m = chars as f64 * CHAR_EM * CAPTION_M;

    Point::new(
        centre.x_m - GAP_EM * CAPTION_M - width_m / 2.0,
        centre.y_m + LIFT_EM * CAPTION_M,
    )
}
