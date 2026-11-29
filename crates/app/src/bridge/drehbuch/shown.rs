//! The screenplay as the editor shows it (D-36), for `scriptShownJson` and `scriptEditJson`.
//! Positions are UTF-16 units, as the text area counts them. The screenplay module counts
//! characters; the functions of the section "Units" are the only place that converts.

use klappe_services::{
    edit_shown, emphasis_at, marks_around, replace_source, shown_ends, shown_lines, toggle_mark,
    Hide, Mark, Marks, Run, ShownChange, ShownEdit, ShownLine, ShownSpot, SourceSpot,
};
use serde_json::{json, Value};

/// What the editor leaves out of its text. Step by step it hides more (`Hide`).
const HIDE: [Hide; 1] = [Hide::Emphasis];

/// What the editor leaves out of its text in the source view: nothing.
const HIDE_NONE: [Hide; 0] = [];

/// The view's name for the text as the writer reads it.
const VIEW_SHOWN: &str = "shown";

/// How the editor shows the source: as the printed screenplay, or as Fountain.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::bridge) enum View {
    Shown,
    Source,
}

impl View {
    /// The view the editor names; anything but "shown" is the source.
    pub(in crate::bridge) fn named(name: &str) -> View {
        match name == VIEW_SHOWN {
            true => View::Shown,
            false => View::Source,
        }
    }

    fn hide(self) -> &'static [Hide] {
        match self {
            View::Shown => &HIDE,
            View::Source => &HIDE_NONE,
        }
    }
}

/// A shown line as `{ text, runs: [{ from, to, bold, italic, underline }], cols }`. `runs`
/// are the stretches that have emphasis. `cols` has per unit of the text the unit where it
/// stands in the source line, and the one where the text ends; null where each unit stands
/// at itself.
fn line_json(line: &str, shown: &ShownLine) -> Value {
    let starts = unit_starts(&shown.text);
    let runs: Vec<Value> = shown
        .runs
        .iter()
        .filter(|r| r.marks.has_emphasis())
        .map(|r| {
            json!({
                "from": starts[r.start],
                "to": starts[r.end],
                "bold": r.marks.bold,
                "italic": r.marks.italic,
                "underline": r.marks.underline,
            })
        })
        .collect();

    json!({ "text": shown.text, "runs": runs, "cols": cols_json(line, shown) })
}

fn cols_json(line: &str, shown: &ShownLine) -> Value {
    if line.is_ascii() && shown.cols.iter().enumerate().all(|(i, col)| *col == i) {
        return Value::Null;
    }

    let cols = unit_cols(line, shown);

    json!(cols)
}

/// The lines of `source` as the editor shows them.
pub(in crate::bridge) fn shown_json(source: &str, view: View) -> String {
    let lines = source
        .split('\n')
        .zip(shown_lines(source, view.hide()))
        .map(|(line, shown)| line_json(line, &shown))
        .collect();

    Value::Array(lines).to_string()
}

fn number(change: &Value, key: &str) -> usize {
    change[key]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or_default()
}

fn flag(run: &Value, key: &str) -> bool {
    run[key].as_bool().unwrap_or_default()
}

/// The change `{ line, from, endLine, to, typed, runs }`; `endLine` is `line` when missing.
fn read_change(source: &str, hide: &[Hide], change: &str) -> Option<ShownChange> {
    let change: Value = serde_json::from_str(change).ok()?;
    let line = number(&change, "line");
    let end = change["endLine"]
        .as_u64()
        .map_or(line, |_| number(&change, "endLine"));
    let typed = change["typed"].as_str()?;
    let runs = change["runs"]
        .as_array()
        .map(|runs| {
            runs.iter()
                .map(|run| Run {
                    start: chars_at(typed, number(run, "from")),
                    end: chars_at(typed, number(run, "to")),
                    marks: Marks {
                        bold: flag(run, "bold"),
                        italic: flag(run, "italic"),
                        underline: flag(run, "underline"),
                        note: false,
                        boneyard: false,
                    },
                })
                .collect()
        })
        .unwrap_or_default();
    let line_count = source.split('\n').count();
    let (first, last) = ends((line, end), line_count);
    let (head, tail) = shown_ends(source, hide, (first, last));
    let (head, tail) = (head.text, tail.text);

    Some(ShownChange {
        from: ShownSpot {
            line: first,
            col: chars_at(&head, number(&change, "from")),
        },
        to: ShownSpot {
            line: last,
            col: chars_at(&tail, number(&change, "to")),
        },
        typed: typed.to_owned(),
        runs,
    })
}

/// An edit as `{ source, from, to, shown }`: the old lines `from..to` now the lines `shown`.
fn edited_json(edited: &ShownEdit) -> String {
    let lines: Vec<&str> = edited.source.split('\n').collect();
    let shown: Vec<Value> = edited
        .shown
        .iter()
        .enumerate()
        .map(|(n, shown)| line_json(lines[edited.from + n], shown))
        .collect();

    json!({
        "source": edited.source,
        "from": edited.from,
        "to": edited.to,
        "shown": shown,
    })
    .to_string()
}

