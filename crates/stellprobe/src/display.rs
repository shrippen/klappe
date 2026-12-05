use klappe_model::{Background, Dash, FigureColor, Fill, FloorPlan, Point, Pose, Project, SetPlan};

use crate::axis::axis_at;
use crate::card::note_card;
use crate::light::{lamps, light_items, Lamp};
use crate::prop::set_at;

mod cameras;
mod detail;
mod drawings;
mod figures;
mod handles;
mod images;
mod lengths;
mod objects;
mod role;

use cameras::camera_items;
pub(crate) use detail::cone;
pub use detail::{Aids, Cones, Detail, Lengths};
use drawings::{drawing_items, sketch_items};
use figures::{figure_items, nose};
pub use handles::{
    drawing_edge_places, drawing_handle_places, handles, image_grip_place, object_grip_place, Bend,
    LightGrip, ObjectGrip, OpeningEnd,
};
use images::image_items;
use lengths::length_items;
pub use objects::label_point;
pub(crate) use objects::object_corners;
use objects::{set_items, track_items};

/// What the GUI draws and the export writes, back to front, in metres (planung/KONZEPT.md,
/// section 4). Colours are roles; the GUI maps them to Kante.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DisplayList {
    pub items: Vec<Item>,
    /// What each lamp of the plan is, for a printed legend (LH-51).
    pub lamps: Vec<Lamp>,
    pub width_m: f64,
    pub depth_m: f64,
}

/// Between the parts of a caption, e.g. a mark's number and its height: "2 · 35 m".
const CAPTION_JOIN: &str = " · ";

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub role: Role,
    pub shape: Shape,
    /// Text drawn next to the shape, e.g. a figure's name or a mark's number.
    pub label: Option<String>,
    /// What the item belongs to, for selection and tooltips.
    pub source: Option<Source>,
    /// How strongly it is drawn, 0 to 1: below 1 for a figure fading in or out (LH-26).
    pub opacity: f64,
}

/// The words a mark's caption gives a pose other than standing (LH-22): "sitzt", "liegt".
/// The caller fills them from its translation catalogue.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PoseWords {
    pub sitting: String,
    pub lying: String,
}

impl PoseWords {
    /// The word for `pose`; `None` for standing, the usual pose, and for an empty word.
    fn of(&self, pose: Pose) -> Option<&str> {
        let word = match pose {
            Pose::Standing => return None,
            Pose::Sitting => &self.sitting,
            Pose::Lying => &self.lying,
        };

        Some(word.as_str()).filter(|w| !w.is_empty())
    }
}

