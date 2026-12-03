//! What a drawing tool does with a click, a drag or a key: the tool, the gesture and the
//! choice made in the tool bar become one plan edit. No geometry beyond the two points a
//! gesture hands over (agent.md); the session snaps them and does the work.

use klappe_services::{
    measure_angle_deg, read_number, Dash, DrawingShape, Field, FigureColor, Fill, Language, Layer,
    Lock, ObjectChange, OpeningKind, PlanEdit, Point, Range, ServiceError, Source, Unit,
    MIN_OBJECT_HEIGHT_M,
};

/// A new camera looks to the right (0°); the user turns it afterwards.
const NEW_CAMERA_FACING_DEG: f64 = 0.0;

/// Decimals a measured length shows.
const MEASURE_DECIMALS: usize = 2;

/// Decimals a measured angle shows.
const ANGLE_DECIMALS: usize = 1;

/// Between the length and the angle of a measurement caption.
pub const MEASURE_SEPARATOR: &str = " · ";

/// A height is kept in whole centimetres.
const CM_PER_M: f64 = 100.0;

/// Between the width and the depth of a typed room.
const ROOM_SIZE_SEPARATOR: char = ';';

/// How far from its first point a click still closes an area when nothing snaps, in metres.
const AREA_CLOSE_M: f64 = 0.4;

/// How a click closes an area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Closing {
    /// Within `AREA_CLOSE_M` of the first point: the click is exact, not snapped.
    Free,
    /// The click is snapped to a grid of this step (m) and lands on the first point.
    OnGrid(f64),
}

/// An area has an inside from three points on.
const MIN_AREA_POINTS: usize = 3;

/// What the drawing tools draw with: picked in the tool bar, kept until changed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawStyle {
    pub color: FigureColor,
    pub dash: Dash,
    pub fill: Fill,
}

impl Default for DrawStyle {
    fn default() -> Self {
        Self {
            color: FigureColor::Red,
            dash: Dash::Solid,
            fill: Fill::Outline,
        }
    }
}

impl DrawStyle {
    /// The names the tool bar spells; `None` when one of them is unknown.
    pub fn parse(color: &str, dash: &str, fill: &str) -> Option<DrawStyle> {
        Some(DrawStyle {
            color: FigureColor::from_name(color)?,
            dash: Dash::from_name(dash)?,
            fill: Fill::from_name(fill)?,
        })
    }
}

/// The tool of the tool bar together with what was picked for it.
#[derive(Debug, Clone, PartialEq)]
pub enum Tool {
    Select,
    Wall,
    /// A drag pulls up a rectangle of four walls (LH-96); a click does nothing.
    Room,
    /// Clicks set the points of a free form (LH-92), an object: a click on the first point
    /// closes it.
    FreeForm,
    /// A drag from an object or a wall changes its height: up is higher (LH-95).
    Height,
    /// A click on a wall sets a door or window in it (LH-10).
    Opening(OpeningKind),
    /// Library kind of the object a click sets.
    Object(String),
    /// Id of the character whose next mark a click sets.
    Figure(String),
    /// Id of the camera whose next mark a click sets; empty: a click sets a new camera.
    Camera(String),
    /// Id of the built-in lamp a click sets.
    Light(String),
    /// Two clicks on a stretch of known length scale the background; a drag moves it.
    Scale,
    /// Two clicks measure the distance between two points; the pointer shows it live. The
    /// measurement is no part of the plan.
    Measure,
    /// A click on empty ground pins a note (the text is asked next); a click on a note asks
    /// for its text again.
    Note,
    /// A click on the plan asks for an image file (the file dialog) and places it there
    /// (LH-18).
    Image,
    /// Drawing tools: a drag draws a line, an arrow, a rectangle or an ellipse between its
    /// two corners; clicks set the points of an area.
    Line,
    Arrow,
    Rect,
    Ellipse,
    Area,
    /// The sketch pen (LH-120): a drag draws a freehand stroke on the sketch layer.
    Sketch,
}

