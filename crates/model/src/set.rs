//! The built set of a location: walls with their openings, objects, notes, images, background.

use serde::{Deserialize, Serialize};

use crate::geometry::{Point, TurnedRect};
use crate::library::{ObjectShape, MAX_OBJECT_M};

/// The built set of a location, shared by every scene there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetPlan {
    /// Width and depth of the drawing area in metres.
    pub width_m: f64,
    pub depth_m: f64,
    /// Whether the location is a room or the open air (D-58).
    #[serde(default, skip_serializing_if = "Venue::is_indoor")]
    pub venue: Venue,
    /// How tall the room is (LH-90): every wall without its own height. Outdoors it is
    /// not used (`wall_default_m`).
    #[serde(default = "default_room_height_m")]
    pub wall_height_m: f64,
    #[serde(default)]
    pub walls: Vec<Wall>,
    #[serde(default)]
    pub objects: Vec<SetObject>,
    /// An image under the set, e.g. a floor plan or an aerial photo (LH-13).
    #[serde(default)]
    pub background: Option<Background>,
    /// Free text on the plan, e.g. `Vorhang schließen` (LH-16).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    /// Photos and sketches placed freely on the plan (LH-18).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<PlanImage>,
}

impl Default for SetPlan {
    fn default() -> Self {
        Self {
            width_m: 0.0,
            depth_m: 0.0,
            venue: Venue::default(),
            wall_height_m: ROOM_HEIGHT_M,
            walls: Vec::new(),
            objects: Vec::new(),
            background: None,
            notes: Vec::new(),
            images: Vec::new(),
        }
    }
}

/// A location is a room or the open air (D-58).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Venue {
    #[default]
    Indoor,
    Outdoor,
}

impl Venue {
    pub const ALL: [Venue; 2] = [Venue::Indoor, Venue::Outdoor];

    /// The name the file format uses, e.g. `outdoor`.
    pub fn name(self) -> &'static str {
        match self {
            Venue::Indoor => "indoor",
            Venue::Outdoor => "outdoor",
        }
    }

    /// The venue `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.name() == name)
    }

    fn is_indoor(&self) -> bool {
        *self == Venue::Indoor
    }
}

impl SetPlan {
    /// How tall a wall without its own height is: the room height, outdoors a garden wall.
    pub fn wall_default_m(&self) -> f64 {
        match self.venue {
            Venue::Indoor => self.wall_height_m,
            Venue::Outdoor => OUTDOOR_WALL_M,
        }
    }
}

/// How tall a wall without its own height is outdoors: a garden wall or a fence.
const OUTDOOR_WALL_M: f64 = 2.0;

/// The room height of a new set: a usual flat or studio set.
const ROOM_HEIGHT_M: f64 = 2.6;

fn default_room_height_m() -> f64 {
    ROOM_HEIGHT_M
}

/// A text pinned to a place on the set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    /// Stable id within the set, e.g. `n1`.
    pub id: String,
    pub at: Point,
    pub text: String,
    /// Width of the card in metres (LH-16); the text wraps to it.
    #[serde(default = "default_note_width_m")]
    pub width_m: f64,
    /// Clockwise on screen about `at`, the card's top left corner; the text turns with it.
    #[serde(default, skip_serializing_if = "crate::plan::is_zero")]
    pub rotation_deg: f64,
    /// The element the note is a label of (LH-118): `object:<id>`, `figure:<character>` or
    /// `mark:<character>:<index>`. `at` stays where the card is; it moves with the element.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound: Option<String>,
}

/// The card width of a new note, and of one a file gives none.
pub const NOTE_WIDTH_M: f64 = 2.4;
/// The narrowest a note's card gets.
pub const NOTE_MIN_WIDTH_M: f64 = 0.6;

/// The narrowest an opening gets: typing and dragging an end leave at least this.
pub const MIN_OPENING_WIDTH_M: f64 = 0.3;

/// Whether `width_m` is an opening's width: a number, from the least up, not absurd.
pub fn is_opening_width_m(width_m: f64) -> bool {
    width_m.is_finite() && (MIN_OPENING_WIDTH_M..=MAX_OBJECT_M).contains(&width_m)
}

