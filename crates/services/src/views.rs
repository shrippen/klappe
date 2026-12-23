//! Plain data for the surfaces: what a row, a track or a script line shows.

mod breakdown;
mod hint;
mod output;
mod overview;
mod schedule;
mod script;
mod set_data;
mod shots;
mod sort_key;
mod strands;
mod team;
mod timeline;

pub use breakdown::{
    ElementRow, LookElement, LookRow, SceneRef, SheetCategory, SheetElement, SheetFigure,
    SheetLookElement, SheetView, Suggestion, TextLine, TextRun,
};
pub use hint::Hint;
pub use output::{
    CameraSpot, CourseMark, CourseRow, CourseScene, ExportRow, FigureCourse, FormatCheckRow,
    KindRow, PaperRow, PlaceholderRow, ReportRow, ReportTableView, ScriptFormatRow, VideoChoices,
    VideoSizeRow, ViewRow,
};
pub use overview::{
    CastUse, CharacterRow, Elsewhere, LibraryEntry, LocationPlace, LocationRow, NotShot, Overview,
    PlaceRow, PlanRow, SceneCard, SceneRow, SceneUse, SunTexts, TemplateEntry, VersionHead,
};
pub use schedule::{
    BlockedKind, BlockedRow, DayView, DoodDayView, DoodLine, MeasureChoice, PlanPreview,
    ScheduleChoices, ScheduleName, ScheduleView, StripRow, TemplateLine,
};
pub use script::ScriptRow;
pub use set_data::{
    SetConfig, SetDay, SetDone, SetFault, SetField, SetFilter, SetGone, SetLens, SetShot, SetView,
};
pub use shots::{AxisChoice, SetupOption, ShotFigure, ShotRow, FALLBACK_ASPECT};
pub(crate) use sort_key::text_key;
pub use strands::{StrandMark, StrandRow};
pub use team::{AgencyRows, CastingRow, ListRow, PersonRow};
pub use timeline::{
    BookLinks, Chip, LinkKind, Marker, SceneLinks, ScriptLine, Segment, Track, TrackKind,
};