impl Tool {
    /// `name` as the tool bar spells it (`select`, `wall` …); `choice` is the value picked in
    /// the tool's list (object kind, character id, camera id, lamp id). `None` for an unknown name or
    /// a choice the tool cannot use.
    pub fn parse(name: &str, choice: &str) -> Option<Tool> {
        match name {
            "select" => Some(Tool::Select),
            "wall" => Some(Tool::Wall),
            "object" => Some(Tool::Object(choice.to_owned())),
            "figure" => Some(Tool::Figure(choice.to_owned())),
            "camera" => Some(Tool::Camera(choice.to_owned())),
            "scale" => Some(Tool::Scale),
            "measure" => Some(Tool::Measure),
            "note" => Some(Tool::Note),
            "line" => Some(Tool::Line),
            "arrow" => Some(Tool::Arrow),
            "rect" => Some(Tool::Rect),
            "ellipse" => Some(Tool::Ellipse),
            "area" => Some(Tool::Area),
            "light" => Some(Tool::Light(choice.to_owned())),
            _ => plain_tool(name),
        }
    }
}

/// The tools of the room, free form, height, image, sketch pen, door and window, which take no
/// choice.
fn plain_tool(name: &str) -> Option<Tool> {
    match name {
        "room" => Some(Tool::Room),
        "freeform" => Some(Tool::FreeForm),
        "height" => Some(Tool::Height),
        "image" => Some(Tool::Image),
        "sketch" => Some(Tool::Sketch),
        "door" => Some(Tool::Opening(OpeningKind::Door)),
        "window" => Some(Tool::Opening(OpeningKind::Window)),
        _ => None,
    }
}

/// A click at `at`: the tools that put something there. Select only selects, which is no edit.
pub fn click_edit(tool: &Tool, at: Point) -> Option<PlanEdit> {
    match tool {
        Tool::Select
        | Tool::Wall
        | Tool::Room
        | Tool::FreeForm
        | Tool::Height
        | Tool::Scale
        | Tool::Measure
        | Tool::Note
        | Tool::Image
        | Tool::Line
        | Tool::Arrow
        | Tool::Rect
        | Tool::Ellipse
        | Tool::Area
        | Tool::Sketch => None,
        Tool::Opening(kind) => Some(PlanEdit::AddOpening { kind: *kind, at }),
        Tool::Object(kind) if kind.is_empty() => None,
        Tool::Object(kind) => Some(PlanEdit::AddObject {
            kind: kind.clone(),
            at,
        }),
        Tool::Figure(character) if character.is_empty() => None,
        Tool::Figure(character) => Some(PlanEdit::AddMark {
            character: character.clone(),
            at,
        }),
        Tool::Camera(camera) if camera.is_empty() => Some(PlanEdit::AddCamera {
            at,
            facing_deg: NEW_CAMERA_FACING_DEG,
        }),
        Tool::Camera(camera) => Some(PlanEdit::AddCameraMark {
            camera: camera.clone(),
            at,
        }),
        Tool::Light(preset) if preset.is_empty() => None,
        Tool::Light(preset) => Some(PlanEdit::AddLight {
            preset: preset.clone(),
            at,
        }),
    }
}

/// A drag from `from` to `to` that began on `grabbed` (`None`: empty ground). Select moves what
/// it grabbed by the distance dragged, so the grab point stays under the pointer; Wall draws
/// from start to end wherever it began; Scale moves the background by the distance dragged.
/// The points of a wall are expected snapped already.
pub fn drag_edit(
    tool: &Tool,
    grabbed: Option<&Source>,
    from: Point,
    to: Point,
) -> Option<PlanEdit> {
    match tool {
        Tool::Select => grabbed.map(|source| PlanEdit::Shift {
            source: source.clone(),
            dx_m: to.x_m - from.x_m,
            dy_m: to.y_m - from.y_m,
        }),
        Tool::Wall if from == to => None,
        Tool::Wall => Some(PlanEdit::AddWall { from, to }),
        Tool::Room if from.x_m == to.x_m || from.y_m == to.y_m => None,
        Tool::Room => Some(PlanEdit::AddRoom { from, to }),
        Tool::Scale if from == to => None,
        Tool::Scale => Some(PlanEdit::MoveBackground {
            dx_m: to.x_m - from.x_m,
            dy_m: to.y_m - from.y_m,
        }),
        _ => None,
    }
}

