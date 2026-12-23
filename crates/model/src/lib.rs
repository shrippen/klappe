//! Klappe's data model, shared by every module (planung/KONZEPT.md, section 4).
//!
//! ```text
//! Project
//! ├── characters   Character        (project-wide: Elisabeth, Burgvogt …)
//! ├── locations    Location → Set   (walls, objects, notes, images, background image)
//! ├── library      LibraryItem      (the project's own objects, LH-12)
//! ├── templates    Template         (the project's own set-ups, LH-07)
//! ├── views        SavedView        (named choices of visible layers, cameras, figures, LH-119)
//! ├── elements     Element          (the breakdown's things: costumes, props …, DB-60)
//! ├── team         Team             (persons, casting of the characters, contacts)
//! ├── looks        Look             (a character's named costume and make-up)
//! ├── schedules    Schedule → ShootDay → Strip (versions of the shooting schedule)
//! └── scenes       Scene → FloorPlan   (the register of what is shot: a scene or a content item,
//!                           by `kind`; its order is the project's order)
//!                           ├── sheet    Sheet       (the scene sheet: story day, elements, extras)
//!                           ├── figures  FigureTrack → Mark (time, place), Gaze (time, target)
//!                           ├── object_tracks ObjectTrack → ObjectMark (a set object's way, LH-24)
//!                           ├── cameras  Camera      → CameraMark
//!                           ├── lights   Light
//!                           ├── drawings Drawing  (lines, arrows, shapes)
//!                           ├── sketches Sketch   (freehand strokes of the pen, LH-120)
//!                           ├── shots    Shot (cut order = list order)
//!                           └── links    ScriptLink  (script element ↔ mark or shot)
//! ```
//!
//! Units are in the field names: metres (`_m`), degrees (`_deg`), seconds (`_s`), millimetres
//! (`_mm`), kelvin (`_k`), watts (`_w`). The plan's origin is its top left corner, x to the right,
//! y downwards (as drawn); 0° faces right (+x), angles grow clockwise on screen.

mod autocorrect;
mod binding;
mod blocked;
mod breakdown;
mod camera;
mod camera_color;
mod camera_preset;
mod curve;
mod drawing_style;
mod format_checks;
mod gaze;
mod geometry;
mod library;
mod light;
mod light_preset;
mod limits;
mod mark_check;
mod object_track;
mod page_lines;
mod paper;
mod place;
mod plan;
mod project;
mod register;
mod role_profile;
mod saved_view;
mod schedule;
mod script_setup;
mod set;
mod shot;
mod site;
mod sketch;
mod team;
mod template;
mod version;
mod vfx;
mod word_lists;

pub use autocorrect::{AutoRule, Autocorrect};
pub use binding::Binding;
pub use blocked::Blocked;
pub use breakdown::{
    Element, ElementCategory, ElementStatus, ElementUse, Look, Sheet, Strand, TextMark,
};
pub use camera::{Camera, CameraMark, Rig, Sensor, DEFAULT_ASPECT, DEFAULT_LENS_MM};
pub use camera_preset::{CameraBody, CameraPresets, LensSet};
pub use curve::Curve;
pub use drawing_style::{Dash, Fill};
pub use format_checks::{FormatCheck, FormatChecks, Switch};
pub use gaze::{Gaze, GazeTarget};
pub use geometry::{normalize_deg, Extent, Point, TurnedRect, FULL_TURN_DEG};
pub use library::{
    is_floor_offset_m, is_object_height_m, is_object_size_m, is_outline, outline_area_m2,
    outline_box, outline_label_point, BodyForm, FormBox, LibraryItem, ObjectShape, FREE_FORM_KIND,
    MAX_OBJECT_HEIGHT_M, MAX_OBJECT_M, MIN_OBJECT_HEIGHT_M, MIN_OBJECT_M,
};
pub use light::{Light, LightKind};
pub use light_preset::{is_beam_deg, is_power_w, is_temp_k, LightPreset, MIN_BEAM_DEG};
pub use limits::{
    is_aspect, is_camera_height_m, is_camera_lens_mm, is_hold_s, is_sensor_width_mm, is_tilt_deg,
    leg_rig, MAX_ASPECT, MAX_CAMERA_HEIGHT_M, MAX_CAMERA_LENS_MM, MAX_DRONE_HEIGHT_M,
    MAX_SENSOR_WIDTH_MM, MAX_SET_M, MAX_TILT_DEG, MIN_CAMERA_LENS_MM,
};
pub use mark_check::{
    camera_mark_fault, camera_mark_fault_no_height, figure_mark_fault, gaze_fault, gazes_fault,
    object_mark_fault, MarkFault,
};
pub use object_track::{ObjectMark, ObjectTrack};
pub use page_lines::PageLines;
pub use paper::{Orientation, Paper, PaperSetup};
pub use place::{same_place_name, similar_names, Place};
pub use plan::{
    Arrival, AxisPair, Departure, Drawing, DrawingShape, FigureTrack, FloorPlan, LinkTarget, Mark,
    Pose, ScriptLink,
};
pub use project::{
    character_key, is_figure_size_m, same_character_name, Character, FigureColor, Location,
    LocationKind, LocationProfile, Project, Scene, MAX_FIGURE_M, MAX_GROUP, MIN_FIGURE_M,
    MIN_GROUP,
};
pub use register::{
    free_random_id, id_from_seed, random_id, BookState, IdCase, Kind, LockedNumber, Print, SceneKey,
};
pub use role_profile::{Gender, RoleProfile, RoleSize, MAX_PLAYING_AGE};
pub use saved_view::SavedView;
pub use schedule::{
    DayKind, DayMeasure, FreeKind, FreeLine, LineTemplate, Schedule, ShootDay, SortKey, Strip,
    FIRST_UNIT,
};
pub use script_setup::{
    LineSlack, SceneContinued, SceneNumbering, ScriptLanguage, ScriptPaper, ScriptSetup,
    ScriptWords,
};
pub use set::{
    is_image_opacity, is_opening_width_m, Background, DoorSide, Hinge, Note, Opening, OpeningKind,
    PlanImage, SetObject, SetPlan, Venue, Wall, IMAGE_WIDTH_M, MIN_IMAGE_OPACITY,
    MIN_OPENING_WIDTH_M, NOTE_MIN_WIDTH_M, NOTE_WIDTH_M,
};
pub use shot::{Angle, Movement, Numbering, Shot, ShotSize, VersionOf};
pub use site::{Site, SunTime, MAX_UTC_OFFSET_MIN};
pub use sketch::Sketch;
pub use team::{Agency, Casting, Contact, Department, MailingList, Person, PersonDetails, Team};
pub use template::{Template, TemplateFigure};
pub use version::{is_version_date, PageStart, RevisionColor, Version};
pub use vfx::{Vfx, VfxPoint};

/// The version of the project format this model reads and writes (FORMAT.md).
pub const FORMAT_VERSION: u32 = 6;
pub use word_lists::{Daylight, TimeWord, WordList, WordLists};
