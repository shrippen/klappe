use serde_json::json;

use klappe_services::{
    Department, ElementCategory, ElementStatus, FigureColor, Gender, LocationKind, Numbering,
    ProjectEdit, RoleSize, Venue,
};

use super::*;

/// Each enum the text lists: its source, its name and the heading it is listed under.
const ENUMS: [(&str, &str, &str); 9] = [
    (
        include_str!("../../../services/src/project_edit.rs"),
        "ProjectEdit",
        "Variants:",
    ),
    (
        include_str!("../../../services/src/project_edit/names.rs"),
        "NameEdit",
        "Names:",
    ),
    (
        include_str!("../../../services/src/project_edit/library.rs"),
        "LibraryEdit",
        "Library:",
    ),
    (
        include_str!("../../../services/src/project_edit/templates.rs"),
        "TemplateEdit",
        "Template:",
    ),
    (
        include_str!("../../../services/src/project_edit/breakdown.rs"),
        "BreakdownEdit",
        "Breakdown:",
    ),
    (
        include_str!("../../../services/src/project_edit/team.rs"),
        "TeamEdit",
        "Team:",
    ),
    (
        include_str!("../../../services/src/project_edit/location_profile.rs"),
        "LocationEdit",
        "Location:",
    ),
    (
        include_str!("../../../services/src/project_edit/schedule.rs"),
        "ScheduleEdit",
        "Schedule:",
    ),
    (
        include_str!("../../../services/src/project_edit/blocked.rs"),
        "BlockedEdit",
        "Blocked:",
    ),
];

/// The names of the fields in `text`, `a: String, b: Option<u32>`.
fn fields_in(text: &str) -> Vec<String> {
    text.split(',')
        .filter_map(|part| part.split(':').next())
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.starts_with("//"))
        .map(str::to_owned)
        .collect()
}

/// The variants of `pub enum <name>` in `source` with their fields.
fn variants(source: &str, name: &str) -> Vec<(String, Vec<String>)> {
    let body = source
        .split(&format!("pub enum {name} {{"))
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .unwrap_or_default();
    let mut found: Vec<(String, Vec<String>)> = Vec::new();

    for line in body.lines() {
        let indent = line.len() - line.trim_start().len();
        let word = line.trim_start();
        if indent == 4 && word.starts_with(|c: char| c.is_ascii_uppercase()) {
            let name = word.split([' ', ',', '{', '(']).next().unwrap_or_default();
            // A variant on one line: `AddNotFigure { name: String },`.
            let inline = word
                .split_once('{')
                .and_then(|(_, rest)| rest.split_once('}'))
                .map(|(fields, _)| fields_in(fields))
                .unwrap_or_default();
            found.push((name.to_owned(), inline));
        }
        if indent == 8 && word.contains(": ") && !word.starts_with("//") {
            let field = word.split(':').next().unwrap_or_default();
            if let Some(last) = found.last_mut() {
                last.1.push(field.to_owned());
            }
        }
    }

    found
}

/// The lines under `heading`, up to the next blank line.
fn section(heading: &str) -> Vec<&'static str> {
    TEXT.lines()
        .skip_while(|l| *l != heading)
        .skip(1)
        .take_while(|l| !l.is_empty())
        .collect()
}

fn line_name(line: &str) -> &str {
    line.split([' ', '{']).next().unwrap_or_default()
}

#[test]
fn the_list_names_every_variant_and_field() {
    let mut count = 0;
    for (source, name, heading) in ENUMS {
        let lines = section(heading);
        for (variant, fields) in variants(source, name) {
            count += 1;
            let line = lines
                .iter()
                .find(|l| line_name(l) == variant)
                .unwrap_or_else(|| panic!("`{name}::{variant}` is not listed"));
            for field in fields {
                assert!(
                    line.contains(field.as_str()),
                    "`{variant}`: field `{field}` missing in `{line}`"
                );
            }
        }
    }

    assert!(count > 50, "parsed {count} variants");
}

/// `edit_project` asks for the fields as the list names them, so the list names exactly the
/// fields of each variant, no other word.
#[test]
fn the_listed_fields_are_the_fields() {
    for (source, name, _) in ENUMS {
        for (variant, mut fields) in variants(source, name) {
            let mut listed = crate::listing::fields_of(text(), &variant).unwrap_or_default();
            if is_area(&variant) {
                continue;
            }
            fields.sort();
            listed.sort_unstable();
            assert_eq!(listed, fields, "`{name}::{variant}`");
        }
    }
}

