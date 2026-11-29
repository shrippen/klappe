//! The VFX sheet of a scene as PDF (LH-126): the shots that ask for VFX as rows, the points of
//! the checklist that one of them needs as columns, and room to write on set.
//!
//! ```text
//! ┌──────────────────────────────────────────────────┐
//! │ 14 · Wachraum · Plan A · VFX-Checkliste          │
//! │ Shot Effekt          ⟋  ⟋  ⟋  ⟋   Notiz           │  point names turned up
//! │ ──────────────────────────────────────────────── │
//! │ 14.3 Lichtstrahl     ☐  ☐  ☐  –                   │  ☐ needed, ■ done, – not needed
//! │ 14.4 Atemhauch       ☐  –  –  ☐                   │
//! └──────────────────────────────────────────────────┘
//! ```
//!
//! The sheet has the plan page's paper and orientation. A scene with no such shot gets none; more
//! rows than fit go on a next sheet under the same head.

use klappe_model::{FloorPlan, Shot};
use klappe_stellprobe::{ordered_shots, ShotOrder};

use crate::canvas::{Anchor, Dash, Fill, Geom, Prim, Rect, Sheet, Stroke, Weight};
use crate::error::ExportError;
use crate::layout::{sheet_size_pt, GAP_PT, PT_PER_MM, TITLE_BAND_PT};
use crate::metrics::text_width_pt;
use crate::page::Page;
use crate::palette::Palette;
use crate::sheet_writer::SheetWriter;
use crate::table::{
    cell_lines, sheet_title, CELL_PT, HEAD_RULE_PT, LINE_PT, PAD_PT, ROW_PAD_PT, ROW_RULE_PT,
};

/// Side of a box and its line.
const BOX_PT: f64 = 8.0;
const BOX_LINE_PT: f64 = 0.75;
/// A point's name is turned up so ten columns fit upright; longer than this it wraps, to at
/// most `HEAD_LINES` lines side by side.
const HEAD_LENGTH_PT: f64 = 110.0;
const HEAD_LINES: usize = 2;
/// Clockwise, so the text runs upward.
const UP_DEG: f64 = 270.0;
/// A row is as tall as this many lines of text at least: room for a hand to write.
const MIN_ROW_LINES: usize = 2;
/// What the effect and the note column share, by weight: the note is for writing.
const EFFECT_WEIGHT: f64 = 2.0;
const NOTE_WEIGHT: f64 = 3.0;
/// The note column and the effect column are never narrower than this.
const MIN_FREE_PT: f64 = 120.0;
/// Placed in a cell the shot does not need the point in.
const NOT_NEEDED: &str = "\u{2013}";
const CLASS: &str = "vfx-cell";

/// One shot's row: its cells, without the notes.
struct Row<'a> {
    shot: &'a Shot,
    effect: Vec<String>,
    lines: usize,
}

