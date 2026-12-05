//! The gaze cross of a selected figure (D-64): on its target, or ahead where it has none.

use super::*;
use klappe_model::{Gaze, GazeTarget};

/// Every grip of `selected`, the cross among them.
fn all_grips(plan: &FloorPlan, selected: &Source) -> Vec<Item> {
    handles(&project(), (&SetPlan::default(), plan), selected, 0.0)
}

/// The middle of the gaze cross among `items`: where its two arms cross.
fn cross(items: &[Item]) -> Option<Point> {
    let arm = items
        .iter()
        .find(|i| i.source == Some(Source::Gaze("e".into())))?;
    let Shape::Line { from, to, .. } = arm.shape else {
        return None;
    };

    Some(Point::new(
        (from.x_m + to.x_m) / 2.0,
        (from.y_m + to.y_m) / 2.0,
    ))
}

fn near(a: Point, b: Point) -> bool {
    a.distance_m(b) < 1e-9
}

/// Without a gaze Elisabeth looks where she goes (east): the cross stands 2 m ahead, the dashed
/// line runs from her body to it. Only her own selection shows it.
#[test]
fn the_cross_stands_ahead_without_a_gaze() {
    let items = all_grips(&plan(), &Source::Figure("e".into()));

    assert!(near(cross(&items).unwrap(), Point::new(4.0, 6.0)));
    assert_eq!(count_items(&items, Role::GazeLine), 1);
    assert_eq!(
        cross(&all_grips(&plan(), &Source::Camera("a".into()))),
        None
    );
}

/// Looking at the Burgvogt, the cross stands on him.
#[test]
fn the_cross_stands_on_the_target() {
    let mut plan = plan();
    plan.figures[0].gaze = vec![Gaze {
        at_s: 0.0,
        target: GazeTarget::Figure { id: "v".into() },
    }];

    let items = all_grips(
        &plan,
        &Source::Mark {
            character: "e".into(),
            index: 0,
        },
    );

    assert!(near(cross(&items).unwrap(), Point::new(12.0, 6.0)));
}

fn count_items(items: &[Item], role: Role) -> usize {
    items.iter().filter(|i| i.role == role).count()
}
