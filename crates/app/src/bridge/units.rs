//! Where text positions change their unit. The window's text area counts UTF-16 units, `script/`
//! and the assistant's tools count characters, the findings of `script/` give bytes of a line.
//! Every conversion between them is here, nowhere else.
//!
//! ```text
//! "🎬 Anna"   unit 3 ("A")  ◄──►  char 2   ◄──►  byte 5
//! ```

use klappe_services::{ShownLine, SourceSpot};

/// The first and the last line a change over lines `first` to `last` touches, as the module
/// reads them: the first within the text, the last from the first on.
pub(super) fn ends((first, last): (usize, usize), line_count: usize) -> (usize, usize) {
    let first = first.min(line_count - 1);

    (first, last.clamp(first, line_count - 1))
}

/// The characters of `text` before UTF-16 unit `units`; a unit inside a character counts it.
pub(super) fn chars_at(text: &str, units: usize) -> usize {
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
pub(super) fn unit_starts(text: &str) -> Vec<usize> {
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
pub(super) fn unit_cols(line: &str, shown: &ShownLine) -> Vec<usize> {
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
pub(super) fn source_spots(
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

/// The UTF-16 unit where character `chars` of `text` starts (the end for one past the last).
pub(super) fn units_at(text: &str, chars: usize) -> usize {
    text.chars().take(chars).map(char::len_utf16).sum()
}

/// The length of `text` in UTF-16 units.
pub(super) fn units_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The characters of `text` before byte `at`, which lies on a character border.
pub(super) fn chars_before(text: &str, at: usize) -> usize {
    text[..at].chars().count()
}
