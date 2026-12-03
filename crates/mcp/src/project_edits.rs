//! The text of the `project_edits` tool: the `edit` argument of `edit_project`, by variant.

use klappe_services::Session;
use serde_json::Value;

use crate::tools::Outcome;

/// The shapes and the variants. Every variant of `ProjectEdit` and of the edits of its areas
/// has a line under its heading; a test keeps it so.
const TEXT: &str = r#"An edit is externally tagged JSON: {"Variant": {fields}}. The edits of an area are nested
in it: {"Team": {"AddPerson": {"name": "Ada", "department": "camera"}}}. A variant without
fields is just {"Variant": null}, nested {"Team": {"LockCastNumbers": null}}. Metres. Names
are Rust's; ids come from `overview`, `plan` and `location`.

Values (lowercase, as in the project files):
  color: purple blue green yellow orange red cyan
  venue: indoor outdoor
  numbering: scene camera group
  department: direction production unit-management casting camera lighting sound
    production-design set-decoration props costume makeup editing vfx sfx stunt cast
  category: costume makeup construction set-dressing prop graphics vehicle animal vfx sfx
    sound music camera-light stunt other
  status: open working ready
Shapes:
  Point: {"x_m": 1.5, "y_m": 2.0}
  Site: {"latitude_deg": 52.5, "longitude_deg": 13.4, "north_deg": 0}
  SunTime: {"year": 2026, "month": 6, "day": 21, "hour": 14, "minute": 30,
    "utc_offset_min": 120 (leave out for Central European time)}
  Contact: {"phone": "", "mail": "", "address": ""}
  TextMark: {"element": "id", "text": "the marked words", "occurrence": 0}
  MarkTarget: {"Element": "id"} | {"New": category}
  LibraryItem, Template: as in the project files (FORMAT.md)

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
SetNumbering { numbering }
Names { see Names }
Library { see Library }
Template { see Template }
Breakdown { see Breakdown }
Team { see Team }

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
AddElementToScene { scene, category, name }
ExcludeSuggestion { scene, element }
TakeSuggestion { scene, element }
AddSceneCharacter { scene, character }
RemoveSceneCharacter { scene, character }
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
EditPerson { id, name, department: or null, function, agency, contact: Contact }
RemovePerson { id }
ProposeCast { character, person }
ProposeNew { character, name }
FixCast { character, person: id or null }
DropProposal { character, person }
SetCastNumber { character, number: number or null }
LockCastNumbers
UnlockCastNumbers
"#;

pub(crate) fn project_edits(_: &Session, _: &Value) -> Outcome {
    Ok(TEXT.to_owned())
}

#[cfg(test)]
mod tests;