/// A wall typed by its length (LH-95): from `from` toward the pointer at `toward`, `text`
/// metres long (comma or point). `None` while the pointer stands on the start: no direction.
pub fn wall_of_length(from: Point, toward: Point, text: &str) -> Typed {
    if from == toward {
        return None;
    }

    let (dx_m, dy_m) = (toward.x_m - from.x_m, toward.y_m - from.y_m);
    let reach_m = dx_m.hypot(dy_m);
    let typed = length_m(Field::Distance, text);

    Some(typed.map(|length_m| PlanEdit::AddWall {
        from,
        to: Point::new(
            from.x_m + dx_m / reach_m * length_m,
            from.y_m + dy_m / reach_m * length_m,
        ),
    }))
}

/// A room typed by its size (LH-96): `text` is `width;depth` in metres (comma or point). The
/// room spans from `from` toward the pointer at `toward`, the width along x and the depth
/// along y, each to the side the pointer is on. `None` while the pointer stands on the start.
pub fn room_of_size(from: Point, toward: Point, text: &str) -> Typed {
    if from == toward {
        return None;
    }

    let sides = text.split_once(ROOM_SIZE_SEPARATOR);
    let Some((width, depth)) = sides else {
        return Some(Err(ServiceError::BadValue {
            field: Field::Distance,
            value: text.to_owned(),
        }));
    };
    let sizes =
        length_m(Field::Distance, width).and_then(|w| Ok((w, length_m(Field::Distance, depth)?)));

    // A pointer straight above or below the start still builds to the right, or down.
    let side = |pointer_m: f64, start_m: f64| if pointer_m < start_m { -1.0 } else { 1.0 };
    let (x_side, y_side) = (side(toward.x_m, from.x_m), side(toward.y_m, from.y_m));

    Some(sizes.map(|(width_m, depth_m)| PlanEdit::AddRoom {
        from,
        to: Point::new(from.x_m + x_side * width_m, from.y_m + y_side * depth_m),
    }))
}

/// A drag of the height tool that began on `grabbed`, which stood `start_m` tall: it is
/// `lift_m` taller (negative: lower), in whole centimetres and not under the least height.
/// `None` for anything but an object or a wall.
pub fn height_edit(grabbed: &Source, start_m: f64, lift_m: f64) -> Option<PlanEdit> {
    let cm = ((start_m + lift_m) * CM_PER_M).round();
    let height_m = Some((cm / CM_PER_M).max(MIN_OBJECT_HEIGHT_M));

    match grabbed {
        Source::Object(_) => Some(PlanEdit::SetObjectHeight {
            source: grabbed.clone(),
            height_m,
        }),
        Source::Wall(_) => Some(PlanEdit::SetWallHeight {
            source: grabbed.clone(),
            height_m,
        }),
        _ => None,
    }
}

/// A drag with a drawing tool from `from` to `to` (both snapped already): the drawing it
/// makes. `None` for the other tools, for a drag that goes nowhere, and for a rectangle or
/// ellipse without width or height.
pub fn draw_edit(tool: &Tool, style: DrawStyle, from: Point, to: Point) -> Option<PlanEdit> {
    let boxed = from.x_m != to.x_m && from.y_m != to.y_m;
    let shape = match tool {
        Tool::Line if from != to => DrawingShape::Line { from, to },
        Tool::Arrow if from != to => DrawingShape::Arrow { from, to },
        Tool::Rect if boxed => DrawingShape::Rect { from, to },
        Tool::Ellipse if boxed => DrawingShape::Ellipse { from, to },
        _ => return None,
    };

    Some(add_drawing(shape, style))
}

fn add_drawing(shape: DrawingShape, style: DrawStyle) -> PlanEdit {
    PlanEdit::AddDrawing {
        shape,
        color: style.color,
        dash: style.dash,
        fill: style.fill,
    }
}

/// Where a click lands on the plan: `snap` puts it on the grid. The scale tool keeps the
/// exact point: a stretch measured on the grid gives a wrong scale.
pub fn lands_at(tool: &Tool, at: Point, snap: impl Fn(Point) -> Point) -> Point {
    if *tool == Tool::Scale {
        return at;
    }

    snap(at)
}

/// Whether the plan on screen has a background image to scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backdrop {
    Missing,
    Present,
}

