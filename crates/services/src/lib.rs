//! The project session (planung/KONZEPT.md, section 4): the one layer GUI, TUI and CLI call.
//!
//! ```text
//! app / tui / cli
//!        │  open, select_scene, set_time, edit_shot, undo, save
//!        ▼
//!     Session ──► store (files)   stellprobe (display list, axis)   script (Fountain)
//!        │
//!        └─► views: ShotRow, Track, ScriptLine  (plain data, ready to show)
//! ```

mod abgleich;
mod answer_way;
mod book;
mod camera_edit;
mod cast_number;
mod catalog;
mod edit;
mod error;
mod error_text;
mod example;
mod export_format;
mod field;
mod figure_file;
mod figures;
mod folder;
mod library;
mod light_edit;
mod lint_text;
mod load;
mod material;
mod measure;
mod number;
mod outline_info;
mod outside_text;
mod page_lines;
mod place_file;
mod placeholders;
mod places;
mod plan_edit;
mod project_edit;
mod recipients;
mod removal;
mod report;
mod scene_location;
mod scene_number;
mod scene_text;
mod script_format;
mod script_pages;
mod script_part;
mod script_refs;
mod session;
mod set_data;
mod sheet_time;
mod shot_edit;
mod sides;
mod start;
mod sun_input;
mod templates;
mod typed_plan;
mod unique_name;
mod versions;
mod vfx;
mod video_options;
mod views;

