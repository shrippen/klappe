//! The shooting schedule (Drehplan, planung/drehplan/LASTENHEFT.md): versions, each a list of
//! shooting days that hold strips in shooting order.
//!
//! ```text
//! Schedule "Fassung B" (active)
//! ├── ShootDay 2027-03-15, unit 1: Scene 12, Scene 14, Move "Burghof", Scene 3
//! ├── ShootDay 2027-03-16, unit 1: Scene 7, Break 0:45, Banner "Nachtdreh", Scene 8
//! └── ShootDay 2027-03-17, off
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
    /// A day without shooting is not numbered; its strips stay.
    #[serde(default, rename = "art", skip_serializing_if = "DayKind::is_shoot")]
    pub kind: DayKind,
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

/// What a day is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DayKind {
    #[default]
    Shoot,
    /// Nobody works (drehfrei).
    Off,
    /// The unit travels (Reisetag).
    Travel,
}

impl DayKind {
    /// Whether the day counts as a shooting day.
    pub fn is_shoot(&self) -> bool {
        *self == DayKind::Shoot
    }
}

fn first_unit() -> u8 {
    FIRST_UNIT
}

fn is_first_unit(unit: &u8) -> bool {
    *unit == FIRST_UNIT
}

/// A strip of a shooting day: a scene, or a free line between the scenes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Strip {
    /// A scene of the register, by id.
    Scene { scene: String },
    /// The unit moves to another location.
    Move(FreeLine),
    /// A break, e.g. lunch.
    Break(FreeLine),
    /// The set is rebuilt.
    Rebuild(FreeLine),
    /// Costumes change.
    Costume(FreeLine),
    /// Free words across the day, e.g. `Nachtdreh ab hier`; its note is the text.
    Banner(FreeLine),
}

/// The kind of a free line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FreeKind {
    Move,
    Break,
    Rebuild,
    Costume,
    Banner,
}

/// What scenes are sorted by (N-03); several keys apply one after another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SortKey {
    /// Where it is shot (Drehort).
    ShootingPlace,
    /// Where it plays (Spielort).
    ScriptPlace,
    /// Interior or exterior.
    Setting,
    /// Day, night or another time of day.
    Time,
    /// The cast numbers.
    Cast,
    /// The order of the book.
    Book,
}

impl SortKey {
    pub const ALL: [SortKey; 6] = [
        SortKey::ShootingPlace,
        SortKey::ScriptPlace,
        SortKey::Setting,
        SortKey::Time,
        SortKey::Cast,
        SortKey::Book,
    ];

    /// The keys a rough plan starts with.
    pub const ROUGH: [SortKey; 4] = [
        SortKey::ShootingPlace,
        SortKey::ScriptPlace,
        SortKey::Setting,
        SortKey::Time,
    ];
}

/// What a day is filled by when the strips are split into days (N-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DayMeasure {
    /// The number of scenes.
    Scenes,
    /// The planned shooting time.
    Planned,
    /// The pre-stop: minutes of film.
    Prestop,
    /// Pages of the book.
    Pages,
}

impl DayMeasure {
    pub const ALL: [DayMeasure; 4] = [
        DayMeasure::Scenes,
        DayMeasure::Planned,
        DayMeasure::Prestop,
        DayMeasure::Pages,
    ];
}

/// What a free line carries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeLine {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// How long it takes; counts into the day's time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    /// Left out of the printed schedule.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_print: bool,
}

/// A free line kept to insert it again: one `[[drehplan_vorlage]]` of the project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineTemplate {
    pub kind: FreeKind,
    #[serde(flatten)]
    pub line: FreeLine,
}

impl Strip {
    /// The strip of a free line.
    pub fn free(kind: FreeKind, line: FreeLine) -> Self {
        match kind {
            FreeKind::Move => Strip::Move(line),
            FreeKind::Break => Strip::Break(line),
            FreeKind::Rebuild => Strip::Rebuild(line),
            FreeKind::Costume => Strip::Costume(line),
            FreeKind::Banner => Strip::Banner(line),
        }
    }

    /// The scene id of a scene strip.
    pub fn scene(&self) -> Option<&str> {
        match self {
            Strip::Scene { scene } => Some(scene),
            _ => None,
        }
    }

    /// The kind and content of a free line; none for a scene.
    pub fn line(&self) -> Option<(FreeKind, &FreeLine)> {
        match self {
            Strip::Scene { .. } => None,
            Strip::Move(line) => Some((FreeKind::Move, line)),
            Strip::Break(line) => Some((FreeKind::Break, line)),
            Strip::Rebuild(line) => Some((FreeKind::Rebuild, line)),
            Strip::Costume(line) => Some((FreeKind::Costume, line)),
            Strip::Banner(line) => Some((FreeKind::Banner, line)),
        }
    }

    pub fn line_mut(&mut self) -> Option<&mut FreeLine> {
        match self {
            Strip::Scene { .. } => None,
            Strip::Move(line)
            | Strip::Break(line)
            | Strip::Rebuild(line)
            | Strip::Costume(line)
            | Strip::Banner(line) => Some(line),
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
            kind: DayKind::Shoot,
            unit: FIRST_UNIT,
            strips,
        };
        let schedule = Schedule {
            id: "s".into(),
            name: "A".into(),
            days: vec![
                day("d1", vec![scene("12"), Strip::Move(FreeLine::default())]),
                day("d2", vec![Strip::Break(FreeLine::default()), scene("3")]),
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
            kind: DayKind::Shoot,
            unit: FIRST_UNIT,
            strips: vec![scene("12"), Strip::Break(FreeLine::default())],
        };

        let json = serde_json::to_string(&day).unwrap();

        assert_eq!(
            json,
            r#"{"id":"d","date":"2027-03-15","streifen":[{"kind":"scene","scene":"12"},{"kind":"break"}]}"#
        );
        assert_eq!(serde_json::from_str::<ShootDay>(&json).unwrap(), day);
    }

    /// A free line writes what is set; a day without shooting names its kind.
    #[test]
    fn free_lines_write_what_is_set() {
        let day = ShootDay {
            id: "d".into(),
            date: None,
            kind: DayKind::Travel,
            unit: FIRST_UNIT,
            strips: vec![Strip::Rebuild(FreeLine {
                note: "Licht".into(),
                minutes: Some(45),
                no_print: true,
            })],
        };

        let json = serde_json::to_string(&day).unwrap();

        assert_eq!(
            json,
            r#"{"id":"d","art":"travel","streifen":[{"kind":"rebuild","note":"Licht","minutes":45,"no_print":true}]}"#
        );
        assert_eq!(serde_json::from_str::<ShootDay>(&json).unwrap(), day);
    }
}
