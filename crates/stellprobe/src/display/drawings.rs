//! The drawings and sketch strokes of a plan, and the shapes they are made of.

use klappe_model::{DrawingShape, Fill, FloorPlan, Point};

use super::{
    Item, Role, Shape, Source, ARROW_HEAD_HALF_DEG, ARROW_HEAD_M, ELLIPSE_CORNERS, FULL_OPACITY,
};

/// Drawings lie on the set but under everything that moves, so a figure stays pickable on
/// an area.
pub(super) fn drawing_items(plan: &FloorPlan, items: &mut Vec<Item>) {
    for drawing in &plan.drawings {
        let role = Role::Drawing {
            color: drawing.color,
            dash: drawing.dash,
            fill: drawing.fill,
        };
        let source = Some(Source::Drawing(drawing.id.clone()));
        let at = |p: Point| drawing.placed(p);
        let all = |points: Vec<Point>| points.into_iter().map(at).collect::<Vec<_>>();
        let mut push = |role, shape| {
            items.push(Item {
                role,
                shape,
                label: None,
                source: source.clone(),
                opacity: FULL_OPACITY,
            });
        };

        match &drawing.shape {
            DrawingShape::Line { from, to } => push(role, line(at(*from), at(*to))),
            DrawingShape::Arrow { from, to } => {
                let (from, to) = (at(*from), at(*to));
                push(role, line(from, to));
                if let Some(head) = arrow_head(from, to) {
                    push(Role::ArrowHead(drawing.color), head);
                }
            }
            DrawingShape::Rect { from, to } => {
                push(role, closed(all(rect_corners(*from, *to)), drawing.fill));
            }
            DrawingShape::Ellipse { from, to } => {
                push(role, closed(all(ellipse_corners(*from, *to)), drawing.fill));
            }
            DrawingShape::Area { points } => push(role, closed(all(points.clone()), drawing.fill)),
        }
    }
}

/// The pen's strokes lie over everything and belong to no element, so a click goes through
/// them: only the clear command takes them away.
pub(super) fn sketch_items(plan: &FloorPlan, items: &mut Vec<Item>) {
    for sketch in &plan.sketches {
        items.push(Item {
            role: Role::Sketch,
            shape: Shape::Polyline {
                points: sketch.points.clone(),
            },
            label: None,
            source: None,
            opacity: FULL_OPACITY,
        });
    }
}

/// A hairline: the stroke width comes from the role.
pub(super) fn line(from: Point, to: Point) -> Shape {
    Shape::Line {
        from,
        to,
        width_m: 0.0,
    }
}

/// A filled shape is a polygon, taken by a click anywhere inside. An outline is a path back
/// to its first point, taken only on its stroke: a click inside it reaches what lies below.
pub(super) fn closed(mut points: Vec<Point>, fill: Fill) -> Shape {
    if fill == Fill::Filled {
        return Shape::Polygon { points };
    }

    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    Shape::Polyline { points }
}

/// The two wings and the tip at `to`; none for an arrow of no length. A short arrow gets a
/// head of half its length, so the head never outgrows the shaft.
pub(super) fn arrow_head(from: Point, to: Point) -> Option<Shape> {
    let length_m = from.distance_m(to);
    if length_m == 0.0 {
        return None;
    }

    let head_m = ARROW_HEAD_M.min(length_m / 2.0);
    let back_deg = from.bearing_deg(to) + 180.0;
    let wing = |deg: f64| {
        let a = deg.to_radians();
        Point::new(to.x_m + head_m * a.cos(), to.y_m + head_m * a.sin())
    };

    Some(Shape::Polygon {
        points: vec![
            wing(back_deg - ARROW_HEAD_HALF_DEG),
            to,
            wing(back_deg + ARROW_HEAD_HALF_DEG),
        ],
    })
}

/// Clockwise from the top left, whichever way the corners were dragged.
pub(super) fn rect_corners(a: Point, b: Point) -> Vec<Point> {
    let (x0, x1) = (a.x_m.min(b.x_m), a.x_m.max(b.x_m));
    let (y0, y1) = (a.y_m.min(b.y_m), a.y_m.max(b.y_m));

    vec![
        Point::new(x0, y0),
        Point::new(x1, y0),
        Point::new(x1, y1),
        Point::new(x0, y1),
    ]
}

/// The ellipse inscribed in the rectangle between `a` and `b`, from its rightmost point on.
pub(super) fn ellipse_corners(a: Point, b: Point) -> Vec<Point> {
    let middle = a.lerp(b, 0.5);
    let (rx_m, ry_m) = ((b.x_m - a.x_m).abs() / 2.0, (b.y_m - a.y_m).abs() / 2.0);

    (0..ELLIPSE_CORNERS)
        .map(|i| {
            let turn = std::f64::consts::TAU * i as f64 / ELLIPSE_CORNERS as f64;
            Point::new(
                middle.x_m + rx_m * turn.cos(),
                middle.y_m + ry_m * turn.sin(),
            )
        })
        .collect()
}