#[test]
fn the_list_names_no_variant_that_is_gone() {
    for (source, name, heading) in ENUMS {
        let names: Vec<String> = variants(source, name).into_iter().map(|v| v.0).collect();
        for line in section(heading) {
            let listed = line_name(line);
            assert!(
                names.iter().any(|n| n == listed),
                "`{listed}` is not a {name}"
            );
        }
    }
}

/// The values the text lists under `key`, which may run on over indented lines.
fn values(key: &str) -> Vec<&'static str> {
    let start = format!("  {key}: ");
    let mut lines = TEXT.lines().skip_while(|l| !l.starts_with(&start));
    let first = lines.next().unwrap_or_default().trim_start_matches(&start);
    let more = lines.take_while(|l| l.starts_with("    "));

    std::iter::once(first)
        .chain(more)
        .flat_map(str::split_whitespace)
        .collect()
}

/// The sorted `names`, to compare with the sorted values of the text.
fn sorted(names: impl IntoIterator<Item = &'static str>) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = names.into_iter().collect();
    names.sort_unstable();
    names
}

/// The text lists every value of each choice, not only valid ones.
#[test]
fn the_values_are_all_the_choices() {
    assert!(!text().contains('@'), "a list is not filled in");

    assert_eq!(
        sorted(values("color")),
        sorted(FigureColor::ALL.map(FigureColor::name))
    );
    assert_eq!(sorted(values("venue")), sorted(Venue::ALL.map(Venue::name)));
    assert_eq!(
        sorted(values("location kind")),
        sorted(LocationKind::ALL.map(LocationKind::name))
    );
    assert_eq!(
        sorted(values("numbering")),
        sorted(Numbering::ALL.map(Numbering::name))
    );
    assert_eq!(
        sorted(values("department")),
        sorted(Department::ALL.map(Department::name))
    );
    assert_eq!(
        sorted(values("category")),
        sorted(ElementCategory::ALL.map(ElementCategory::name))
    );
    assert_eq!(
        sorted(values("status")),
        sorted(ElementStatus::ALL.map(ElementStatus::name))
    );
    assert_eq!(
        sorted(values("role_size")),
        sorted(RoleSize::ALL.map(RoleSize::name))
    );
    assert_eq!(
        sorted(values("gender")),
        sorted(Gender::ALL.map(Gender::name))
    );
}

fn parses(edit: &Value) {
    let parsed = serde_json::from_value::<ProjectEdit>(edit.clone());

    assert!(parsed.is_ok(), "{edit}: {:?}", parsed.err());
}