fn default_note_width_m() -> f64 {
    NOTE_WIDTH_M
}

/// An image behind the plan, scaled so that its pixels measure what they do on site. The
/// height follows from the image's aspect ratio, which the model does not know: whoever
/// needs it reads the pixel size of `file`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Background {
    /// Relative to the project folder, e.g. `bilder/saengersaal.png`.
    pub file: String,
    /// The image's top left corner on the plan.
    pub at: Point,
    pub width_m: f64,
    /// Clockwise on screen about `at`.
    pub rotation_deg: f64,
    /// 0 = invisible, 1 = opaque.
    pub opacity: f64,
}

/// A photo or sketch placed on the plan (LH-18). The height follows from the image's aspect
/// ratio, which the model does not know: whoever needs it reads the pixel size of `file`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanImage {
    /// Stable id within the set, e.g. `i1`.
    pub id: String,
    /// Relative to the project folder, e.g. `bilder/skizze.png`.
    pub file: String,
    /// The image's centre on the plan.
    pub at: Point,
    pub width_m: f64,
    /// Clockwise on screen about `at`.
    #[serde(default, skip_serializing_if = "crate::plan::is_zero")]
    pub rotation_deg: f64,
    /// `MIN_IMAGE_OPACITY` (faint) to 1 (opaque, not written).
    #[serde(default = "full_opacity", skip_serializing_if = "is_full_opacity")]
    pub opacity: f64,
}

/// The width of a new image: a sketch the size of a small table.
pub const IMAGE_WIDTH_M: f64 = 2.0;

/// The faintest an image gets; below it a picture is as good as gone.
pub const MIN_IMAGE_OPACITY: f64 = 0.1;

/// Whether `opacity` is one an image can have. Excludes NaN.
pub fn is_image_opacity(opacity: f64) -> bool {
    (MIN_IMAGE_OPACITY..=1.0).contains(&opacity)
}

fn full_opacity() -> f64 {
    1.0
}

fn is_full_opacity(opacity: &f64) -> bool {
    *opacity == 1.0
}

impl PlanImage {
    /// The image as a rectangle; its depth is not known to the model, so 0: only the width
    /// (its grip, its edge, stretching it) may be asked of it.
    pub fn rect(&self) -> TurnedRect {
        TurnedRect {
            at: self.at,
            width_m: self.width_m,
            depth_m: 0.0,
            rotation_deg: self.rotation_deg,
        }
    }

    /// The point `(x_m, y_m)` of the image's own frame where it lies on the plan.
    pub fn placed(&self, x_m: f64, y_m: f64) -> Point {
        self.rect().placed(x_m, y_m)
    }
}

/// A wall segment (LH-10) with the doors and windows cut into it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wall {
    pub from: Point,
    pub to: Point,
    pub thickness_m: f64,
    /// Its own height (LH-90); `None` takes the set's room height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub openings: Vec<Opening>,
}

impl Wall {
    /// A wall without openings.
    pub fn new(from: Point, to: Point, thickness_m: f64) -> Self {
        Self {
            from,
            to,
            thickness_m,
            height_m: None,
            openings: Vec::new(),
        }
    }

    pub fn length_m(&self) -> f64 {
        self.from.distance_m(self.to)
    }

    /// The point `along_m` metres from `from` along the wall.
    pub fn point_at(&self, along_m: f64) -> Point {
        let length_m = self.length_m();
        if length_m == 0.0 {
            return self.from;
        }

        self.from.lerp(self.to, along_m / length_m)
    }

    /// Where `at` is nearest the wall: metres from `from` along it, kept within the wall, and
    /// how far `at` lies from that point.
    pub fn foot(&self, at: Point) -> (f64, f64) {
        let length_m = self.length_m();
        if length_m == 0.0 {
            return (0.0, self.from.distance_m(at));
        }

        let (dx, dy) = (self.to.x_m - self.from.x_m, self.to.y_m - self.from.y_m);
        let along_m = ((at.x_m - self.from.x_m) * dx + (at.y_m - self.from.y_m) * dy) / length_m;
        let along_m = along_m.clamp(0.0, length_m);

        (along_m, self.point_at(along_m).distance_m(at))
    }
}