impl Item {
    /// The text to draw next to the shape: the label, for a drone's mark its height with
    /// `unit_m` ("2 · 35 m", or "35 m" without a number), for a numbered figure mark its
    /// pose unless standing ("2 · sitzt", LH-22); `None` for no text.
    pub fn caption(&self, unit_m: &str, poses: &PoseWords) -> Option<String> {
        let label = self.label.as_ref().filter(|l| !l.is_empty());
        let extra = match self.role {
            Role::CameraMark {
                height_m: Some(height_m),
            } => Some(format!("{height_m} {unit_m}")),
            // The chevrons of a mark carry no number, and so no word.
            Role::Mark(_, pose) if label.is_some() => poses.of(pose).map(str::to_owned),
            _ => None,
        };
        let Some(extra) = extra else {
            return label.cloned();
        };

        Some(match label {
            Some(label) => format!("{label}{CAPTION_JOIN}{extra}"),
            None => extra,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Line {
        from: Point,
        to: Point,
        width_m: f64,
    },
    Polyline {
        points: Vec<Point>,
    },
    Polygon {
        points: Vec<Point>,
    },
    Circle {
        center: Point,
        radius_m: f64,
    },
    /// A picture file of the project folder, `width_m` by `depth_m` from its top left corner
    /// `at`, turned clockwise about `at`. The list names the file; reading it is the caller's.
    Image {
        file: String,
        at: Point,
        width_m: f64,
        depth_m: f64,
        rotation_deg: f64,
        opacity: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The set's background image, behind everything else.
    Background,
    /// A photo or sketch placed on the plan (LH-18): its picture, when the file can be read,
    /// and the frame that is the element, with the file's name while there is no picture.
    Picture,
    Wall,
    /// A door in a wall (LH-10): the leaf and the quarter circle it swings through.
    Door,
    /// A window in a wall (LH-10): two thin lines in the gap.
    Window,
    Object,
    LightBeam,
    Light,
    /// Sunlight through a window on the floor (LH-52): a patch under the set's walls.
    SunPatch,
    /// The arrow of the sun's direction of travel (LH-52), its azimuth and elevation as label.
    SunRay,
    /// The arrow of north (LH-52).
    North,
    Axis,
    /// One run of a camera's way, in the line its rig has (LH-33).
    CameraPath {
        dash: Dash,
    },
    Frustum,
    /// A camera's body, in the camera's colour (LH-111, `FloorPlan::camera_color`); `None`
    /// keeps the camera yellow of cone, path and marks (decided by the owner, 04.12.2026).
    Camera(Option<FigureColor>),
    /// A text pinned to the plan (LH-16): a card, top left at the note's place, the wrapped text
    /// as its label.
    Note,
    /// A line, outline or area drawn by hand (LH-19).
    Drawing {
        color: FigureColor,
        dash: Dash,
        fill: Fill,
    },
    /// A stroke of the sketch pen (LH-120), a polyline over the whole plan.
    Sketch,
    /// The filled head of an arrow, in the arrow's colour.
    ArrowHead(FigureColor),
    FigurePath(FigureColor),
    /// The dashed line from a selected figure to its gaze cross (D-64).
    GazeLine,
    /// A grip on the selected element (drawing, note, image, door or window, lamp, object); only
    /// drawn while it is selected. The element it belongs to is `Source::owner` of the
    /// item's source.
    Handle,
    /// The grip that bends the way to a mark (LH-21); only drawn for a selected way.
    FigureHandle(FigureColor),
    CameraHandle,
    /// A mark in the colour of its figure, with the figure's pose there (LH-22); a mark of an
    /// object's way stands, as it has no pose.
    Mark(FigureColor, Pose),
    Figure(FigureColor),
    /// A dot inside a group's body; in the body's colour it would vanish.
    GroupDot,
    /// The height of the set object beside it (LH-93), in whole centimetres; `None` while
    /// the object has none. A caption at the item's point, no shape.
    Height {
        cm: Option<u32>,
    },
    /// The shots that use a camera, "14.1 · 14.3" (D-48): a caption below its body. Only the
    /// window's list has it.
    ShotTag,
    /// "VFX" and the numbers of the shots of a camera that ask for VFX (LH-127), "VFX 14.3": a
    /// caption above its body, on screen and on paper.
    VfxTag,
    /// The length of a wall in whole centimetres (D-48): a caption beside it, no shape; the
    /// surface words it in its language, as a `Height`. Only the window's list has it.
    WallLength {
        cm: u32,
    },
    /// A mark of a camera that moves (D-48), numbered 1, 2, 3 … like a figure's, joined by its
    /// path; a click on it selects that mark (`Source::CameraMark`). Only the window's list numbers them (the
    /// label). A drone's marks carry their height in whole metres, numbered or not, on screen
    /// and on paper (D-60); the surface words it with its unit (`Item::caption`).
    CameraMark {
        height_m: Option<u32>,
    },
}

impl Source {
    /// The element a grip of this source stands for: a click on the grip selects it, its layer
    /// is the grip's. `None` for an element, and for a grip on a way's bend, which is selected
    /// itself (it is the bend to straighten).
    pub fn owner(&self) -> Option<Source> {
        match self {
            Source::DrawingPoint { drawing, .. } | Source::DrawingEdge { drawing, .. } => {
                Some(Source::Drawing(drawing.clone()))
            }
            Source::NoteWidth(note) => Some(Source::Note(note.clone())),
            Source::ImageSize(image) => Some(Source::Image(image.clone())),
            Source::ObjectGrip { object, .. } => Some(Source::Object(object.clone())),
            Source::OpeningEdge { wall, index, .. } => Some(Source::Opening {
                wall: *wall,
                index: *index,
            }),
            Source::LightGrip { light, .. } => Some(Source::Light(light.clone())),
            Source::Gaze(character) => Some(Source::Figure(character.clone())),
            // Elements, and the bend grips of a way, which are selected themselves.
            Source::Object(_)
            | Source::Light(_)
            | Source::Camera(_)
            | Source::Figure(_)
            | Source::Mark { .. }
            | Source::CameraMark { .. }
            | Source::ObjectMark { .. }
            | Source::FigureVia { .. }
            | Source::CameraVia { .. }
            | Source::Wall(_)
            | Source::Opening { .. }
            | Source::Note(_)
            | Source::Image(_)
            | Source::Drawing(_) => None,
        }
    }

    /// Whether a click on this grip selects the grip itself, not its element: a drawing's point,
    /// a free form's point (both so Delete takes the point out) and the bend of a way (the bend to
    /// straighten).
    pub fn selected_itself(&self) -> bool {
        matches!(
            self,
            Source::DrawingPoint { .. }
                | Source::ObjectGrip {
                    grip: ObjectGrip::Point(_),
                    ..
                }
                | Source::FigureVia { .. }
                | Source::CameraVia { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub enum Source {
    Object(String),
    Light(String),
    Camera(String),
    Figure(String),
    Mark {
        character: String,
        index: usize,
    },
    /// Mark `index` of a set object's track (LH-24).
    ObjectMark {
        object: String,
        index: usize,
    },
    /// A grip on the way to mark `index` of a character's track (LH-21).
    FigureVia {
        character: String,
        index: usize,
        bend: Bend,
    },
    /// Mark `index` of a camera, picked by its circle (D-69); the camera itself stands for its
    /// mark at the playhead.
    CameraMark {
        camera: String,
        index: usize,
    },
    /// A grip on the way to mark `index` of a camera (LH-21).
    CameraVia {
        camera: String,
        index: usize,
        bend: Bend,
    },
    /// Index into the set's walls.
    Wall(usize),
    /// Opening `index` of the set's wall `wall` (LH-10).
    Opening {
        wall: usize,
        index: usize,
    },
    /// The grip on one end of opening `index` of wall `wall`, on the wall's middle line
    /// (LH-10): drag to set that end, the other stays.
    OpeningEdge {
        wall: usize,
        index: usize,
        end: OpeningEnd,
    },
    /// The gaze cross of a character's figure (D-64): drag it onto an element, or anywhere, to
    /// make the figure look there from the playhead on.
    Gaze(String),
    /// A grip on the far edge of a lamp's beam (LH-50): drag to turn the lamp or set its beam.
    LightGrip {
        light: String,
        grip: LightGrip,
    },
    /// The grip just outside the right or bottom edge of a set object's box (LH-25): drag to
    /// set its width or depth, the left or top edge stays.
    ObjectGrip {
        object: String,
        grip: ObjectGrip,
    },
    Note(String),
    /// The grip in the middle of the right edge of a note's card (LH-16): drag to set its width.
    NoteWidth(String),
    /// A photo or sketch (LH-18).
    Image(String),
    /// The grip just outside the middle of the right edge of an image (LH-18): drag to set its
    /// width, the left edge stays.
    ImageSize(String),
    Drawing(String),
    /// Point or corner `index` of a drawing (LH-19): a grip. A rectangle or ellipse has its
    /// four corners, clockwise from the top left before the turn.
    DrawingPoint {
        drawing: String,
        index: usize,
    },
    /// The grip halfway along the edge of an area from point `index` to the next (and from the
    /// last to the first): drag to make a point there (LH-19).
    DrawingEdge {
        drawing: String,
        index: usize,
    },
}

/// Figure body radius on the plan.
pub const FIGURE_RADIUS_M: f64 = 0.35;
/// Mark circles are smaller than the figure.
const MARK_RADIUS_M: f64 = 0.22;
/// Camera and lamp bodies.
pub(crate) const BODY_RADIUS_M: f64 = 0.25;
/// How long an arrow's head is, and how far its wings stand off the shaft.
const ARROW_HEAD_M: f64 = 0.45;
const ARROW_HEAD_HALF_DEG: f64 = 25.0;
/// Corners of the polygon an ellipse is drawn with.
const ELLIPSE_CORNERS: usize = 48;
/// How far a camera's view is drawn when the set gives no size.
const VIEW_REACH_FALLBACK_M: f64 = 8.0;
/// The sign of an appearing or leaving mark (LH-26): a chevron `ARM_M` long with arms
/// `CHEVRON_DEG` off its axis, `SIGN_GAP_M` clear of the mark's ring.
const SIGN_ARM_M: f64 = 0.16;
const SIGN_GAP_M: f64 = 0.1;
const CHEVRON_DEG: f64 = 40.0;
/// An item drawn at its own colour, see `Item::opacity`.
pub(crate) const FULL_OPACITY: f64 = 1.0;
/// The facing wedge: how far it reaches beyond the body and how wide it is.
const NOSE_M: f64 = 0.25;
/// How far a camera's body reaches from its place, nose included, in metres.
pub const CAMERA_REACH_M: f64 = BODY_RADIUS_M + NOSE_M;
const NOSE_HALF_DEG: f64 = 35.0;

/// The display list of a floor plan on its location's set at time `t_s` (LH-60).
/// `image_px` is the pixel size of an image file of the set, the background's included;
/// Stellprobe reads no files, so the caller looks them up. Without a size the background is
/// left out and an image is drawn as an empty frame with its file name.
pub fn render(
    project: &Project,
    set: &SetPlan,
    plan: &FloorPlan,
    t_s: f64,
    image_px: &dyn Fn(&str) -> Option<(u32, u32)>,
) -> DisplayList {
    render_in(project, set, plan, t_s, image_px, Detail::PRINT, &[])
}

/// `render` with the parts of the plan `detail` says (D-48). `vfx` are the ids of the VFX
/// checklist in use: only a need on one of them makes a shot a VFX shot (LH-127).
pub fn render_in(
    project: &Project,
    set: &SetPlan,
    plan: &FloorPlan,
    t_s: f64,
    image_px: &dyn Fn(&str) -> Option<(u32, u32)>,
    detail: Detail,
    vfx: &[String],
) -> DisplayList {
    let mut items = Vec::new();
    let reach_m = set_diagonal_m(set).unwrap_or(VIEW_REACH_FALLBACK_M);
    let set = &*set_at(set, plan, t_s);

    if let Some(background) = &set.background {
        if let Some(px) = image_px(&background.file) {
            background_item(background, px, &mut items);
        }
    }
    image_items(set, image_px, &mut items);
    set_items(set, &mut items);
    length_items(set, detail.lengths, &mut items);
    track_items(set, plan, &mut items);
    drawing_items(plan, &mut items);
    light_items(plan, detail.cones, &mut items);
    axis_items(plan, t_s, reach_m, &mut items);
    camera_items(plan, t_s, reach_m, detail, vfx, &mut items);
    figure_items(project, set, plan, t_s, &mut items);
    note_items(set, plan, &mut items);
    sketch_items(plan, &mut items);

    DisplayList {
        items,
        lamps: lamps(plan),
        width_m: set.width_m,
        depth_m: set.depth_m,
    }
}

fn set_diagonal_m(set: &SetPlan) -> Option<f64> {
    let d = set.width_m.hypot(set.depth_m);
    (d > 0.0).then_some(d)
}

/// The image keeps its aspect ratio: depth = width * pixel height / pixel width.
fn background_item(background: &Background, px: (u32, u32), items: &mut Vec<Item>) {
    let (width_px, height_px) = px;
    if width_px == 0 || height_px == 0 {
        return;
    }

    items.push(Item {
        role: Role::Background,
        shape: Shape::Image {
            file: background.file.clone(),
            at: background.at,
            width_m: background.width_m,
            depth_m: background.width_m * f64::from(height_px) / f64::from(width_px),
            rotation_deg: background.rotation_deg,
            opacity: background.opacity,
        },
        label: None,
        source: None,
        opacity: FULL_OPACITY,
    });
}

/// Notes lie on top of everything, so a figure never hides one. The plan's labels of figures
/// and marks (LH-118) are drawn as notes are.
fn note_items(set: &SetPlan, plan: &FloorPlan, items: &mut Vec<Item>) {
    for note in set.notes.iter().chain(&plan.labels) {
        let (points, wrapped) = note_card(note.at, note.width_m, note.rotation_deg, &note.text);
        items.push(Item {
            role: Role::Note,
            shape: Shape::Polygon { points },
            label: Some(wrapped),
            source: Some(Source::Note(note.id.clone())),
            opacity: FULL_OPACITY,
        });
    }
}

/// The axis drawn across the whole set, not only between the two figures.
fn axis_items(plan: &FloorPlan, t_s: f64, reach_m: f64, items: &mut Vec<Item>) {
    let Some(axis) = axis_at(plan, t_s) else {
        return;
    };
    let length = axis.a.distance_m(axis.b);
    if length == 0.0 {
        return;
    }

    let k = reach_m / length;
    let from = axis.a.lerp(axis.b, -k);
    let to = axis.a.lerp(axis.b, 1.0 + k);
    items.push(Item {
        role: Role::Axis,
        shape: Shape::Line {
            from,
            to,
            width_m: 0.0,
        },
        label: None,
        source: None,
        opacity: FULL_OPACITY,
    });
}

#[cfg(test)]
mod tests;