/// `source` after the change, as `edited_json`. Empty for a change that cannot be read.
pub(in crate::bridge) fn edit_json(source: &str, change: &str, view: View) -> String {
    let Some(change) = read_change(source, view.hide(), change) else {
        return String::new();
    };

    edited_json(&edit_shown(source, view.hide(), &change))
}

/// `source` with the text from line `line`, column `from` to line `end`, column `to`
/// replaced by `text`, as `edited_json`. The columns are UTF-16 units of the source lines.
pub(in crate::bridge) fn replace_json(
    source: &str,
    (line, from): (usize, usize),
    (end, to): (usize, usize),
    text: &str,
    view: View,
) -> String {
    let (from, to) = source_spots(source, (line, from), (end, to));

    edited_json(&replace_source(source, view.hide(), from, to, text))
}

fn mark_named(name: &str) -> Option<Mark> {
    match name {
        "bold" => Some(Mark::Bold),
        "italic" => Some(Mark::Italic),
        "underline" => Some(Mark::Underline),
        _ => None,
    }
}

/// `source` with the emphasis `mark` ("bold", "italic", "underline") toggled over the source
/// text from `from` to `to`, as `edited_json`. Empty for an unknown mark.
pub(in crate::bridge) fn toggle_json(
    source: &str,
    (from, to): ((usize, usize), (usize, usize)),
    mark: &str,
    view: View,
) -> String {
    let Some(mark) = mark_named(mark) else {
        return String::new();
    };
    let range = source_spots(source, from, to);

    edited_json(&toggle_mark(source, view.hide(), range, mark))
}

/// The emphasis the source text from `from` to `to` has, as `{ bold, italic, underline,
/// heading }`: what all of it has, `heading` when bold is not for the writer to set.
pub(in crate::bridge) fn emphasis_json(
    source: &str,
    (from, to): ((usize, usize), (usize, usize)),
) -> String {
    let (from, to) = source_spots(source, from, to);
    let state = emphasis_at(source, from, to);

    json!({
        "bold": state.marks.bold,
        "italic": state.marks.italic,
        "underline": state.marks.underline,
        "heading": state.heading,
    })
    .to_string()
}

/// The marks that open and close the emphasis `{ bold, italic, underline }`, as `{ open,
/// close }`: the ones Ctrl+B writes (`_***` and `***_` for all three). Empty for a text that
/// cannot be read.
pub(in crate::bridge) fn marks_json(emphasis: &str) -> String {
    let Ok(emphasis) = serde_json::from_str::<Value>(emphasis) else {
        return String::new();
    };
    let marks = Marks {
        bold: flag(&emphasis, "bold"),
        italic: flag(&emphasis, "italic"),
        underline: flag(&emphasis, "underline"),
        note: false,
        boneyard: false,
    };
    let (open, close) = marks_around(marks);

    json!({ "open": open, "close": close }).to_string()
}

// Units: the window counts UTF-16 units, the screenplay module characters.

/// The first and the last line a change over lines `first` to `last` touches, as the module
/// reads them: the first within the text, the last from the first on.
fn ends((first, last): (usize, usize), line_count: usize) -> (usize, usize) {
    let first = first.min(line_count - 1);

    (first, last.clamp(first, line_count - 1))
}

/// The characters of `text` before UTF-16 unit `units`; a unit inside a character counts it.
fn chars_at(text: &str, units: usize) -> usize {
    let mut seen = 0;

    text.chars()
        .take_while(|c| {
            let before = seen;
            seen += c.len_utf16();
            before < units
        })
        .count()
}

/// Per character of `text` the UTF-16 unit where it starts, and the unit where the text ends.
fn unit_starts(text: &str) -> Vec<usize> {
    let mut unit = 0;
    let mut starts = Vec::with_capacity(text.len() + 1);

    for ch in text.chars() {
        starts.push(unit);
        unit += ch.len_utf16();
    }
    starts.push(unit);

    starts
}

/// Per UTF-16 unit of the shown text the unit where it stands in the source line `line`, and the
/// unit where the text ends.
fn unit_cols(line: &str, shown: &ShownLine) -> Vec<usize> {
    let units = unit_starts(line);
    let mut cols = Vec::with_capacity(shown.cols.len());

    for (ch, at) in shown.text.chars().zip(&shown.cols) {
        cols.push(units[*at]);
        if ch.len_utf16() == 2 {
            cols.push(units[*at] + 1);
        }
    }
    cols.push(units[shown.cols.last().copied().unwrap_or(0)]);

    cols
}

/// The places `from` and `to` (line, UTF-16 unit of the source line) in characters.
fn source_spots(
    source: &str,
    from: (usize, usize),
    to: (usize, usize),
) -> (SourceSpot, SourceSpot) {
    let lines: Vec<&str> = source.split('\n').collect();
    let (first, last) = ends((from.0, to.0), lines.len());
    let at = |line: usize, units: usize| SourceSpot {
        line,
        col: chars_at(lines[line], units),
    };

    (at(first, from.1), at(last, to.1))
}