/// What an opening in a wall is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpeningKind {
    Door,
    Window,
}

impl OpeningKind {
    /// The width a new opening of this kind has.
    pub fn default_width_m(self) -> f64 {
        match self {
            OpeningKind::Door => DOOR_WIDTH_M,
            OpeningKind::Window => WINDOW_WIDTH_M,
        }
    }

    /// Where an opening of this kind begins above the floor (its sill), unless it says.
    pub fn default_sill_m(self) -> f64 {
        match self {
            OpeningKind::Door => 0.0,
            OpeningKind::Window => WINDOW_SILL_M,
        }
    }

    /// Where an opening of this kind ends above the floor (its head), unless it says.
    pub fn default_head_m(self) -> f64 {
        OPENING_HEAD_M
    }
}

const DOOR_WIDTH_M: f64 = 0.9;
const WINDOW_WIDTH_M: f64 = 1.2;
const WINDOW_SILL_M: f64 = 0.9;
/// Head of a door and of a window: the usual 2.10 m.
const OPENING_HEAD_M: f64 = 2.1;

/// A door or window in a wall (LH-10): a gap `width_m` wide, centred `at_m` metres from the
/// wall's `from` along the wall.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    pub kind: OpeningKind,
    pub at_m: f64,
    pub width_m: f64,
    /// Height of its lower edge above the floor (LH-90); `None` takes its kind's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sill_m: Option<f64>,
    /// Height of its upper edge above the floor (LH-90); `None` takes its kind's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_m: Option<f64>,
    /// Which side of the wall a door opens to; windows ignore it.
    #[serde(default, skip_serializing_if = "DoorSide::is_right")]
    pub side: DoorSide,
    /// Which end of the gap a door's hinge is at; windows ignore it.
    #[serde(default, skip_serializing_if = "Hinge::is_start")]
    pub hinge: Hinge,
}

/// The side of a wall, seen from `from` towards `to`, a door swings to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DoorSide {
    #[default]
    Right,
    Left,
}

impl DoorSide {
    /// In the order a form lists them.
    pub const ALL: [DoorSide; 2] = [DoorSide::Left, DoorSide::Right];

    /// The name the file format uses, e.g. `left`.
    pub fn name(self) -> &'static str {
        match self {
            DoorSide::Left => "left",
            DoorSide::Right => "right",
        }
    }

    fn is_right(&self) -> bool {
        *self == DoorSide::Right
    }
}

/// The end of a door's gap its hinge is at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hinge {
    /// The end nearer the wall's `from`.
    #[default]
    Start,
    End,
}

impl Hinge {
    pub const ALL: [Hinge; 2] = [Hinge::Start, Hinge::End];

    /// The name the file format uses, e.g. `start`.
    pub fn name(self) -> &'static str {
        match self {
            Hinge::Start => "start",
            Hinge::End => "end",
        }
    }

    fn is_start(&self) -> bool {
        *self == Hinge::Start
    }
}

impl Opening {
    /// An opening with its kind's sill and head.
    pub fn new(kind: OpeningKind, at_m: f64, width_m: f64) -> Self {
        Self {
            kind,
            at_m,
            width_m,
            sill_m: None,
            head_m: None,
            side: DoorSide::default(),
            hinge: Hinge::default(),
        }
    }

    /// Where the gap begins and ends above the floor: its own sill and head, else its kind's.
    pub fn sill_head_m(&self) -> (f64, f64) {
        (
            self.sill_m.unwrap_or(self.kind.default_sill_m()),
            self.head_m.unwrap_or(self.kind.default_head_m()),
        )
    }

    /// Where the gap begins and ends along the wall, in metres from `from`.
    pub fn span_m(&self) -> (f64, f64) {
        (
            self.at_m - self.width_m / 2.0,
            self.at_m + self.width_m / 2.0,
        )
    }
}

