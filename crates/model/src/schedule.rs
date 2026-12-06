//! The shooting schedule (Drehplan, planung/drehplan/LASTENHEFT.md): versions, each a list of
//! shooting days that hold strips in shooting order.
//!
//! ```text
//! Schedule "Fassung B" (active)
//! ├── ShootDay 2027-03-15, unit 1: Scene 12, Scene 14, Move "Burghof", Scene 3
//! └── ShootDay 2027-03-16, unit 1: Scene 7, Break, Scene 8
//! ```

use serde::{Deserialize, Serialize};

/// The unit a day belongs to when nothing else is said (F-04).
pub const FIRST_UNIT: u8 = 1;

/// One version of the shooting schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    /// Random and stable; also the file name.
    pub id: String,
    pub name: String,
    /// The version the call sheets and reports take; at most one per project.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub active: bool,
    /// In shooting order.
    #[serde(default, rename = "tag", skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<ShootDay>,
}

impl Schedule {
    /// The scene ids on its days, in shooting order.
    pub fn scheduled(&self) -> impl Iterator<Item = &str> {
        self.days.iter().flat_map(ShootDay::scenes)
    }
}

/// A shooting day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShootDay {
    /// Random and stable: date and order may change.
    pub id: String,
    /// The calendar date, e.g. `2027-03-15`; empty while it is not set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// 1 to 255 (F-04).
    #[serde(default = "first_unit", skip_serializing_if = "is_first_unit")]
    pub unit: u8,
    /// In shooting order.
    #[serde(default, rename = "streifen", skip_serializing_if = "Vec::is_empty")]
    pub strips: Vec<Strip>,
}

impl ShootDay {
    /// The scene ids of its strips, in shooting order.
    pub fn scenes(&self) -> impl Iterator<Item = &str> {
        self.strips.iter().filter_map(Strip::scene)
    }
}

fn first_unit() -> u8 {
    FIRST_UNIT
}

fn is_first_unit(unit: &u8) -> bool {
    *unit == FIRST_UNIT
}

/// A strip of a shooting day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Strip {
    /// A scene of the register, by id.
    Scene { scene: String },
    /// The unit moves to another location.
    Move {
        #[serde(default, skip_serializing_if = "String::is_empty")]
        note: String,
    },
    /// A break, e.g. lunch.
    Break {
        #[serde(default, skip_serializing_if = "String::is_empty")]
        note: String,
    },
}

impl Strip {
    /// The scene id of a scene strip.
    pub fn scene(&self) -> Option<&str> {
        match self {
            Strip::Scene { scene } => Some(scene),
            Strip::Move { .. } | Strip::Break { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn scene(id: &str) -> Strip {
        Strip::Scene { scene: id.into() }
    }

    /// Scenes come in shooting order, across days; moves and breaks are left out.
    #[test]
    fn scheduled_scenes_follow_the_days() {
        let day = |id: &str, strips| ShootDay {
            id: id.into(),
            date: None,
            unit: FIRST_UNIT,
            strips,
        };
        let schedule = Schedule {
            id: "s".into(),
            name: "A".into(),
            active: true,
            days: vec![
                day(
                    "d1",
                    vec![
                        scene("12"),
                        Strip::Move {
                            note: String::new(),
                        },
                    ],
                ),
                day(
                    "d2",
                    vec![
                        Strip::Break {
                            note: "Mittag".into(),
                        },
                        scene("3"),
                    ],
                ),
            ],
        };

        let ids: Vec<&str> = schedule.scheduled().collect();

        assert_eq!(ids, ["12", "3"]);
    }

    /// A strip names its kind; the first unit is left out of the file.
    #[test]
    fn strips_are_tagged() {
        let day = ShootDay {
            id: "d".into(),
            date: Some("2027-03-15".into()),
            unit: FIRST_UNIT,
            strips: vec![
                scene("12"),
                Strip::Break {
                    note: String::new(),
                },
            ],
        };

        let json = serde_json::to_string(&day).unwrap();

        assert_eq!(
            json,
            r#"{"id":"d","date":"2027-03-15","streifen":[{"kind":"scene","scene":"12"},{"kind":"break"}]}"#
        );
        assert_eq!(serde_json::from_str::<ShootDay>(&json).unwrap(), day);
    }
}
