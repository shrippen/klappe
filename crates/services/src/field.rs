/// What a refused value was meant for. Surfaces show it by `name` through the catalogue
/// (`field.<name>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// A playing age (K-60).
    Age,
    /// Another name the book calls a character by (DB-50).
    Alias,
    Angle,
    Aspect,
    Base,
    Beam,
    Camera,
    Character,
    Color,
    /// How many of an element a scene needs (K-66).
    Count,
    Crew,
    Date,
    /// The most a shooting day takes (N-05).
    DayLimit,
    Depth,
    Description,
    Distance,
    Drawing,
    /// What a shot's VFX is (LH-124).
    Effect,
    Follows,
    Gear,
    Group,
    Head,
    Heading,
    Height,
    HoldS,
    Kind,
    Latitude,
    Lens,
    /// The duration of a free line of the schedule (N-02).
    LineDuration,
    Longitude,
    /// Words marked in a scene's text (D-23).
    Mark,
    Movement,
    Name,
    North,
    Note,
    Number,
    Opacity,
    Pace,
    Planned,
    Point,
    Points,
    Power,
    Prestop,
    Props,
    Rig,
    RoomHeight,
    /// Seconds from the start of the scene: when a mark or a gaze is.
    SceneTime,
    Sensor,
    SetWidth,
    Setup,
    Short,
    Sill,
    Size,
    Source,
    /// The word stamped on a scene (K-43).
    Stamp,
    Status,
    Temperature,
    Tilt,
    Time,
    Title,
    UtcOffset,
    Wall,
    Width,
}

impl Field {
    pub const ALL: [Field; 63] = [
        Self::Age,
        Self::Alias,
        Self::Angle,
        Self::Aspect,
        Self::Base,
        Self::Beam,
        Self::Camera,
        Self::Character,
        Self::Color,
        Self::Count,
        Self::Crew,
        Self::Date,
        Self::DayLimit,
        Self::Depth,
        Self::Description,
        Self::Distance,
        Self::Drawing,
        Self::Effect,
        Self::Follows,
        Self::Gear,
        Self::Group,
        Self::Head,
        Self::Heading,
        Self::Height,
        Self::HoldS,
        Self::Kind,
        Self::Latitude,
        Self::Lens,
        Self::LineDuration,
        Self::Longitude,
        Self::Mark,
        Self::Movement,
        Self::Name,
        Self::North,
        Self::Note,
        Self::Number,
        Self::Opacity,
        Self::Pace,
        Self::Planned,
        Self::Point,
        Self::Points,
        Self::Power,
        Self::Prestop,
        Self::Props,
        Self::Rig,
        Self::RoomHeight,
        Self::SceneTime,
        Self::Sensor,
        Self::SetWidth,
        Self::Setup,
        Self::Short,
        Self::Sill,
        Self::Size,
        Self::Source,
        Self::Stamp,
        Self::Status,
        Self::Temperature,
        Self::Tilt,
        Self::Time,
        Self::Title,
        Self::UtcOffset,
        Self::Wall,
        Self::Width,
    ];

    /// The names in the order of the variants; tests hold it to them.
    const NAMES: [&'static str; 63] = [
        "age",
        "alias",
        "angle",
        "aspect",
        "base",
        "beam",
        "camera",
        "character",
        "color",
        "count",
        "crew",
        "date",
        "day_limit",
        "depth",
        "description",
        "distance",
        "drawing",
        "effect",
        "follows",
        "gear",
        "group",
        "head",
        "heading",
        "height",
        "hold_s",
        "kind",
        "latitude",
        "lens",
        "line duration",
        "longitude",
        "mark",
        "movement",
        "name",
        "north",
        "note",
        "number",
        "opacity",
        "pace",
        "planned",
        "point",
        "points",
        "power",
        "prestop",
        "props",
        "rig",
        "room height",
        "scene time",
        "sensor",
        "set width",
        "setup",
        "short",
        "sill",
        "size",
        "source",
        "stamp",
        "status",
        "temp",
        "tilt",
        "time",
        "title",
        "utc offset",
        "wall",
        "width",
    ];

    /// The part of the catalogue key behind `field.`.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `SceneSheet.qml` marks the refused time field by these names.
    #[test]
    fn the_sheet_times_have_the_names_the_page_reads() {
        assert_eq!(Field::Prestop.name(), "prestop");
        assert_eq!(Field::Planned.name(), "planned");
    }

    /// `name` reads the table by the variant's place, so `ALL` must be in that order.
    #[test]
    fn all_is_in_the_order_of_the_variants() {
        for (place, field) in Field::ALL.into_iter().enumerate() {
            assert_eq!(field as usize, place);
        }
    }

    /// Each name is its variant's, so two swapped lines of the table show: `RoomHeight` is
    /// "room height", `HoldS` "hold_s".
    #[test]
    fn each_variant_has_its_own_name() {
        for field in Field::ALL {
            let letters = field.name().replace([' ', '_'], "");
            let variant = format!("{field:?}").to_lowercase();
            assert!(variant.starts_with(&letters), "{variant}: {letters}");
        }
    }
}
