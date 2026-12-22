//! Coloured fields under the speeches of chosen figures (K-15), as wide as their text.
//!
//! ```text
//!        ▓▓▓▓ANNA▓▓▓▓
//!     ▓▓▓Hallo, Bert.▓▓▓     one field per line, first figure's colour
//!     ▓▓▓Komm.▓▓▓
//! ```

use std::fmt::Write;

use super::{ScriptPage, COLUMN_PT, LEFT_PT, ROW_PT, TOP_PT};
use crate::canvas::num;
use crate::palette::highlight;

/// What a box on a page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxKind {
    /// The field under a highlighted line (K-15).
    Highlight,
    /// The thin line left of a note (K-17).
    Rule,
}

/// A filled box on a page, under the text: `x_pt` from the left edge, `y_pt` its top below
/// the top of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedBox {
    pub x_pt: f64,
    pub y_pt: f64,
    pub width_pt: f64,
    pub height_pt: f64,
    pub color: [u8; 3],
    pub kind: BoxKind,
}

impl PlacedBox {
    /// Whether a text starting at `x_pt` with its baseline `baseline_pt` below the top stands
    /// on the field: a surface then writes it in dark ink.
    pub fn holds(&self, x_pt: f64, baseline_pt: f64) -> bool {
        let across = x_pt >= self.x_pt && x_pt < self.x_pt + self.width_pt;

        across && baseline_pt > self.y_pt && baseline_pt <= self.y_pt + self.height_pt
    }
}

/// The fields of the highlighted lines of `page`.
pub(super) fn boxes(page: &ScriptPage) -> Vec<PlacedBox> {
    page.lines
        .iter()
        .filter_map(|line| {
            let color = highlight(line.highlight?)?;
            let chars = line.text.trim_end().chars().count();

            (chars > 0).then_some(PlacedBox {
                x_pt: LEFT_PT + line.col as f64 * COLUMN_PT,
                y_pt: TOP_PT + line.row as f64 * ROW_PT,
                width_pt: chars as f64 * COLUMN_PT,
                height_pt: ROW_PT,
                color,
                kind: BoxKind::Highlight,
            })
        })
        .collect()
}

/// `q r g b rg x y w h re f Q`: the colour ends with the field, so the text stays black.
pub(super) fn ops(out: &mut String, field: &PlacedBox, page_height_pt: f64) {
    let [r, g, b] = field.color.map(|c| num(f64::from(c) / f64::from(u8::MAX)));
    let _ = writeln!(
        out,
        "q {r} {g} {b} rg {} {} {} {} re f Q",
        num(field.x_pt),
        num(page_height_pt - field.y_pt - field.height_pt),
        num(field.width_pt),
        num(field.height_pt)
    );
}
