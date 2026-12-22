//! The VFX tag on a printed plan (LH-127) stands clear of the camera's body at any scale.
#![allow(clippy::unwrap_used)]

use klappe_model::Point;
use klappe_stellprobe::{DisplayList, Item, Role, Shape, Source};

use crate::canvas::{Geom, Prim};
use crate::{layout, Orientation, Page, Paper, ShotTexts, Texts, Theme};

const LABEL: &str = "VFX 14.3";
const BODY_M: f64 = 0.5;
/// The plan is this wide, so that it is drawn at a small scale.
const WIDE_M: f64 = 100.0;
const SMALL_SCALE_PT_PER_M: f64 = 15.0;
/// How far a caption centred on the body may be off.
const CENTRED_PT: f64 = 1.0;

fn page() -> Page {
    let texts = Texts {
        figure: "Figur".into(),
        camera: "Kamera".into(),
        light: "Licht".into(),
        axis: "Achse".into(),
        path: "Weg".into(),
        mark: "Mark".into(),
        arrival: "Arrival".into(),
        departure: "Departure".into(),
        drawing: Default::default(),
        unit: "m".into(),
        decimal_separator: ',',
        poses: Default::default(),
        shots: ShotTexts::default(),
        lamps: crate::page::LampTexts::default(),
    };

    Page::new(Paper::A4, Orientation::Landscape, "Szene 14", texts)
}

fn list(width_m: f64) -> DisplayList {
    let item = |role, shape, label: &str| Item {
        role,
        shape,
        label: Some(label.into()),
        source: Some(Source::Camera("a".into())),
        opacity: 1.0,
    };
    let at = Point::new(width_m / 2.0, width_m / 3.0);

    DisplayList {
        lamps: Vec::new(),
        items: vec![item(
            Role::VfxTag,
            Shape::Circle {
                center: at,
                radius_m: BODY_M,
            },
            LABEL,
        )],
        width_m,
        depth_m: width_m * 2.0 / 3.0,
    }
}

/// The caption stands above the ring around the body, however small the plan is drawn.
#[test]
fn the_tag_stands_above_the_body_at_a_small_scale() {
    let doc = layout::compose(&list(WIDE_M), &page(), Theme::Light).unwrap();

    let ring = doc
        .plan
        .iter()
        .find_map(|p| match p {
            Prim::Shape {
                geom: Geom::Circle { center, radius },
                ..
            } => Some((*center, *radius)),
            _ => None,
        })
        .unwrap();
    let text = doc
        .plan
        .iter()
        .find_map(|p| match p {
            Prim::Text { at, text, .. } if text == LABEL => Some(*at),
            _ => None,
        })
        .unwrap();

    let ((cx, cy), radius_pt) = ring;
    assert!(
        radius_pt <= BODY_M * SMALL_SCALE_PT_PER_M,
        "{radius_pt} pt: the plan is not drawn small"
    );
    assert!(
        text.1 < cy - radius_pt,
        "{text:?} is not above {cy} - {radius_pt}"
    );
    assert!(
        (text.0 - cx).abs() < CENTRED_PT,
        "{text:?} is not centred on {cx}"
    );
}