pub use abgleich::{
    read_konto, remove_konto, write_konto, Abgleich, ConflictKind, Held, HeldReason, HeldStep,
    Keep, Konflikt, Konto, Lauf, NextcloudLogin, Ordner, SyncAction, SyncProblem, SyncSide,
};
pub use book::{BookReport, Candidate, Choice, ImportReport, PendingScene};
pub use catalog::Language;
pub use edit::ShotField;
pub use error::ServiceError;
pub use error_text::{book_report_text, device_notice, error_text, load_notes_text};
pub use example::{copy_example, ensure_example};
pub use export_format::ExportFormat;
pub use field::Field;
pub use figures::{name_from_capitals, FigureChoice, PendingFigure};
pub use folder::{
    archive_project, folder_named, move_project, rename_project, trash_project, Renamed,
};
pub use klappe_export::highlight_colors;
pub use klappe_script::DocxNotes;
pub use klappe_store::{builtin_camera_presets, FileKind};
pub use light_edit::LightChange;
pub use lint_text::{lint_fix, lint_lines, lint_rows, FixReach, LintRow};
pub use material::{
    copied_text, copy_progress_text, list_progress_text, list_warning, missing_tool_text,
    offload_text, part_text, reason_text, role_name, sorted_text, task_name, undone_copy_text,
    unsorted_text, waiting_text, Assignment, CatalogueFault, CopyCount, CopyMiss, CopyReport,
    CopyRequest, CopyWatch, FileRow, ListReport, MaterialProblem, MaterialRole, MaterialTask,
    MaterialView, Materials, MediaKind, MissReason, Offload, OnFile, Part, Pending, ProbeTool,
    Proposal, ProxyPlace, Reason, RecordingRow, RoleList, SortLine, SortOptions, SortPreview,
    SortRun, SortTemplate, SourceRow, SuggestionRow, Waiting, WaitingChange,
};
pub use measure::measure_angle_deg;
pub use number::{read_number, Range, Unit};
pub use outline_info::{outline_info, refold, FoldMemory, OutlineInfo};
pub use outside_text::{outside_files_text, outside_held_text};
pub use places::{PendingPlace, PlaceChoice, PlaceEdit};
pub use plan_edit::{
    can_label, layer_of_source, Grid, MarkInfo, ObjectChange, Pace, PlanEdit, Snapping,
};
pub use project_edit::{
    BlockedEdit, BlockedOwner, BreakdownEdit, LibraryEdit, LocationEdit, MarkTarget, NameEdit,
    PlanShift, ProjectEdit, ScheduleEdit, ShotsGo, StrandEdit, TeamEdit, TemplateEdit,
    MAX_STAMP_CHARS,
};
pub use recipients::{Existing, Recipient, RecipientProblem};
pub use removal::{LocationRemoval, RemovedPlan};
pub use report::{CourseOrder, Report, ReportFormat};
pub use script_format::{ScriptFormat, ScriptLoss};
pub use script_pages::{
    PageBreak, RevisionStrip, SceneNumbers, SceneSpan, ScriptPages, ScriptPrint,
};
pub use script_part::PrintPart;
pub use script_refs::{ChangeKind, ScriptChange};
pub use session::track_of;
pub use session::treatment_missing_text;
pub use session::video_frame_count;
pub use session::PrintOrder;
pub use session::{
    Aim, Answer, AnswerLine, Answered, Autosave, BackupState, BookQuestion, DialogueFigure, Draft,
    ExportOptions, Fade, FigureAnswer, Goto, Grab, Laid, Layer, Lock, Looping, OnOutside, Outside,
    OutsideChange, OutsideFile, Pages, PlaceAnswer, PlanMode, Playing, QuestionKey, Revisions,
    Saved, Session, Size, Speech, SpokenLine, Spot, Step, Tick, TimeSnap, VideoJob, View, ViewStep,
    Visibility,
};
pub use set_data::{SetData, SetEdit, SetKept, SetProblem};
pub use start::{pending_card, project_card, CardState, ProjectCard};
pub use sun_input::{read_site, read_sun_time};
pub use typed_plan::{room_of_size, wall_of_length};
pub use versions::{color_text, scene_heading_text, scene_status_text};
pub use vfx::{vfx_name, Ticked};
// The data sheet's own types a surface names in a `SetEdit`.
pub use klappe_datenblatt::{
    FieldEdit, FieldId, FilterEdit, Kind as FieldKind, LensEdit, Level as FieldLevel, Optics,
    Step as FieldStep, TrashKind as GoneKind,
};
pub use video_options::{VideoOptions, VideoRange, VideoSize, VIDEO_RATES, VIDEO_RATE_DEFAULT};
pub use views::{
    AgencyRows, AxisChoice, BlockedKind, BlockedRow, BookLinks, CameraSpot, CastUse, CastingRow,
    CharacterRow, Chip, CourseMark, CourseRow, CourseScene, DayView, DoodDayView, DoodLine,
    ElementRow, Elsewhere, FigureCourse, FormatCheckRow, Hint, KindRow, LibraryEntry, LinkKind,
    ListRow, LocationPlace, LocationRow, LookElement, LookRow, Marker, MeasureChoice, NotShot,
    Overview, PersonRow, PlaceRow, PlaceholderRow, PlanPreview, PlanRow, ReportRow,
    ReportTableView, SceneCard, SceneLinks, SceneRef, SceneRow, SceneUse, ScheduleChoices,
    ScheduleName, ScheduleView, ScriptFormatRow, ScriptLine, ScriptRow, Segment, SetConfig, SetDay,
    SetDone, SetFault, SetField, SetFilter, SetGone, SetLens, SetShot, SetView, SetupOption,
    SheetCategory, SheetElement, SheetFigure, SheetLookElement, SheetView, ShotFigure, ShotRow,
    StripRow, Suggestion, SunTexts, TemplateEntry, TemplateLine, Track, TrackKind, VersionHead,
    VideoChoices, VideoSizeRow, ViewRow,
};