/// Furniture, props, pillars: anything from the library (LH-11).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetObject {
    pub id: String,
    /// Library item, e.g. `table`, `pillar`, `door`, `window`, `fireplace`.
    pub kind: String,
    pub label: String,
    /// Centre of the object.
    pub at: Point,
    pub width_m: f64,
    pub depth_m: f64,
    pub rotation_deg: f64,
    /// Drawn as a rectangle unless it says otherwise.
    #[serde(default, skip_serializing_if = "is_rect")]
    pub shape: ObjectShape,
    /// How tall the object is (LH-17); `None` when not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_m: Option<f64>,
    /// Height of its underside above the floor (LH-91); `None` stands it on what is below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_m: Option<f64>,
    /// Flipped left to right (LH-115), along its own width, before the turn.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mirrored: bool,
    /// The breakdown element the object stands for (DB-60, D-22): the scenes shot on this set
    /// get it as a suggestion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
}

impl SetObject {
    /// The object as a rectangle.
    pub fn rect(&self) -> TurnedRect {
        TurnedRect {
            at: self.at,
            width_m: self.width_m,
            depth_m: self.depth_m,
            rotation_deg: self.rotation_deg,
        }
    }

    /// The point `(x_m, y_m)` of the object's own frame where it lies on the plan.
    pub fn placed(&self, x_m: f64, y_m: f64) -> Point {
        self.rect().placed(x_m, y_m)
    }
}

fn is_false(flag: &bool) -> bool {
    !*flag
}

fn is_rect(shape: &ObjectShape) -> bool {
    *shape == ObjectShape::Rect
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of 2 x 1 m at (10, 5): unturned, the middle of its right edge (1, 0) lies to
    /// the right of the centre; turned a quarter, below it.
    #[test]
    fn a_point_on_an_object_is_turned_with_it() {
        let mut table = SetObject {
            id: "t".into(),
            kind: "table".into(),
            label: String::new(),
            at: Point::new(10.0, 5.0),
            width_m: 2.0,
            depth_m: 1.0,
            rotation_deg: 0.0,
            shape: ObjectShape::Rect,
            height_m: None,
            base_m: None,
            mirrored: false,
            element: None,
        };

        assert_eq!(table.placed(1.0, 0.0), Point::new(11.0, 5.0));

        table.rotation_deg = 90.0;
        let turned = table.placed(1.0, 0.0);

        assert!((turned.x_m - 10.0).abs() < 1e-9);
        assert!((turned.y_m - 6.0).abs() < 1e-9);
    }

    /// A wall from (1, 1) to (5, 4) is 5 m long.
    #[test]
    fn a_wall_finds_the_nearest_place_on_it() {
        let wall = Wall::new(Point::new(1.0, 1.0), Point::new(5.0, 4.0), 0.2);

        assert_eq!(wall.length_m(), 5.0);
        assert_eq!(wall.point_at(2.5), Point::new(3.0, 2.5));

        // On the wall: its foot is the point itself.
        let (along_m, off_m) = wall.foot(Point::new(3.0, 2.5));
        assert!((along_m - 2.5).abs() < 1e-9 && off_m < 1e-9);

        // Beside the middle by 1 m at a right angle (to the lower left of a wall that runs down
        // to the right), and beyond the end: kept at the end.
        let (along_m, off_m) = wall.foot(Point::new(3.0 + 0.6, 2.5 - 0.8));
        assert!((along_m - 2.5).abs() < 1e-9 && (off_m - 1.0).abs() < 1e-9);
        assert_eq!(wall.foot(Point::new(9.0, 4.0)).0, 5.0);
        assert_eq!(wall.foot(Point::new(-9.0, 1.0)).0, 0.0);
    }

    #[test]
    fn an_opening_spans_its_width_about_its_centre() {
        let door = Opening::new(OpeningKind::Door, 4.0, 0.9);

        assert_eq!(door.span_m(), (3.55, 4.45));
        assert_eq!(OpeningKind::Door.default_width_m(), 0.9);
        assert_eq!(OpeningKind::Window.default_width_m(), 1.2);
    }
}
