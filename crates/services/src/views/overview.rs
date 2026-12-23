//! The lists of the project view and what a scene shows.

use klappe_model::RoleProfile;
use klappe_model::{
    FormatChecks, LibraryItem, ObjectShape, RevisionColor, SunTime, Template, Venue, WordLists,
};
use serde::Serialize;

use super::{
    AgencyRows, CastingRow, ElementRow, ExportRow, LookRow, PaperRow, PersonRow, ScriptRow,
    SheetView, StrandMark, StrandRow, VideoChoices, ViewRow,
};

/// A scene a character plays in (D-08): how often it speaks there and in how many plans it
/// has a figure.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneUse {
    pub id: String,
    pub number: String,
    pub heading: String,
    pub cues: usize,
    pub figures: usize,
}

/// A character that plays in a scene (D-08).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CastUse {
    pub id: String,
    pub name: String,
    pub color: &'static str,
    pub cues: usize,
}

/// What a scene's card shows beyond its row (D-08).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneCard {
    /// The time of day at the end of the heading (`TAG`); empty when it has none.
    pub time: String,
    pub plans: usize,
    pub shots: usize,
    pub cast: Vec<CastUse>,
}

/// One entry of the object library, as the object tool lists it (LH-11, LH-12).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibraryEntry {
    /// What a placed object's `kind` is, e.g. `table`.
    pub kind: String,
    /// The name of an own entry; empty for a built-in one, which the surface translates
    /// (`objectKind.<kind>`).
    pub label: String,
    /// The group of the list: a key of the catalogue (`objectGroup.<group>`) for a built-in
    /// entry, free text for an own one; empty for none.
    pub group: String,
    pub width_m: f64,
    pub depth_m: f64,
    pub shape: ObjectShape,
    /// Height of a new object of this entry (LH-17); `None` when it has none.
    pub height_m: Option<f64>,
    /// An entry of the project (`bibliothek.toml`) rather than a built-in one.
    pub custom: bool,
    /// How many objects of the project's sets have this kind (set by `Session::library`).
    pub uses: usize,
}

impl LibraryEntry {
    pub(crate) fn of(item: &LibraryItem, custom: bool) -> Self {
        Self {
            kind: item.kind.clone(),
            label: item.label.clone(),
            group: item.group.clone(),
            width_m: item.width_m,
            depth_m: item.depth_m,
            shape: item.shape.clone(),
            height_m: item.height_m,
            custom,
            uses: 0,
        }
    }
}

/// One template, as the template list offers it (LH-07).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TemplateEntry {
    /// What `Session::apply_template` takes, e.g. `shot-reverse`.
    pub id: String,
    /// The name of an own template; empty for a built-in one, which the surface translates
    /// (`template.<id>`).
    pub label: String,
    pub figures: usize,
    pub cameras: usize,
    /// A template of the project (`vorlagen.toml`) rather than a built-in one.
    pub custom: bool,
}

impl TemplateEntry {
    pub(crate) fn of(template: &Template, custom: bool) -> Self {
        Self {
            id: template.id.clone(),
            label: template.label.clone(),
            figures: template.figures.len(),
            cameras: template.cameras.len(),
            custom,
        }
    }
}

/// One scene in the project lists.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneRow {
    pub id: String,
    /// As shown and printed; `ownNumber` is what the form edits.
    pub number: String,
    pub own_number: String,
    pub heading: String,
    /// False for a scene the screenplay does not hold; its row shows a placeholder when the
    /// heading is empty.
    pub in_book: bool,
    /// Floor plans of the scene and the shots on all of them (the scene list's markers).
    pub plans: usize,
    pub shots: usize,
    /// The text line (from 0) of the scene's heading; `None` when the book does not hold it.
    pub line: Option<usize>,
    /// Its length on the page as the last layout has it (`1 3/8`, DB-32); empty without one or
    /// out of the book.
    pub length: String,
    /// Where it is shot (DB-51): its own shooting location, else its scripted location's;
    /// empty when neither has one.
    pub location: String,
    pub location_name: String,
    /// True when the scene has a shooting location of its own, unlike its scripted location.
    pub own_location: bool,
    /// The scripted location its heading names; empty when it names none known.
    pub place: String,
    /// The first synopsis (`= text`) the book has under the scene's heading; empty for none.
    pub synopsis: String,
    /// The strands of its sheet (K-43), in the project's order.
    pub strands: Vec<StrandMark>,
    /// The word stamped on it (K-43); empty for none.
    pub stamp: String,
    /// When it is shot (LH-52); `sunDate`, `sunTime` and `sunOffset` in the JSON.
    #[serde(flatten)]
    pub sun: SunTexts,
}

