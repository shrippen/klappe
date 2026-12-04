//! Walls typed by length and rooms typed by size (LH-95, LH-96).
#![allow(clippy::unwrap_used)]

use klappe_services::{room_of_size, wall_of_length, PlanEdit, Point, ServiceError};

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

fn edit_of(typed: Option<Result<PlanEdit, ServiceError>>) -> Option<PlanEdit> {
    typed.and_then(Result::ok)
}

/// LH-95: the typed length is measured along the line from the start to the pointer, not to it.
#[test]
fn a_typed_length_makes_a_wall_toward_the_pointer() {
    let from = Point::new(2.0, 2.0);

    let along = edit_of(wall_of_length(from, Point::new(6.0, 2.0), "3"));
    assert_eq!(
        along,
        Some(PlanEdit::AddWall {
            from,
            to: Point::new(5.0, 2.0)
        })
    );

    let Some(PlanEdit::AddWall { to, .. }) =
        edit_of(wall_of_length(from, Point::new(5.0, 6.0), "2,5"))
    else {
        panic!("no wall");
    };
    assert!(
        (to.x_m - 3.5).abs() < 1e-9 && (to.y_m - 4.0).abs() < 1e-9,
        "{to:?}"
    );
}

/// LH-95: the point works like the comma; zero, text and a pointer on the start make no wall.
#[test]
fn a_typed_length_is_a_length() {
    let from = Point::new(0.0, 0.0);
    let toward = Point::new(0.0, 1.0);

    assert!(edit_of(wall_of_length(from, toward, "1.5")).is_some());
    assert!(matches!(wall_of_length(from, toward, "0"), Some(Err(_))));
    assert!(matches!(wall_of_length(from, toward, "x"), Some(Err(_))));
    assert!(wall_of_length(from, from, "3").is_none());
}

/// LH-96: `5;4` is width along x and depth along y, each toward the side of the pointer.
#[test]
fn a_typed_size_makes_a_room_toward_the_pointer() {
    let from = p(10.0, 10.0);
    let room = |toward, text| edit_of(room_of_size(from, toward, text));

    assert_eq!(
        room(p(12.0, 11.0), "5;4"),
        Some(PlanEdit::AddRoom {
            from,
            to: p(15.0, 14.0)
        })
    );
    assert_eq!(
        room(p(8.0, 7.0), "5;4"),
        Some(PlanEdit::AddRoom {
            from,
            to: p(5.0, 6.0)
        })
    );
    assert_eq!(
        room(p(12.0, 7.0), "2,5;1.5"),
        Some(PlanEdit::AddRoom {
            from,
            to: p(12.5, 8.5)
        })
    );
}

/// LH-96: both sizes must be numbers above zero, separated by `;`.
#[test]
fn a_typed_size_is_two_lengths() {
    let from = p(0.0, 0.0);
    let toward = p(1.0, 1.0);

    for text in ["5", "5;", ";4", "0;4", "5;0", "5;x", "5;4;3", "5x4", "5,4"] {
        assert!(
            matches!(room_of_size(from, toward, text), Some(Err(_))),
            "{text}"
        );
    }
    assert!(room_of_size(from, from, "5;4").is_none());
}