/// Every value and shape the text shows is one serde reads, so renaming one breaks this test.
#[test]
fn the_values_and_shapes_parse() {
    let site = json!({ "latitude_deg": 52.5, "longitude_deg": 13.4, "north_deg": 0 });
    let sun = json!({ "year": 2026, "month": 6, "day": 21, "hour": 14, "minute": 30 });
    let mark = json!({ "element": "id", "text": "words", "occurrence": 0 });
    let contact = json!({ "phone": "", "mail": "", "address": "" });

    for color in values("color") {
        parses(&json!({ "AddCharacter": {
            "name": "A", "short": "A", "color": color, "group": null, "size_m": null } }));
    }
    for role_size in values("role_size") {
        parses(&json!({ "SetRoleProfile": { "id": "a", "profile": { "role_size": role_size } } }));
    }
    for gender in values("gender") {
        parses(&json!({ "SetRoleProfile": { "id": "a", "profile": { "gender": gender } } }));
    }
    parses(&json!({ "SetRolePhoto": { "id": "a", "file": "fotos/a.jpg" } }));
    parses(&json!({ "SetRolePhoto": { "id": "a", "file": null } }));
    for venue in values("venue") {
        parses(
            &json!({ "AddLocation": { "name": "A", "venue": venue, "width_m": 5.0,
            "depth_m": 4.0, "wall_height_m": 2.5, "site": site } }),
        );
    }
    for kind in values("location kind") {
        parses(
            &json!({ "Location": { "SetProfile": { "id": "l", "name": "A", "kind": kind,
            "address": "", "description": "", "contact": null } } }),
        );
    }
    for numbering in values("numbering") {
        parses(&json!({ "SetNumbering": { "numbering": numbering } }));
    }
    for department in values("department") {
        parses(&json!({ "Team": { "EditPerson": { "id": "p", "name": "A",
            "department": department, "function": "", "agency": "", "contact": contact } } }));
    }
    for edit in [
        json!({ "AddAgency": { "name": "A" } }),
        json!({ "EditAgency": { "id": "a", "name": "A", "contact_person": "", "phone": "",
            "mail": "" } }),
        json!({ "RemoveAgency": { "id": "a" } }),
        json!({ "AddList": { "name": "A" } }),
        json!({ "RenameList": { "id": "l", "name": "A" } }),
        json!({ "SetListMembers": { "id": "l", "persons": [], "agencies": [] } }),
        json!({ "RemoveList": { "id": "l" } }),
    ] {
        parses(&json!({ "Team": edit }));
    }
    for category in values("category") {
        parses(&json!({ "Breakdown": { "AddElement": { "category": category, "name": "A" } } }));
        let target = json!({ "New": category });
        parses(&json!({ "Breakdown": { "MarkText": {
            "scene": "s", "mark": mark, "target": target } } }));
    }
    for status in values("status") {
        parses(
            &json!({ "Breakdown": { "EditElement": { "id": "e", "category": "prop",
            "name": "A", "description": "", "status": status, "responsible": null } } }),
        );
    }
    parses(
        &json!({ "EditScene": { "id": "s", "number": "1", "heading": "INT. A - TAG",
        "location": null, "sun": sun } }),
    );
    parses(&json!({ "Breakdown": { "MarkText": {
        "scene": "s", "mark": mark, "target": { "Element": "id" } } } }));
    for owner in ["Person", "Location"] {
        parses(
            &json!({ "Blocked": { "AddBlocked": { "owner": { owner: "id" }, "blocked": {
            "from": "2027-03-15", "to": "2027-03-16", "start": null, "end": null,
            "title": "" } } } }),
        );
    }
    parses(&json!({ "Template": { "PlaceTemplate": {
        "scene": "s", "plan": "p", "template": "t", "at": { "x_m": 1.5, "y_m": 2.0 } } } }));
    parses(&json!({ "Team": { "LockCastNumbers": null } }));
}

/// The offset of a scene's clock arrives under the name the text gives it.
#[test]
fn the_clock_offset_arrives() {
    let sun = json!({ "year": 2026, "month": 6, "day": 21, "hour": 14, "minute": 30,
        "utc_offset_min": 120 });
    let edit = json!({ "EditScene": { "id": "s", "number": "1", "heading": "INT. A - TAG",
        "location": null, "sun": sun } });

    let parsed = serde_json::from_value::<ProjectEdit>(edit);
    let offset = match parsed {
        Ok(ProjectEdit::EditScene { sun: Some(sun), .. }) => sun.utc_offset_min,
        other => panic!("{other:?}"),
    };

    assert_eq!(offset, Some(120));
    assert!(TEXT.contains("\"utc_offset_min\""));
}

/// The strip is a choice inside an edit without a generated list: each shape the text shows
/// parses, and each kind of `Strip` has its shape with exactly its fields.
#[test]
fn the_strip_shapes_are_the_strips() {
    let line = TEXT.lines().find_map(|l| l.strip_prefix("  Strip: "));

    let mut shown = Vec::new();
    for shape in line.unwrap_or_default().split(" | ") {
        let strip: Value = serde_json::from_str(shape).unwrap_or_default();
        parses(&json!({ "Schedule": { "PlaceStrip": {
            "schedule": "s", "day": "d", "at": 0, "strip": strip } } }));

        let mut fields: Vec<String> = strip
            .as_object()
            .into_iter()
            .flatten()
            .map(|(key, _)| key.clone())
            .filter(|key| key != "kind")
            .collect();
        fields.sort();
        shown.push((
            strip["kind"].as_str().unwrap_or_default().to_owned(),
            fields,
        ));
    }
    shown.sort();

    let source = include_str!("../../../model/src/schedule.rs");
    let mut kinds: Vec<(String, Vec<String>)> = variants(source, "Strip")
        .into_iter()
        .map(|(name, mut fields)| {
            fields.sort();
            (name.to_lowercase(), fields)
        })
        .collect();
    kinds.sort();

    assert_eq!(shown, kinds);
}