/// What a drag holds: picked once when it starts, kept until it ends. Picking again on every
/// step found other things as the selection changed (a figure's path handle on the figure).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Grip {
    #[default]
    Free,
    Held(Option<Source>),
    /// A typed measure ended the drag (`wall_of_length`, `room_of_size`): its steps do nothing until the release.
    Spent,
}

impl Grip {
    /// The element this drag moves: `pick`'s answer on the first step, the same after.
    pub fn take(self, pick: impl FnOnce() -> Option<Source>) -> (Grip, Option<Source>) {
        if self == Grip::Spent {
            return (Grip::Spent, None);
        }

        let grabbed = match self {
            Grip::Held(held) => held,
            Grip::Spent => None,
            Grip::Free => pick(),
        };

        (Grip::Held(grabbed.clone()), grabbed)
    }

    /// The grip after a step: kept while moving, let go when the drag is done.
    pub fn after(self, phase: DragPhase) -> Grip {
        match phase {
            DragPhase::Moving => self,
            DragPhase::Done => Grip::Free,
        }
    }
}

/// How far the scale gesture has come: the points picked so far.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ScaleStep {
    #[default]
    Idle,
    First(Point),
    Both(Point, Point),
}

impl ScaleStep {
    /// A click at `at`: the first or the second point. A second click on the first point
    /// changes nothing (no stretch); a click after both points starts over.
    pub fn click(self, at: Point) -> ScaleStep {
        match self {
            ScaleStep::First(first) if first == at => self,
            ScaleStep::First(first) => ScaleStep::Both(first, at),
            ScaleStep::Idle | ScaleStep::Both(..) => ScaleStep::First(at),
        }
    }

    /// The points still valid once the plan shows `backdrop` (undo can take the image away).
    pub fn under(self, backdrop: Backdrop) -> ScaleStep {
        match backdrop {
            Backdrop::Missing => ScaleStep::Idle,
            Backdrop::Present => self,
        }
    }

    /// The points picked, for the preview on the plan.
    pub fn points(self) -> Vec<Point> {
        match self {
            ScaleStep::Idle => Vec::new(),
            ScaleStep::First(a) => vec![a],
            ScaleStep::Both(a, b) => vec![a, b],
        }
    }
}

/// How far the measuring gesture has come. `Start` has the first point, `Live` follows the
/// pointer to a second one, `Held` is the finished measurement.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum MeasureStep {
    #[default]
    Idle,
    Start(Point),
    Live(Point, Point),
    Held(Point, Point),
}

impl MeasureStep {
    /// A click at `at`: the first point, or the second. A second click on the first point
    /// changes nothing; a click on a held measurement starts a new one.
    pub fn click(self, at: Point) -> MeasureStep {
        match self {
            MeasureStep::Start(first) | MeasureStep::Live(first, _) if first == at => {
                MeasureStep::Start(first)
            }
            MeasureStep::Start(first) | MeasureStep::Live(first, _) => MeasureStep::Held(first, at),
            MeasureStep::Idle | MeasureStep::Held(..) => MeasureStep::Start(at),
        }
    }

    /// The pointer at `at`: it moves the open end of a measurement not yet held.
    pub fn hover(self, at: Point) -> MeasureStep {
        match self {
            MeasureStep::Start(first) | MeasureStep::Live(first, _) => MeasureStep::Live(first, at),
            MeasureStep::Idle | MeasureStep::Held(..) => self,
        }
    }

    /// The points to show: the first alone, or both with the line between them.
    pub fn points(self) -> Vec<Point> {
        match self {
            MeasureStep::Idle => Vec::new(),
            MeasureStep::Start(a) => vec![a],
            MeasureStep::Live(a, b) | MeasureStep::Held(a, b) => vec![a, b],
        }
    }

    /// The distance between the two points, once there are two.
    pub fn length_m(self) -> Option<f64> {
        match self {
            MeasureStep::Idle | MeasureStep::Start(_) => None,
            MeasureStep::Live(a, b) | MeasureStep::Held(a, b) => Some(a.distance_m(b)),
        }
    }

    /// The direction from the first point to the second, as the session counts it. `None`
    /// while there are not two points or they coincide.
    pub fn angle_deg(self) -> Option<f64> {
        let (MeasureStep::Live(a, b) | MeasureStep::Held(a, b)) = self else {
            return None;
        };

        measure_angle_deg(a, b, ANGLE_DECIMALS)
    }
}

