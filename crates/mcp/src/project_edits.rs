//! The text of the `project_edits` tool: the `edit` argument of `edit_project`, by variant.

use std::sync::LazyLock;

use klappe_services::{
    Department, ElementCategory, ElementStatus, FigureColor, Gender, LocationKind, Numbering,
    RoleSize, Session, Venue,
};
use serde_json::{Map, Value};

use crate::listing::{self, line_of, names};
use crate::tools::Outcome;

/// The shapes and the variants. Every variant of `ProjectEdit` and of the edits of its areas
/// has a line under its heading; a test keeps it so. The lists of values (`@color@` …) come
/// from the model.
const TEMPLATE: &str = r#"An edit is externally tagged JSON: {"Variant": {fields}}. The edits of an area are nested
in it: {"Team": {"AddPerson": {"name": "Ada", "department": "camera"}}}. A variant without
fields is just {"Variant": null}, nested {"Team": {"LockCastNumbers": null}}. Every field
listed is needed, also an optional one: null clears it (aliases: null keeps them). Metres.
Names are Rust's; ids come from `overview`, `plan` and `location`.

Values (lowercase, as in the project files):
  color: @color@
  venue: @venue@
  location kind: @locationKind@
  numbering: @numbering@
  department: @department@
  category: @category@
  status: @status@
  role_size: @role_size@
  gender: @gender@
