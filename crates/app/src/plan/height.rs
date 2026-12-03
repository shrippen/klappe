//! The caption of a set object's height on the plan (LH-93), and of a wall's length (D-48).

use klappe_services::{look, Item, Language, PoseWords, Shape};
use serde_json::{json, Value};

use super::{flat, hue_name, SOLID};
use crate::tools::length_text;

/// The caption colour of an object without a height.
const WARNING: &str = "warning";
const CM_PER_M: f64 = 100.0;

/// The words of the plan's captions (height, length, a mark's pose), in the language on
/// screen.
#[derive(Debug, Default)]
pub struct HeightTexts {
    decimal: String,
    unit: String,
    missing: String,
    /// What a mark's caption says of a sitting or lying figure (LH-22).
    poses: PoseWords,
}

impl HeightTexts {
    /// The unit of metres, "m".
    pub(super) fn unit(&self) -> &str {
        &self.unit
    }

    /// The words of a mark's pose, "sitzt", "liegt".
    pub(super) fn poses(&self) -> &PoseWords {
        &self.poses
    }

    pub fn of(language: Language) -> Self {
        Self {
            decimal: language.text("unit.decimal"),
            unit: language.text("unit.m"),
            missing: language.text("height.missing"),
            poses: PoseWords {
                sitting: language.text("poseCaption.sitting"),
                lying: language.text("poseCaption.lying"),
            },
        }
    }
}

/// The caption of a height item: the number in muted ink, or the missing text as a warning.
/// A circle without radius carries it, so the canvas draws the text and no shape.
pub(super) fn height_shape(item: &Item, cm: Option<u32>, texts: &HeightTexts) -> Option<Value> {
    let Shape::Circle { center, .. } = &item.shape else {
        return None;
    };

    let (label, text) = match cm {
        Some(cm) => {
            let metres = f64::from(cm) / CM_PER_M;
            (
                hue_name(look(item.role).hue),
                length_text(metres, &texts.decimal, &texts.unit),
            )
        }
        None => (WARNING, texts.missing.clone()),
    };

    Some(json!({
        "kind": "circle",
        "points": flat(&[*center]),
        "radius": 0.0,
        "width": 0.0,
        "label": label,
        "stroke": SOLID,
        "fill": "none",
        "text": text,
        "key": "",
        "selected": false,
    }))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use klappe_services::{DisplayList, FigureColor, Point, Pose, Role};

    use super::super::{shapes_json, Faded};
    use super::*;

    fn caption(cm: Option<u32>) -> Item {
        Item {
            role: Role::Height { cm },
            shape: Shape::Circle {
                center: Point::new(2.0, 3.0),
                radius_m: 0.0,
            },
            label: None,
            source: None,
            opacity: 1.0,
        }
    }

    /// A height is a muted caption in the language's number format; a missing one the
    /// missing text as a warning. Neither is a shape of its own: no radius, no key.
    #[test]
    fn a_height_is_a_caption_and_a_missing_one_a_warning() {
        let list = DisplayList {
            lamps: Vec::new(),
            items: vec![caption(Some(125)), caption(None)],
            width_m: 20.0,
            depth_m: 13.0,
        };
        let texts = HeightTexts {
            decimal: ",".into(),
            unit: "m".into(),
            missing: "Höhe ?".into(),
            poses: PoseWords::default(),
        };

        let json = shapes_json(
            Faded::full(&list),
            Path::new("/p"),
            &|_| false,
            &[],
            None,
            None,
            &texts,
        );
        let v: Value = serde_json::from_str(&json).unwrap_or_default();

        assert_eq!(v["shapes"][0]["text"], "1,25 m");
        assert_eq!(v["shapes"][0]["label"], "muted");
        assert_eq!(v["shapes"][0]["points"], json!([2.0, 3.0]));
        assert_eq!(v["shapes"][1]["text"], "Höhe ?");
        assert_eq!(v["shapes"][1]["label"], "warning");
        assert_eq!(v["shapes"][1]["key"], "");
        assert_eq!(v["shapes"][1]["radius"], 0.0);
    }

    /// D-48: a wall's length is a muted caption in the language's number format ("6,61 m").
    #[test]
    fn a_wall_length_is_a_caption_in_the_languages_format() {
        let mut item = caption(None);
        item.role = Role::WallLength { cm: 661 };
        let list = DisplayList {
            lamps: Vec::new(),
            items: vec![item],
            width_m: 20.0,
            depth_m: 13.0,
        };
        let texts = HeightTexts {
            decimal: ",".into(),
            unit: "m".into(),
            missing: "Höhe ?".into(),
            poses: PoseWords::default(),
        };

        let json = shapes_json(
            Faded::full(&list),
            Path::new("/p"),
            &|_| false,
            &[],
            None,
            None,
            &texts,
        );
        let v: Value = serde_json::from_str(&json).unwrap_or_default();

        assert_eq!(v["shapes"][0]["text"], "6,61 m");
        assert_eq!(v["shapes"][0]["label"], "muted");
        assert_eq!(v["shapes"][0]["key"], "");
    }

    /// LH-22: a sitting figure's mark says so after its number, in the language on screen.
    #[test]
    fn a_mark_caption_names_the_pose() {
        let mut item = caption(None);
        item.role = Role::Mark(FigureColor::Red, Pose::Sitting);
        item.label = Some("2".into());
        let list = DisplayList {
            lamps: Vec::new(),
            items: vec![item],
            width_m: 20.0,
            depth_m: 13.0,
        };
        let texts = HeightTexts {
            poses: PoseWords {
                sitting: "sitzt".into(),
                lying: "liegt".into(),
            },
            ..HeightTexts::default()
        };

        let json = shapes_json(
            Faded::full(&list),
            Path::new("/p"),
            &|_| false,
            &[],
            None,
            None,
            &texts,
        );
        let v: Value = serde_json::from_str(&json).unwrap_or_default();

        assert_eq!(v["shapes"][0]["text"], "2 · sitzt");
    }
}
