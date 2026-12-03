//! The height a drone's mark says stands on the printout (D-60).
#![allow(clippy::unwrap_used)]

use klappe_export::{svg, Orientation, Page, Paper, Texts, Theme};
use klappe_model::Point;
use klappe_stellprobe::{DisplayList, Item, Role, Shape};

fn texts() -> Texts {
    Texts {
        figure: "Figur".into(),
        camera: "Kamera".into(),
        light: "Licht".into(),
        axis: "Achse".into(),
        path: "Weg".into(),
        mark: "Mark".into(),
        arrival: "Arrival".into(),
        departure: "Departure".into(),
        unit: "m".into(),
        decimal_separator: ',',
        poses: Default::default(),
        shots: Default::default(),
        drawing: Default::default(),
        lamps: Default::default(),
    }
}

#[test]
fn a_drone_mark_prints_its_height() {
    let list = DisplayList {
        items: vec![Item {
            role: Role::CameraMark { height_m: Some(35) },
            shape: Shape::Circle {
                center: Point::new(4.0, 3.0),
                radius_m: 0.22,
            },
            label: None,
            source: None,
            opacity: 1.0,
        }],
        lamps: Vec::new(),
        width_m: 10.0,
        depth_m: 8.0,
    };

    let out = svg(
        &list,
        &Page::new(Paper::A4, Orientation::Landscape, "T", texts()),
        Theme::Light,
    )
    .unwrap();
    assert!(out.contains(">35 m<"), "{out}");

    let mut english = texts();
    english.unit = "metres".into();
    let out = svg(
        &list,
        &Page::new(Paper::A4, Orientation::Landscape, "T", english),
        Theme::Light,
    )
    .unwrap();
    assert!(out.contains(">35 metres<"), "{out}");
}