pub(crate) fn sheets(
    plan: &FloorPlan,
    page: &Page,
    pal: &Palette,
    order: ShotOrder,
) -> Result<Vec<Sheet>, ExportError> {
    let shots: Vec<&Shot> = ordered_shots(plan, order)
        .into_iter()
        .map(|(_, shot)| shot)
        .filter(|shot| shot.vfx.is_set())
        .collect();
    if shots.is_empty() {
        return Ok(Vec::new());
    }

    let texts = &page.texts.shots;
    let points: Vec<&(String, String)> = texts
        .vfx
        .points
        .iter()
        .filter(|(id, _)| shots.iter().any(|s| s.vfx.needs.contains(id)))
        .collect();

    let (width_pt, height_pt) = sheet_size_pt(page);
    let margin = page.margin_mm.max(0.0) * PT_PER_MM;
    let content_w = width_pt - 2.0 * margin;
    let top = margin + TITLE_BAND_PT + GAP_PT;
    if content_w <= 0.0 || height_pt - margin <= top {
        return Err(ExportError::PageTooSmall);
    }

    let names: Vec<Vec<String>> = points.iter().map(|(_, name)| head_lines(name)).collect();
    let columns = Columns::new(&shots, &texts.columns.number, &names, content_w)?;
    let rows: Vec<Row> = shots
        .iter()
        .map(|shot| {
            let effect = cell_lines(
                &shot.vfx.effect,
                columns.effect - 2.0 * PAD_PT,
                Weight::Regular,
            );
            let lines = effect.len().max(MIN_ROW_LINES);

            Row {
                shot,
                effect,
                lines,
            }
        })
        .collect();

    let title = sheet_title(page, &texts.vfx.title);
    let mut writer = SheetWriter::new(pal, (width_pt, height_pt), margin, &title);
    writer.set_rule_w(content_w);
    let mut sheet = Printed {
        w: writer,
        columns: &columns,
        heads: &names,
        effect_head: &texts.vfx.effect,
        number_head: &texts.columns.number,
        note_head: &texts.columns.note,
    };

    sheet.begin();
    for row in &rows {
        let height = row.lines as f64 * LINE_PT + 2.0 * ROW_PAD_PT;
        if !sheet.w.fits(height) && sheet.w.rows() > 0 {
            sheet.w.close();
            sheet.begin();
        }

        sheet.row(row, &points);
    }

    Ok(sheet.w.finish())
}

/// A point's name as the lines it is turned up in.
fn head_lines(name: &str) -> Vec<String> {
    let mut lines = cell_lines(name, HEAD_LENGTH_PT, Weight::Bold);
    lines.truncate(HEAD_LINES);

    lines
}

/// Where the columns stand, left to right: shot, effect, the points, notes.
struct Columns {
    number: f64,
    effect: f64,
    point: f64,
    /// How far the point names reach up from the head's foot.
    head_h: f64,
    count: usize,
}

impl Columns {
    fn new(
        shots: &[&Shot],
        number_head: &str,
        names: &[Vec<String>],
        content_w: f64,
    ) -> Result<Self, ExportError> {
        let widest = shots
            .iter()
            .map(|s| text_width_pt(&s.number, CELL_PT, Weight::Regular))
            .fold(text_width_pt(number_head, CELL_PT, Weight::Bold), f64::max);
        let number = widest + 2.0 * PAD_PT;
        let lines = names.iter().map(Vec::len).max().unwrap_or(1);
        let point = lines as f64 * LINE_PT + 2.0 * PAD_PT;
        let head_h = names
            .iter()
            .flatten()
            .map(|l| text_width_pt(l, CELL_PT, Weight::Bold))
            .fold(0.0, f64::max)
            + 2.0 * PAD_PT;

        let free = content_w - number - point * names.len() as f64;
        if free < MIN_FREE_PT {
            return Err(ExportError::PageTooSmall);
        }

        Ok(Columns {
            number,
            effect: free * EFFECT_WEIGHT / (EFFECT_WEIGHT + NOTE_WEIGHT),
            point,
            head_h,
            count: names.len(),
        })
    }

    /// Left edge of the point `i`, from the margin.
    fn point_x(&self, i: usize) -> f64 {
        self.number + self.effect + i as f64 * self.point
    }

    /// Left edge of the notes, from the margin.
    fn note_x(&self) -> f64 {
        self.point_x(self.count)
    }
}

/// The sheets under construction and what every sheet repeats.
struct Printed<'a> {
    w: SheetWriter<'a>,
    columns: &'a Columns,
    heads: &'a [Vec<String>],
    effect_head: &'a str,
    number_head: &'a str,
    note_head: &'a str,
}

