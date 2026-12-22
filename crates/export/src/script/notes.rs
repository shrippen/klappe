//! The notes version of a screenplay (K-17): the set pages at 85 %, the notes small in the
//! room that frees on the right. Line and page breaks stay those of the clean print. A note
//! the page has no room for is cut with `…` and stands whole on pages at the end.
//!
//! ```text
//! ┌──────────────────────────────┐
//! │    INT. SAAL        │ Licht  │  text_x: right of everything set, the same on every page
//! │    Anna geht.       │ prüfen │
//! │                     │ Ton …  │  cut: whole on the pages "Notizen"
//! └──────────────────────────────┘
//! ```

use super::{
    place, BoxKind, Face, Placed, PlacedBox, ScriptPage, ScriptSheet, SheetPage, ASCENT_PT,
    BOTTOM_PT, COLUMN_PT, FONT_PT, LEFT_PT, REVISION_MARK_EDGE_PT, ROW_PT, TOP_PT,
};
use crate::palette::{palette, Theme};
use crate::treatment::wrap;

/// The set block against the clean print.
const SCALE: f64 = 0.85;
/// The type of a note: the smallest that reads.
const NOTE_PT: f64 = 7.0;
/// From one row of a note to the next.
const NOTE_ROW_PT: f64 = 8.4;
/// Between two notes.
const NOTE_GAP_PT: f64 = 3.0;
/// The thin line left of a note, with the room on each side of it.
const RULE_PT: f64 = 0.5;
const RULE_ROOM_PT: f64 = 3.0;
/// What a rule is longer than the rows of its note.
const RULE_TAIL_PT: f64 = 2.0;
const CUT_MARK: char = '…';

/// A note beside a row of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptNote {
    /// The row of the page it belongs to.
    pub row: usize,
    pub text: String,
    /// Where it is from, for the pages at the end: `Seite 3, Szene 12`.
    pub from: String,
}

/// The column the notes stand in.
struct Column {
    text_x: f64,
    /// Characters of a row.
    chars: usize,
}

/// Turns the clean `pages` of the sheet into the notes version: scaled, with the notes of
/// each, and behind them the pages of the notes that were cut, headed `title`.
pub(super) fn add(sheet: &ScriptSheet, title: &str, pages: &mut Vec<SheetPage>) {
    pages.iter_mut().for_each(shrink);
    let Some(width_pt) = pages.first().map(|p| p.width_pt) else {
        return;
    };
    let column = column(sheet, pages, width_pt);

    let mut cut = Vec::new();
    for (page, one) in pages.iter_mut().zip(&sheet.pages) {
        cut.extend(beside(page, one, &column));
    }

    pages.extend(at_the_end(sheet, title, &cut));
}

/// Everything set on the page, towards its top left corner.
fn shrink(page: &mut SheetPage) {
    for text in &mut page.texts {
        text.x_pt *= SCALE;
        text.baseline_pt *= SCALE;
        text.size_pt *= SCALE;
    }
    for field in &mut page.boxes {
        field.x_pt *= SCALE;
        field.y_pt *= SCALE;
        field.width_pt *= SCALE;
        field.height_pt *= SCALE;
    }
}

/// How wide `text` is set.
fn set_width(text: &Placed) -> f64 {
    text.text.chars().count() as f64 * COLUMN_PT * text.size_pt / FONT_PT
}

/// Right of the text area and of what reaches beyond it (scene numbers, revision marks), up
/// to where a printer still reaches.
fn column(sheet: &ScriptSheet, pages: &[SheetPage], width_pt: f64) -> Column {
    let area_pt = (LEFT_PT + sheet.columns as f64 * COLUMN_PT) * SCALE;
    let set_pt = pages
        .iter()
        .flat_map(|p| &p.texts)
        .map(|t| t.x_pt + set_width(t))
        .fold(area_pt, f64::max);
    let text_x = set_pt + 2.0 * RULE_ROOM_PT + RULE_PT;
    let room_pt = width_pt - REVISION_MARK_EDGE_PT - text_x;
    let char_pt = NOTE_PT * COLUMN_PT / FONT_PT;

    Column {
        text_x,
        chars: (room_pt / char_pt).max(1.0) as usize,
    }
}