/// When a scene is shot, as its form shows it: `2026-06-21`, `14:30`, `+02:00`; empty strings
/// without a date, and an empty offset is Central European Time with EU summer time (LH-52).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SunTexts {
    pub sun_date: String,
    pub sun_time: String,
    pub sun_offset: String,
}

impl SunTexts {
    pub(crate) fn of(sun: Option<SunTime>) -> Self {
        let Some(time) = sun else {
            return Self::default();
        };

        Self {
            sun_date: time.date_text(),
            sun_time: time.time_text(),
            sun_offset: time.offset_text(),
        }
    }
}

/// One scripted location in the project lists (D-21).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceRow {
    pub id: String,
    pub name: String,
    /// Other spellings in a heading.
    pub variants: Vec<String>,
    /// Its shooting location; empty for "no shooting location yet".
    pub location: String,
    pub location_name: String,
    /// The group its name gives (`HAUS` for `HAUS – KÜCHE`), the placeholder of the group field.
    pub derived_group: String,
    /// The group set by hand; empty for the name's.
    pub group: String,
    /// The numbers of the scenes whose heading names it, in project order.
    pub scenes: Vec<String>,
    /// How many headings of the book name it, by its name or a spelling.
    pub headings: usize,
}

/// The plan on view lies on another set than the scene is shot at (DB-51): it stays there.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Elsewhere {
    /// The location the plan is drawn on.
    pub drawn_on: String,
    pub drawn_on_name: String,
    /// The location the scene is shot at now.
    pub shot_at: String,
    pub shot_at_name: String,
}

/// The scene on view is shot nowhere yet and so has no plan (D-21, empty state).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NotShot {
    /// Its scripted location; both empty when the heading names none known.
    pub place: String,
    pub place_name: String,
}

/// One location in the project lists.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LocationRow {
    pub id: String,
    pub name: String,
    /// A room or the open air (D-58); outdoors the room height is not used.
    pub venue: Venue,
    #[serde(rename = "width")]
    pub width_m: f64,
    #[serde(rename = "depth")]
    pub depth_m: f64,
    /// The set's room height (LH-90).
    #[serde(rename = "height")]
    pub wall_height_m: f64,
    /// The place and the turn of the plan to north (LH-52); `None` without a place.
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub north: f64,
    /// How many scenes play here.
    pub scenes: usize,
    /// The profile (K-61): `studio` or `motive`, `None` for neither.
    pub kind: Option<&'static str>,
    pub address: String,
    pub description: String,
    /// The id of the person to ask; empty for none.
    pub contact: String,
    /// Its photos, as `fotos/<hash>.jpg` below the project folder.
    pub photos: Vec<String>,
    /// When it cannot be had (N-51), by first day.
    pub blocked: Vec<klappe_model::Blocked>,
    /// The scripted locations that are shot here (D-57).
    pub places: Vec<LocationPlace>,
}

/// A scripted location in the row of the location it is shot at.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LocationPlace {
    pub id: String,
    pub name: String,
}

/// One character in the project lists.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CharacterRow {
    pub id: String,
    pub name: String,
    pub short: String,
    /// The colour's role name, e.g. `purple`.
    pub color: &'static str,
    /// Head count; 0 for a single person.
    pub group: u32,
    /// Diameter of the body in metres (LH-25); `None` is the standard.
    #[serde(rename = "size")]
    pub size_m: Option<f64>,
    /// The other names the book calls the character by (DB-50).
    pub aliases: Vec<String>,
    /// The role's profile (K-60); empty fields are left out.
    pub profile: RoleProfile,
}