impl Printed<'_> {
    /// Title and head at the top of a new sheet.
    fn begin(&mut self) {
        self.w.begin();

        let x = self.w.margin();
        let bottom = self.w.y() + self.columns.head_h.max(LINE_PT + 2.0 * ROW_PAD_PT);
        let base = bottom - PAD_PT;
        let c = self.columns;
        self.w
            .text(x + PAD_PT, base, CELL_PT, Weight::Bold, self.number_head);
        self.w.text(
            x + c.number + PAD_PT,
            base,
            CELL_PT,
            Weight::Bold,
            self.effect_head,
        );
        self.w.text(
            x + c.note_x() + PAD_PT,
            base,
            CELL_PT,
            Weight::Bold,
            self.note_head,
        );

        for (i, lines) in self.heads.iter().enumerate() {
            for (k, line) in lines.iter().enumerate() {
                // The baseline of a turned line is its right edge; the next line stands left of it.
                let at = (
                    x + c.point_x(i) + c.point - PAD_PT - ROW_PAD_PT - k as f64 * LINE_PT,
                    base,
                );
                self.w.push(turned(at, line, self.w.palette()));
            }
        }

        self.w.advance(bottom - self.w.y());
        self.w.rule(HEAD_RULE_PT, self.w.palette().foreground);
        self.w.reset_rows();
    }

    /// A shot's row: number, effect, a box or a stroke for each point, an empty note, a rule.
    fn row(&mut self, row: &Row, points: &[&(String, String)]) {
        let (x, y) = (self.w.margin(), self.w.y());
        let c = self.columns;
        let height = row.lines as f64 * LINE_PT + 2.0 * ROW_PAD_PT;

        self.w.text(
            x + PAD_PT,
            y + ROW_PAD_PT + CELL_PT,
            CELL_PT,
            Weight::Regular,
            &row.shot.number,
        );
        for (k, line) in row.effect.iter().enumerate() {
            let at = y + ROW_PAD_PT + k as f64 * LINE_PT + CELL_PT;
            self.w
                .text(x + c.number + PAD_PT, at, CELL_PT, Weight::Regular, line);
        }

        for (i, (id, _)) in points.iter().enumerate() {
            let middle = (x + c.point_x(i) + c.point / 2.0, y + height / 2.0);
            let needed = row.shot.vfx.needs.contains(id);
            let done = row.shot.vfx.done.contains(id);
            match needed {
                true => self.boxed(middle, done),
                false => self.dash(middle),
            }
        }

        self.w.advance(height);
        self.w.rule(ROW_RULE_PT, self.w.palette().muted);
        self.w.count_row();
    }

    fn boxed(&mut self, middle: (f64, f64), done: bool) {
        let rgb = self.w.palette().foreground;
        let fill = done.then_some(Fill { rgb, opacity: 1.0 });

        self.w.push(Prim::Shape {
            class: if done { "vfx-box done" } else { "vfx-box" }.into(),
            geom: Geom::Rect(Rect {
                x: middle.0 - BOX_PT / 2.0,
                y: middle.1 - BOX_PT / 2.0,
                w: BOX_PT,
                h: BOX_PT,
            }),
            fill,
            stroke: Some(Stroke {
                rgb,
                width_pt: BOX_LINE_PT,
                dash: Dash::Solid,
            }),
        });
    }

    fn dash(&mut self, middle: (f64, f64)) {
        self.w.push(Prim::Text {
            class: CLASS.into(),
            rotation_deg: 0.0,
            at: (middle.0, middle.1 + CELL_PT * 0.35),
            anchor: Anchor::Middle,
            size_pt: CELL_PT,
            weight: Weight::Regular,
            rgb: self.w.palette().foreground,
            text: NOT_NEEDED.into(),
        });
    }
}

/// A line of a point's name reading upward from `at`.
fn turned(at: (f64, f64), text: &str, pal: &Palette) -> Prim {
    Prim::Text {
        class: CLASS.into(),
        rotation_deg: UP_DEG,
        at,
        anchor: Anchor::Start,
        size_pt: CELL_PT,
        weight: Weight::Bold,
        rgb: pal.foreground,
        text: text.to_owned(),
    }
}