// What surfaces draw and print, handed through so they need no lower crate.
pub use klappe_export::{DrawingTexts, LampTexts, ShotColumns, ShotTexts, Texts, Theme, FFMPEG};
// A picture for an assistant goes as Base64 (D-65).
pub use klappe_export::base64;
// The screenplay's pages as they print, for a surface's print view (D-15).
pub use klappe_export::{
    Face as PrintFace, Placed, PlacedBox, SheetPage, Underline as PrintUnderline,
    Watermark as PrintWatermark, SCRIPT_ASCENT_PT, SCRIPT_FONT_PT,
};
pub use klappe_model::{
    same_character_name, same_place_name, Angle, Arrival, AutoRule, Autocorrect, Blocked,
    CameraBody, CameraPresets, Contact, Curve, Dash, DayKind, DayMeasure, Daylight, Department,
    Departure, DoorSide, DrawingShape, ElementCategory, ElementStatus, FigureColor, Fill,
    FloorPlan, FormatCheck, FormatChecks, FreeKind, FreeLine, GazeTarget, Gender, Hinge, LensSet,
    LightKind, LightPreset, LineSlack, LocationKind, Movement, Numbering, ObjectShape, OpeningKind,
    Orientation, PageLines, Paper, PaperSetup, PersonDetails, Point, Pose, Rig, RoleProfile,
    RoleSize, SceneContinued, SceneNumbering, ScriptLanguage, ScriptPaper, ScriptSetup,
    ScriptWords, Sensor, ShotSize, Site, SortKey, Strip, SunTime, Switch, TimeWord, Venue,
    VfxPoint, WordList, WordLists, MIN_IMAGE_OPACITY, MIN_OBJECT_HEIGHT_M,
};
pub use klappe_stellprobe::{
    horizontal_fov_deg, look, scene_look, Area, Bend, Cut, DisplayList, Frame, Hue, Item, Lengths,
    LightGrip, ObjectGrip, OpeningEnd, Picture, PictureLabel, PoseWords, Role, SceneRole, Shape,
    ShotOrder, Source, NOTE_TEXT_M,
};

// Fountain, so the TUI editor can style and list what it types without the script crate;
// `parse` for its tests.
pub use klappe_script::{parse, parse_located, Element, Located};
// What `compare_drafts` and `revision` return (DB-41, DB-42, DB-44).
pub use klappe_model::{RevisionColor, Version};
pub use klappe_script::Correction;
pub use klappe_script::{Comparison, Edit, LineChange, SceneDiff, ScenePlace, SceneStatus};

// The writing aids of `script/` (completion, Enter and Tab flow, search, title page, inline
// marks), for the screenplay editors of the surfaces.
pub use klappe_script::{
    boneyard_lines, can_suggest, cue_above, enter_step, find_all, force_line, heading_like,
    inline_runs, line_slot, replace_hits, set_title_fields, split_number, suggest, tab_step,
    title_fields, title_page_lines, typed_caps, upper, Case, Context, EnterStep, Forced, Gap, Hit,
    Marks, Query, Run, Slot, Splice, Stage, Suggestions, TabStep, Vocabulary, FORCE_CHARACTER,
    NUMBER_MARK, TITLE_KEYS,
};

// The screenplay as the editor shows it (D-36) and a change of it as a change of the source.
pub use klappe_script::{
    edit_shown, emphasis_at, marks_around, replace_source, shown_ends, shown_lines, toggle_mark,
    Change as ShownChange, Edited as ShownEdit, EmphasisAt, Hide, Mark, ShownLine, ShownSpot,
    SourceSpot,
};

// The kind of each text line and the columns the page sets it in (D-15), for an editor that
// indents the elements like the page.
pub use klappe_script::{
    located_kinds, text_kinds, Align, Margin, PageKind, TextKind, TEXT_COLUMNS,
};

// The outline of a screenplay (DB-20, DB-21): the tree, what a filter or a collapsed
// section leaves, and moving a scene or a section.
pub use klappe_script::{
    length_text, move_entry, outline, outline_of, sections_around, visible as visible_entries,
    Entry as OutlineEntry, EntryKind as OutlineKind, Moved, Way as MoveWay,
};