/// `value` with at most `decimals` places, no trailing zeros, the catalogue's decimal
/// separator.
fn number_text(value: f64, decimals: usize, decimal: &str) -> String {
    let fixed = format!("{value:.decimals$}");

    fixed
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', decimal)
}

/// `length_m` as the caption of a measurement: two decimals at most, the catalogue's decimal
/// separator and unit ("4,25 m").
pub fn length_text(length_m: f64, decimal: &str, unit: &str) -> String {
    format!(
        "{} {unit}",
        number_text(length_m, MEASURE_DECIMALS, decimal)
    )
}

/// `angle_deg` as the caption of a measurement: one decimal at most ("26,6°").
pub fn angle_text(angle_deg: f64, decimal: &str, unit: &str) -> String {
    format!("{}{unit}", number_text(angle_deg, ANGLE_DECIMALS, decimal))
}

/// The points of an area or a free form picked so far; it is made on closing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AreaDraft(Vec<Point>);

impl AreaDraft {
    /// The draft with `at` as its next point. A click on the point before changes nothing
    /// (a double click is no new corner).
    pub fn click(mut self, at: Point) -> AreaDraft {
        if self.0.last() != Some(&at) {
            self.0.push(at);
        }

        self
    }

    /// Whether a click at `at` closes the area: it has three points and `at` is on the first.
    pub fn closes(&self, at: Point, closing: Closing) -> bool {
        let Some(first) = self.0.first() else {
            return false;
        };
        if self.0.len() < MIN_AREA_POINTS {
            return false;
        }

        match closing {
            Closing::Free => first.distance_m(at) <= AREA_CLOSE_M,
            Closing::OnGrid(step_m) => first.distance_m(at) < step_m / 2.0,
        }
    }

    /// The points picked, for the preview on the plan.
    pub fn points(&self) -> &[Point] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The area closed from its draft; `None` below three points.
pub fn area_edit(draft: &AreaDraft, style: DrawStyle) -> Option<PlanEdit> {
    if draft.0.len() < MIN_AREA_POINTS {
        return None;
    }

    Some(add_drawing(
        DrawingShape::Area {
            points: draft.0.clone(),
        },
        style,
    ))
}

/// The free form closed from its draft (LH-92); `None` below three points.
pub fn form_edit(draft: &AreaDraft) -> Option<PlanEdit> {
    if draft.0.len() < MIN_AREA_POINTS {
        return None;
    }

    Some(PlanEdit::AddShape {
        points: draft.0.clone(),
    })
}

/// The layer the points of `tool`'s draft end up on: a free form is an object of the set.
pub fn draft_layer(tool: &Tool) -> Layer {
    match tool {
        Tool::FreeForm => Layer::Set,
        _ => Layer::Drawings,
    }
}

/// Whether the area or free form tool may take points: not while its layer is locked, or the
/// points would be lost on the refused edit.
pub fn layer_open(layer: Layer, lock: Lock) -> Result<(), ServiceError> {
    match lock {
        Lock::Locked => Err(ServiceError::Locked(layer)),
        Lock::Unlocked => Ok(()),
    }
}

/// A note whose text is being asked: a new one at a place, or an existing one by id.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum NoteDraft {
    #[default]
    Idle,
    New(Point),
    Edit(String),
    /// A new note bound to an element (LH-118).
    Label(Source),
    /// A new note bound to the mark the camera stands at, or is leaving, at the playhead
    /// (LH-118).
    MarkLabel(Source),
}

impl NoteDraft {
    /// A click of the note tool at `at`: on a note it edits that one, else a new one goes
    /// there.
    pub fn click(at: Point, picked: Option<&Source>) -> NoteDraft {
        match picked {
            Some(Source::Note(id)) => NoteDraft::Edit(id.clone()),
            _ => NoteDraft::New(at),
        }
    }
}

/// Whether the note tool may ask for a text: not while the notes layer is locked, or the
/// typed text would be lost on the refused edit.
pub fn note_open(lock: Lock) -> Result<(), ServiceError> {
    match lock {
        Lock::Locked => Err(ServiceError::Locked(Layer::Notes)),
        Lock::Unlocked => Ok(()),
    }
}