Shapes:
  Point: {"x_m": 1.5, "y_m": 2.0}
  Site: {"latitude_deg": 52.5, "longitude_deg": 13.4, "north_deg": 0}
  SunTime: {"year": 2026, "month": 6, "day": 21, "hour": 14, "minute": 30,
    "utc_offset_min": 120 (leave out for Central European time)}
  Contact: {"phone": "", "mail": "", "address": ""}
  PersonDetails: {"clothing_size": "", "height": "", "shoe_size": "", "diet": "", "allergies": "",
    "emergency_name": "", "emergency_phone": ""}
    (EditPerson: agency is the agency's name; details is a PersonDetails, null keeps them)
  TextMark: {"element": "id", "text": "the marked words", "occurrence": 0}
  MarkTarget: {"Element": "id"} | {"New": category}
  Strip: {"kind": "scene", "scene": "id"} | {"kind": "move"} | {"kind": "break"} | {"kind": "rebuild"} | {"kind": "costume"} | {"kind": "banner"}
  (a free line may carry "note", "minutes" and "no_print")
  BlockedOwner: {"Person": "id"} | {"Location": "id"}
  Blocked: {"from": "YYYY-MM-DD", "to": "YYYY-MM-DD", "start": "HH:MM" or null, "end": "HH:MM" or
    null, "title": ""} (a time somebody or somewhere cannot be had; index is the place in that
    list, sorted by first day; `location` shows a location's, a person's are not read back)
  LibraryItem, Template: as in the project files (FORMAT.md)
  RoleProfile: {"role_size": role_size or null, "age_from": years or null, "age_to": years or null,
    "gender": gender or null, "summary": "one line", "description": "", "off_only": false,
    "minor": false}
    (SetRoleProfile replaces the whole profile: a field left out is cleared, the photo stays;
    `overview` shows it)
  SetProfile (a location) replaces the whole profile, too; `location` shows it

Variants:
AddScene { number, heading, location: id or null }
EditScene { id, number, heading, location: id or null, sun: SunTime or null }
RemoveScene { id }
AddLocation { name, venue, width_m, depth_m, wall_height_m, site: Site or null }
EditLocation { id, name, venue, width_m, depth_m, wall_height_m, site: Site or null }
RemoveLocation { id }
AddCharacter { name, short, color, group: count or null, size_m: number or null }
EditCharacter { id, name, short, color, group: count or null, size_m: number or null, aliases: [name] or null (keeps them) }
RemoveCharacter { id }
SetRoleProfile { id, profile: RoleProfile }
SetRolePhoto { id, file: "fotos/<name>.jpg" already in the project or null }
SetNumbering { numbering }
Names { see Names }
Library { see Library }
Template { see Template }
Breakdown { see Breakdown }
Team { see Team }
Location { see Location }
Schedule { see Schedule }
Blocked { see Blocked }
Strand { see Strand }

Names:
AddNotFigure { name }
RemoveNotFigure { name }

Library:
LibraryFromObject { location, object, name }
ImportLibrary { items: [LibraryItem] }
EditLibraryItem { kind, name, group }
RemoveLibraryItem { kind }

Template:
PlaceTemplate { scene, plan, template, at: Point }
SaveTemplate { scene, plan, name }
EditTemplate { id, name }
RemoveTemplate { id }
ImportTemplates { items: [Template] }

Breakdown:
AddElement { category, name }
EditElement { id, category, name, description, status, responsible: person id or null }
RemoveElement { id }
SetSheet { scene, story_day, prestop: "m:ss" or "", planned: "h:mm" or "", continuity, note }
AddSceneElement { scene, element }
RemoveSceneElement { scene, element }
SetElementUse { scene, element, count: "6" (from 1) or "", note }
AddElementToScene { scene, category, name }
ExcludeSuggestion { scene, element }
TakeSuggestion { scene, element }
AddSceneCharacter { scene, character }
RemoveSceneCharacter { scene, character }
ExcludeSceneCharacter { scene, character }
SetObjectElement { location, object, element: id or null }
AddLook { character, name }
EditLook { id, name }
RemoveLook { id }
AddElementToLook { look, category, name }
RemoveLookElement { look, element }
SetSceneLook { scene, character, look: id or null }
MarkText { scene, mark: TextMark, target: MarkTarget }
ForgetMarks { scene, marks: [TextMark] }

Team:
AddPerson { name, department: or null }
EditPerson { id, name, department: or null, function, agency, contact: Contact, details }
RemovePerson { id }
ProposeCast { character, person }
ProposeNew { character, name }
FixCast { character, person: id or null }
DropProposal { character, person }
SetCastNumber { character, number: number or null }
LockCastNumbers
UnlockCastNumbers
AddAgency { name }
EditAgency { id, name, contact_person, phone, mail }
RemoveAgency { id }
AddList { name }
RenameList { id, name }
SetListMembers { id, persons: [person id], agencies: [agency id] }
RemoveList { id }

Location:
SetProfile { id, name, kind: location kind or null, address, description, contact: person id or null }
AddPhotos { location, files: ["fotos/<name>.jpg" already in the project] }
MovePhoto { location, file, index }
RemovePhoto { location, file }

Schedule:
AddSchedule { name }
RenameSchedule { schedule, name }
CopySchedule { schedule, name }
RemoveSchedule { schedule }
ActivateSchedule { schedule }
AddDay { schedule, date: "YYYY-MM-DD" or null, unit: 1 to 255 }
EditDay { schedule, day, date: "YYYY-MM-DD" or null, unit: 1 to 255, kind: "shoot" | "off" | "travel" or null to keep it }
RemoveDay { schedule, day }
PlaceStrip { schedule, day, at: index (a scene on a day moves), strip: Strip }
RemoveStrip { schedule, day, at }
MoveStrip { schedule, day, from: index, to_day, at: index without the moved strip }
MoveDay { schedule, day, at: index }
AddLine { schedule, day, at, kind: "move" | "break" | "rebuild" | "costume" | "banner", note, duration: "45" minutes or "1:30" or "" for none, no_print }
EditLine { schedule, day, at: index of a free line, note, duration: as in AddLine, no_print }
RememberLine { schedule, day, at }  (keeps the free line as a template of the project)
InsertLineTemplate { schedule, day, at, template: index in the view's templates }
RemoveLineTemplate { template: index }
RoughPlan { name, sort: ["shooting-place" | "script-place" | "setting" | "time" | "cast" | "book"], by: "scenes" | "planned" | "prestop" | "pages", limit: text }  (a new version of all scenes of the book; limit per day as in scenes "6", planned "10:00", prestop "4:00", pages "3 4/8")
SplitDays { schedule, by: as in RoughPlan, limit: as in RoughPlan, skip_weekends }  (splits the version's strips into days anew, order kept)

Blocked:
AddBlocked { owner: BlockedOwner, blocked: Blocked }
ChangeBlocked { owner: BlockedOwner, index, blocked: Blocked }
RemoveBlocked { owner: BlockedOwner, index }

Strand:
AddStrand { name, scene: id or null (puts the scene on it) }
EditStrand { id, name, color }
MoveStrand { id, index }
RemoveStrand { id }
AddSceneStrand { scene, strand }
RemoveSceneStrand { scene, strand }
SetStamp { scene, stamp: at most 20 characters, "" for none }
"#;

static TEXT: LazyLock<String> = LazyLock::new(|| {
    let values = [
        ("@color@", names(&FigureColor::ALL, FigureColor::name)),
        ("@venue@", names(&Venue::ALL, Venue::name)),
        (
            "@locationKind@",
            names(&LocationKind::ALL, LocationKind::name),
        ),
        ("@numbering@", names(&Numbering::ALL, Numbering::name)),
        ("@department@", names(&Department::ALL, Department::name)),
        (
            "@category@",
            names(&ElementCategory::ALL, ElementCategory::name),
        ),
        ("@status@", names(&ElementStatus::ALL, ElementStatus::name)),
        ("@role_size@", names(&RoleSize::ALL, RoleSize::name)),
        ("@gender@", names(&Gender::ALL, Gender::name)),
    ];

    values
        .iter()
        .fold(TEMPLATE.to_owned(), |text, (key, list)| {
            text.replace(key, list)
        })
});

fn text() -> &'static str {
    TEXT.as_str()
}

pub(crate) fn project_edits(_: &Session, _: &Value) -> Outcome {
    Ok(text().to_owned())
}

/// Whether the variant `tag` of `ProjectEdit` holds the edits of an area (`Team`).
pub(crate) fn is_area(tag: &str) -> bool {
    line_of(text(), tag) == Some(format!("{tag} {{ see {tag} }}").as_str())
}

/// The field the variant `name` is listed with that `given` leaves out.
pub(crate) fn missing_field(
    name: &str,
    given: Option<&Map<String, Value>>,
) -> Option<&'static str> {
    listing::missing_field(text(), name, given)
}

#[cfg(test)]
mod tests;