/// One plan variant of the scene on view (LH-04).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlanRow {
    pub id: String,
    pub name: String,
    pub shots: usize,
}

/// What a menu names a locked version by (DB-40).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionHead {
    pub id: String,
    pub name: String,
    pub date: String,
    pub color: RevisionColor,
}

/// The lists of the project view: scenes, locations, characters and the plans of the scene on
/// view.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Overview {
    pub scenes: Vec<SceneRow>,
    pub locations: Vec<LocationRow>,
    pub characters: Vec<CharacterRow>,
    pub places: Vec<PlaceRow>,
    /// The plan on view lies on another set than the scene is shot at (DB-51).
    pub elsewhere: Option<Elsewhere>,
    /// The scene on view is shot nowhere yet (D-21).
    pub not_shot: Option<NotShot>,
    /// The cues marked as no character (DB-50), as `ALLE`.
    pub not_figures: Vec<String>,
    pub plans: Vec<PlanRow>,
    /// Id of the plan shown; empty without one.
    pub plan: String,
    /// The size of the project's export sheet, as `a4`.
    pub paper_size: &'static str,
    /// How the project's export sheet lies, as `portrait`.
    pub paper_orientation: &'static str,
    /// The sizes an export offers.
    pub papers: Vec<PaperRow>,
    /// The ways a sheet can lie, as `portrait` and `landscape`; the surface names them.
    pub orientations: Vec<&'static str>,
    /// The exports, in the order the menu offers them.
    pub formats: Vec<ExportRow>,
    /// What a video offers and starts from (LH-84).
    pub video: VideoChoices,
    /// The reports that can be written now, as `szenen`, in the order of `ReportRow::all`.
    pub reports_ready: Vec<&'static str>,
    /// The files a report can be written as, as `pdf`; also the extension.
    pub report_formats: Vec<&'static str>,
    /// How the project numbers its shots, as `camera` (LH-76).
    pub numbering: &'static str,
    /// The numbering schemes to choose from; the surface names them.
    pub numberings: Vec<&'static str>,
    /// The saved views (LH-119), in the order they were made.
    pub views: Vec<ViewRow>,
    /// The breakdown's elements (DB-60), in the order they were made.
    pub elements: Vec<ElementRow>,
    /// The looks of the project's characters (breakdown), in the order they were made.
    pub looks: Vec<LookRow>,
    /// The categories an element can have, as `set-dressing`; the surface names them
    /// (`elementCategory.<name>`).
    pub element_categories: Vec<&'static str>,
    /// The states of an element, as `working` (`elementStatus.<name>`).
    pub element_statuses: Vec<&'static str>,
    /// The sheet of the scene on view; `None` without one.
    pub sheet: Option<SheetView>,
    /// The persons of the team (Besetzung/Team), in the order they were made.
    pub persons: Vec<PersonRow>,
    /// The agencies and distribution lists (N-54).
    #[serde(flatten)]
    pub groups: AgencyRows,
    /// The departments a person can be in, as `lighting` (`department.<name>`).
    pub departments: Vec<&'static str>,
    /// The casting of every character, in the order of `characters`.
    pub castings: Vec<CastingRow>,
    /// The cast numbers no longer follow the book.
    pub numbers_locked: bool,
    /// How the screenplay is paged, printed and numbered (`[script]`).
    pub script: ScriptRow,
    /// Which format checks run (K-23).
    pub format_checks: FormatChecks,
    /// The strands of the story (K-43), in their order.
    pub strands: Vec<StrandRow>,
    /// The project's own words (K-24); an empty list is left out.
    pub words: WordLists,
    /// The papers the screenplay can be paged for, as `a4`; the labels are those of `papers`.
    pub script_papers: Vec<&'static str>,
    /// The locked versions of the screenplay, so another list of the same length is another
    /// overview.
    pub script_versions: Vec<VersionHead>,
}
