//! What a list of edits (`plan_edits`, `project_edits`) says of a variant: the fields it takes.
//! An edit sets every field it has, and serde reads a field left out as `None`, so an edit that
//! leaves one out would clear it unasked; the tools ask for it instead.

use serde_json::{Map, Value};

/// The names of a list of choices as the text shows them: `red green blue`.
pub(crate) fn names<T: Copy>(all: &[T], name: fn(T) -> &'static str) -> String {
    all.iter()
        .map(|one| name(*one))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The lines of the variants in `text`: those after `Variants:`, without headings.
fn variants(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines()
        .skip_while(|l| *l != "Variants:")
        .skip(1)
        .filter(|l| !l.is_empty() && !l.ends_with(':'))
}

fn name_of(line: &str) -> &str {
    line.split([' ', '{']).next().unwrap_or_default()
}

/// The line of the variant `name` in `text`.
pub(crate) fn line_of(text: &'static str, name: &str) -> Option<&'static str> {
    variants(text).find(|l| name_of(l) == name)
}

/// The parts of `inside` between its commas outside any braces or brackets.
fn top_level(inside: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0_i32, 0);
    for (at, c) in inside.char_indices() {
        match c {
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&inside[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&inside[start..]);

    parts
}

/// The fields the variant `name` is listed with in `text`; `None` for a name not listed.
pub(crate) fn fields_of(text: &'static str, name: &str) -> Option<Vec<&'static str>> {
    let line = line_of(text, name)?;
    let inside = line
        .split_once('{')
        .and_then(|(_, rest)| rest.rsplit_once('}'))
        .map_or("", |(fields, _)| fields);

    Some(
        top_level(inside)
            .into_iter()
            .filter_map(|part| part.split(':').next())
            .map(str::trim)
            .filter(|field| !field.is_empty())
            .collect(),
    )
}

/// A field `text` lists for the variant `name` that `given` (its JSON object, `None` for
/// `null`) leaves out.
pub(crate) fn missing_field(
    text: &'static str,
    name: &str,
    given: Option<&Map<String, Value>>,
) -> Option<&'static str> {
    fields_of(text, name)?
        .into_iter()
        .find(|field| given.is_none_or(|given| !given.contains_key(*field)))
}

/// What a tool answers when `field` of `variant` is left out.
pub(crate) fn ask_for(variant: &str, field: &str) -> String {
    format!("`{variant}` needs `{field}`, null to clear it: an edit sets every field.")
}