/// The image file the dialog picked, placed centred at `at` (LH-18). `file` is a path or a
/// `file://` URL.
pub fn image_edit(file: &str, at: Point) -> PlanEdit {
    PlanEdit::AddImage {
        source: crate::fileurl::to_path(file),
        at,
    }
}

/// The image files dropped on the plan, in a row from `at` (LH-18), in one edit. `files_json`
/// is a JSON list of paths or `file://` URLs; `None` for anything else or an empty list.
pub fn images_edit(files_json: &str, at: Point) -> Option<PlanEdit> {
    let files: Vec<String> = serde_json::from_str(files_json).ok()?;
    if files.is_empty() {
        return None;
    }

    Some(PlanEdit::AddImages {
        sources: files.iter().map(|f| crate::fileurl::to_path(f)).collect(),
        at,
    })
}

/// The status line after a drop that left out `skipped` files in no image format; `None`
/// when it left out none.
pub fn skipped_text(language: Language, skipped: i32) -> Option<String> {
    (skipped > 0).then(|| {
        language
            .text("image.skipped")
            .replace("{count}", &skipped.to_string())
    })
}

/// The text typed for the draft as an edit; `None` without a draft or for a text of only
/// blanks.
pub fn note_edit(draft: &NoteDraft, text: &str) -> Option<PlanEdit> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }

    match draft {
        NoteDraft::Idle => None,
        NoteDraft::New(at) => Some(PlanEdit::AddNote {
            at: *at,
            text: text.to_owned(),
        }),
        NoteDraft::Edit(id) => Some(PlanEdit::EditNote {
            id: id.clone(),
            text: text.to_owned(),
        }),
        NoteDraft::Label(source) => Some(PlanEdit::SetObject {
            source: source.clone(),
            change: ObjectChange::Label(text.to_owned()),
        }),
        NoteDraft::MarkLabel(source) => Some(PlanEdit::SetObject {
            source: source.clone(),
            change: ObjectChange::LabelMark(text.to_owned()),
        }),
    }
}

/// What a typed field makes of the selection: `None` when the selection does not fit the
/// field, an error (for the status line) when the text is no value.
pub type Typed = Option<Result<PlanEdit, ServiceError>>;

/// The edit a typed field made, if it made one.
#[cfg(test)]
pub(crate) fn edit_of(typed: Typed) -> Option<PlanEdit> {
    typed?.ok()
}

/// A length in metres as typed, more than zero.
pub(crate) fn length_m(field: Field, text: &str) -> Result<f64, ServiceError> {
    read_number(field, text, Unit::Metre, Range::Positive)
}

/// Both points picked and a length typed: the scale edit. `None` until then.
pub fn scale_edit(step: ScaleStep, distance: &str) -> Typed {
    let ScaleStep::Both(from, to) = step else {
        return None;
    };
    let distance_m = length_m(Field::Distance, distance);

    Some(distance_m.map(|distance_m| PlanEdit::Calibrate {
        from,
        to,
        distance_m,
    }))
}

/// Where a drag stands: still moving, or let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPhase {
    Moving,
    Done,
}

/// What one step of a drag shows.
#[derive(Debug, Clone, PartialEq)]
pub enum DragStep {
    /// The plan as the edit would leave it; the project stays.
    Preview(PlanEdit),
    /// The edit applied to the project.
    Commit(PlanEdit),
    /// The project as it is: no edit, so no earlier preview may stay on screen.
    Restore,
    /// No edit and no preview on screen: nothing to redraw.
    Nothing,
}

/// Whether the plan on screen shows a preview instead of the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preview {
    Hidden,
    Shown,
}

/// What a drag step does, given what the screen shows: a drag without edit (tools that do not
/// drag) must not redraw the plan on every mouse move.
pub fn drag_step(edit: Option<PlanEdit>, phase: DragPhase, shown: Preview) -> DragStep {
    match (edit, phase) {
        (None, _) if shown == Preview::Hidden => DragStep::Nothing,
        (None, _) => DragStep::Restore,
        (Some(edit), DragPhase::Moving) => DragStep::Preview(edit),
        (Some(edit), DragPhase::Done) => DragStep::Commit(edit),
    }
}

#[cfg(test)]
mod tests;