/// The notes of `one` beside their rows, one below the other; returns those cut short. Every
/// note that follows keeps at least a row.
fn beside(page: &mut SheetPage, one: &ScriptPage, column: &Column) -> Vec<ScriptNote> {
    let bottom_pt = page.height_pt - BOTTOM_PT;
    let ink = palette(Theme::Light).ok().map(|p| p.foreground);
    let mut free_pt = 0.0_f64;
    let mut cut = Vec::new();

    for (i, note) in one.notes.iter().enumerate() {
        let line_pt = (TOP_PT + note.row as f64 * ROW_PT) * SCALE;
        let top_pt = line_pt.max(free_pt);
        let later = (one.notes.len() - i - 1) as f64;
        let room_pt = bottom_pt - top_pt - later * (NOTE_ROW_PT + RULE_TAIL_PT + NOTE_GAP_PT);
        let room = (((room_pt - RULE_TAIL_PT) / NOTE_ROW_PT) as usize).max(1);

        let mut rows = wrap(&note.text, column.chars);
        if rows.len() > room {
            rows.truncate(room);
            shorten(&mut rows, column.chars);
            cut.push(note.clone());
        }

        let height_pt = rows.len() as f64 * NOTE_ROW_PT + RULE_TAIL_PT;
        if let Some(ink) = ink {
            page.boxes.push(PlacedBox {
                x_pt: column.text_x - RULE_ROOM_PT - RULE_PT,
                y_pt: top_pt,
                width_pt: RULE_PT,
                height_pt,
                color: [ink.r, ink.g, ink.b],
                kind: BoxKind::Rule,
            });
        }
        for (n, row) in rows.into_iter().enumerate() {
            page.texts.push(Placed {
                x_pt: column.text_x,
                baseline_pt: top_pt + ASCENT_PT * SCALE + n as f64 * NOTE_ROW_PT,
                face: Face::Regular,
                underline: super::Underline::No,
                size_pt: NOTE_PT,
                text: row,
            });
        }
        free_pt = top_pt + height_pt + NOTE_GAP_PT;
    }

    cut
}

/// Ends the last row in `…`, within `width` characters.
fn shorten(rows: &mut [String], width: usize) {
    let Some(last) = rows.last_mut() else {
        return;
    };

    *last = last.chars().take(width.saturating_sub(1)).collect();
    last.push(CUT_MARK);
}

/// The cut notes whole, full size, each under where it is from.
fn at_the_end(sheet: &ScriptSheet, title: &str, cut: &[ScriptNote]) -> Vec<SheetPage> {
    let (width_pt, height_pt) = super::size_pt(sheet.paper);
    // Rows of a page below its title and the blank row after it.
    let fits = (((height_pt - TOP_PT - BOTTOM_PT) / ROW_PT) as usize).saturating_sub(2);
    let mut rows: Vec<(Face, String)> = Vec::new();
    for note in cut {
        rows.push((Face::Bold, note.from.clone()));
        let text = wrap(&note.text, sheet.columns);
        rows.extend(text.into_iter().map(|row| (Face::Regular, row)));
        rows.push((Face::Regular, String::new()));
    }

    rows.chunks(fits.max(1))
        .map(|chunk| {
            let mut texts = Vec::new();
            let first_pt = TOP_PT + ASCENT_PT;
            place(&mut texts, Face::Bold, LEFT_PT, first_pt, title);
            for (i, (face, row)) in chunk.iter().enumerate() {
                let at_pt = first_pt + (i + 2) as f64 * ROW_PT;
                place(&mut texts, *face, LEFT_PT, at_pt, row);
            }

            SheetPage {
                width_pt,
                height_pt,
                texts,
                boxes: Vec::new(),
            }
        })
        .collect()
}
