//! The colour of a page's revision as a strip down its right side (K-52): in a stack of paper
//! one sees which sheets belong to which revision; the name says it in black and white. Its right edge is 10 mm from the paper's,
//! where a printer still reaches; it breaks around a scene number that reaches that far.
//!
//! ```text
//!                        Blue 2 █  ← name, above the head
//!                                █
//!   INT. ROOM - DAY        12         ▌ ← gap: the number needs the room
//!   Text.                            █▌
//! ```

use super::{
    size_pt, width_pt, PlacedBox, ScriptPage, ScriptSheet, COLUMN_PT, NUMBER_GAP_COLUMNS,
    REVISION_MARK_EDGE_PT, ROW_PT, TOP_PT,
};
use crate::palette::revision;
use crate::script::SceneNumbers;

/// 3 mm: clear of a one-digit scene number on A4.
const WIDTH_PT: f64 = 3.0 * crate::layout::PT_PER_MM;
/// Free room between a text and the strip.
const CLEAR_PT: f64 = 2.0;
/// How far Courier at 12 pt reaches above its baseline.
const ASCENDER_PT: f64 = 7.55;
/// The name's baseline: its top is 10 mm from the paper's edge, clear of the head below.
pub(super) const NAME_BASELINE_PT: f64 = REVISION_MARK_EDGE_PT + ASCENDER_PT;

/// The right end of what a text beside the strip may reach: a revision mark stays left of it.
pub(super) fn limit_pt(sheet: &ScriptSheet) -> f64 {
    size_pt(sheet.paper).0 - REVISION_MARK_EDGE_PT - WIDTH_PT - CLEAR_PT
}

/// Where `name` starts: it ends just left of the strip.
pub(super) fn name_x_pt(sheet: &ScriptSheet, name: &str) -> f64 {
    limit_pt(sheet) - width_pt(name)
}

/// The strip of `page` in pieces from the top to the bottom edge; none without a colour.
pub(super) fn boxes(sheet: &ScriptSheet, page: &ScriptPage) -> Vec<PlacedBox> {
    let Some(color) = page.strip.as_ref().and_then(|s| revision(s.color)) else {
        return Vec::new();
    };
    let height_pt = size_pt(sheet.paper).1;
    let x_pt = size_pt(sheet.paper).0 - REVISION_MARK_EDGE_PT - WIDTH_PT;
    let piece = |from: f64, to: f64| PlacedBox {
        x_pt,
        y_pt: from,
        width_pt: WIDTH_PT,
        height_pt: to - from,
        color,
    };
    let mut pieces = Vec::new();
    let mut from = 0.0;

    for row in wide_rows(sheet, page) {
        let top = TOP_PT + row as f64 * ROW_PT;
        if top > from {
            pieces.push(piece(from, top));
        }
        from = top + ROW_PT;
    }
    pieces.push(piece(from, height_pt));

    pieces
}

/// The rows, top down, whose scene number at the right reaches into the strip.
fn wide_rows(sheet: &ScriptSheet, page: &ScriptPage) -> Vec<usize> {
    if sheet.scene_numbers == SceneNumbers::Hidden {
        return Vec::new();
    }

    let number_x_pt = super::right_pt(sheet.columns) + NUMBER_GAP_COLUMNS as f64 * COLUMN_PT;
    let mut rows: Vec<usize> = page
        .lines
        .iter()
        .filter(|line| {
            let number = line.scene_number.as_deref();
            number.is_some_and(|n| number_x_pt + width_pt(n) > limit_pt(sheet))
        })
        .map(|line| line.row)
        .collect();
    rows.sort_unstable();
    rows.dedup();

    rows
}
