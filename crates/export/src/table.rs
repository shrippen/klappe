//! The shot list as PDF sheets: a table with the head row repeated on every sheet.
//!
//! ```text
//! ┌──────────────────────────────────────────┐
//! │ Szene 12 · Sängersaal · Plan A · Shotliste│
//! │ Nr. Kam Obj. Größe … Beschreibung  Notiz │
//! │ ───────────────────────────────────────  │
//! │ 12.1 A  35  Totale … Elisabeth tritt …   │
//! │ ───────────────────────────────────────  │
//! └──────────────────────────────────────────┘
//! ```
//!
//! Short columns (number, camera, short name, lens, size, angle, movement, times) take what their
//! words need; the free text columns share the rest and wrap. When a shot has a storyboard image
//! (LH-74), a column after the short name shows it small and its row is as high as the image;
//! the spreadsheets have no such column. Sheets have the plan page's paper and orientation.
//! Upright, sixteen columns do not fit at a readable size, so each shot takes two lines of the
//! table: the short columns on top, and under them, indented, the free text columns as
//! "Name: text" over the full width.
//!
//! ```text
//! │ Nr.  Kam Obj. Größe  Persp.  Bewegung Von Bis Dauer │
//! │ Beschreibung · Requisiten · Technik · Team · …      │
//! │ 12.1 A   35   Totale Normal. Statisch 0   6   6     │
//! │      Beschreibung: Elisabeth tritt durch die Tür,   │
//! │      bleibt am Fenster stehen …                     │
//! ```

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;

use klappe_model::{FloorPlan, Orientation, Shot};
use klappe_stellprobe::{axis_jumps, ordered_shots, ShotOrder};

use crate::canvas::{Prim, Sheet, Weight};
use crate::error::ExportError;
use crate::image::Picture;
use crate::layout::MIN_TEXT_PT;
use crate::metrics::text_width_pt;
use crate::page::{Page, ShotColumns};
use crate::palette::{Palette, Rgb};
use crate::sheet_writer::{row_height, titled, wrapped, Frame, SheetWriter};
use crate::shots::{cells, heads, COLUMNS as LIST_COLUMNS};

pub(crate) const CELL_PT: f64 = MIN_TEXT_PT;
pub(crate) const LINE_PT: f64 = 10.5;
pub(crate) const PAD_PT: f64 = 2.5;
/// Rounding slack when a width comes back from `+ 2 * PAD_PT - 2 * PAD_PT`.
const FIT_SLACK_PT: f64 = 1e-6;
pub(crate) const ROW_PAD_PT: f64 = 3.0;
pub(crate) const HEAD_RULE_PT: f64 = 0.75;
pub(crate) const ROW_RULE_PT: f64 = 0.5;
/// Longer cells are cut, so one row always fits a sheet.
const MAX_CELL_LINES: usize = 8;
const ELLIPSIS: char = '…';
/// The columns of the shot list (`shots::heads`) and, on the sheets only, the storyboard image
/// after the short name.
const COLUMNS: usize = LIST_COLUMNS + 1;
const IMAGE_COLUMN: usize = 3;
/// Columns before this index are short (number … duration); the rest are free text.
const FIRST_TEXT_COLUMN: usize = 11;
const DESCRIPTION_COLUMN: usize = 11;
/// The box a storyboard image is fitted into, 16:9; the image column is as wide.
const THUMB_W_PT: f64 = 64.0;
const THUMB_H_PT: f64 = 36.0;
const THUMB_CLASS: &str = "storyboard";

/// Whether the image column is printed: only when a shot has an image.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ImageColumn {
    Shown,
    Left,
}
/// Share of the table a short column may take at most.
const SHORT_COLUMN_MAX: f64 = 0.2;
/// The description gets twice the room of the other free text columns.
const DESCRIPTION_WEIGHT: f64 = 2.0;
const TEXT_WEIGHT: f64 = 1.0;
/// A setup's heading row in shooting order.
const BAND_PT: f64 = LINE_PT + 2.0 * ROW_PAD_PT;
const HEAD_SEPARATOR: &str = " · ";

pub(crate) fn sheets(
    plan: &FloorPlan,
    page: &Page,
    pal: &Palette,
    order: ShotOrder,
) -> Result<Vec<Sheet>, ExportError> {
    if plan.shots.is_empty() {
        return Ok(Vec::new());
    }

    let orientation = page.orientation;
    let upright = orientation == Orientation::Portrait;
    let frame = Frame::of(page);
    if !frame.has_room() {
        return Err(ExportError::PageTooSmall);
    }

    let content_w = frame.content_w;

    let texts = &page.texts.shots;
    let ordered = ordered_shots(plan, order);
    let rows = shot_cells(plan, page, &ordered);
    let pictures = shot_pictures(page, &ordered)?;
    let thumbs = match pictures.iter().any(Option::is_some) {
        true => ImageColumn::Shown,
        false => ImageColumn::Left,
    };
    let head = head_cells(&texts.columns);
    let widths = if upright {
        short_widths(&head, &rows, content_w, thumbs)
    } else {
        column_widths(&head, &rows, content_w, thumbs)
    };
    let head_cells = wrapped(&head, &widths, Weight::Bold);
    let indent = widths[0];
    let extra_w = content_w - indent - 2.0 * PAD_PT;
    let head_extra = head_extra(&head, extra_w, orientation);

    let table_w = table_width(&widths, content_w, orientation);
    let mut writer = frame.writer(pal, &titled(page, &texts.title));
    writer.set_rule_w(table_w);
    let mut ctx = Ctx {
        w: writer,
        widths: &widths,
        head: &head_cells,
        head_extra: &head_extra,
        indent,
    };

    ctx.begin();
    let mut setup = 0;
    for ((row, (shot_setup, _)), picture) in rows.iter().zip(&ordered).zip(&pictures) {
        let lines = wrapped(row, &widths, Weight::Regular);
        let extra = extra_lines(row, &head, extra_w, orientation);
        let top_h = row_height(&lines).max(picture_row_h(picture.as_ref()));
        let height = top_h + extra.len() as f64 * LINE_PT;

        // A setup's heading never stands alone at the foot of a sheet, and a setup that
        // runs onto a new sheet gets its heading again there.
        let shooting = order == ShotOrder::Shooting;
        let mut heading = shooting && *shot_setup != setup;
        let band_h = if heading { BAND_PT } else { 0.0 };
        if !ctx.w.fits(band_h + height) && ctx.w.rows() > 0 {
            ctx.w.close();
            ctx.begin();
            heading = shooting;
        }
        if heading {
            setup = *shot_setup;
            ctx.band(&format!("{} {setup}", texts.columns.setup));
        }
        let rule = (ROW_RULE_PT, pal.muted);
        ctx.shot(&lines, &extra, Weight::Regular, rule, picture.as_ref());
    }

    Ok(ctx.w.finish())
}

/// Upright, the free text lines run under the short columns: the table is as wide as the page.
fn table_width(widths: &[f64; COLUMNS], content_w: f64, orientation: Orientation) -> f64 {
    match orientation {
        Orientation::Portrait => content_w,
        Orientation::Landscape => widths.iter().sum(),
    }
}

fn shot_cells(plan: &FloorPlan, page: &Page, ordered: &[(usize, &Shot)]) -> Vec<[String; COLUMNS]> {
    let jumps = axis_jumps(plan);

    ordered
        .iter()
        .map(|(_, s)| {
            let row = cells(
                s,
                plan,
                &jumps,
                &page.texts.shots,
                page.texts.decimal_separator,
            );

            with_image_column(row, String::new())
        })
        .collect()
}

/// The head of the shot list, with the image column's.
fn head_cells(columns: &ShotColumns) -> [String; COLUMNS] {
    with_image_column(heads(columns).map(str::to_owned), columns.image.clone())
}

/// `cells` of the shot list with `image` put in at the image column.
fn with_image_column(cells: [String; LIST_COLUMNS], image: String) -> [String; COLUMNS] {
    let mut image = Some(image);

    std::array::from_fn(|i| match i.cmp(&IMAGE_COLUMN) {
        Ordering::Less => cells[i].clone(),
        Ordering::Equal => image.take().unwrap_or_default(),
        Ordering::Greater => cells[i - 1].clone(),
    })
}

/// Each shot's storyboard image, from the bytes the caller handed in for its file; one file
/// is parsed once. A shot whose file has no bytes prints without an image (the caller could
/// not read it); bytes that are no image are an error, as on the plan.
fn shot_pictures(
    page: &Page,
    ordered: &[(usize, &Shot)],
) -> Result<Vec<Option<Arc<Picture>>>, ExportError> {
    let mut parsed: HashMap<&str, Arc<Picture>> = HashMap::new();
    let mut out = Vec::new();
    for (_, shot) in ordered {
        let file = shot.image.as_deref();
        let Some((file, bytes)) = file.and_then(|f| Some((f, page.images.get(f)?))) else {
            out.push(None);
            continue;
        };
        if let Some(picture) = parsed.get(file) {
            out.push(Some(Arc::clone(picture)));
            continue;
        }

        let picture = Arc::new(Picture::parse(file, bytes)?);
        parsed.insert(file, Arc::clone(&picture));
        out.push(Some(picture));
    }

    Ok(out)
}

/// How high a row must be for its image; 0 without one.
fn picture_row_h(picture: Option<&Arc<Picture>>) -> f64 {
    match picture {
        Some(_) => THUMB_H_PT + 2.0 * ROW_PAD_PT,
        None => 0.0,
    }
}

/// The image fitted into a cell `cell_w` wide at `(x, y)`, its top left corner: as large as
/// the box allows, its sides kept. `None` when the cell or the image has no size.
fn thumb(picture: &Arc<Picture>, (x, y): (f64, f64), cell_w: f64) -> Option<Prim> {
    let (width_px, height_px) = picture.size_px()?;
    let room_w = cell_w.min(THUMB_W_PT);
    if room_w <= 0.0 || width_px == 0 || height_px == 0 {
        return None;
    }

    let scale = (room_w / f64::from(width_px)).min(THUMB_H_PT / f64::from(height_px));

    Some(Prim::Image {
        class: THUMB_CLASS.into(),
        at: (x, y),
        width_pt: f64::from(width_px) * scale,
        height_pt: f64::from(height_px) * scale,
        rotation_deg: 0.0,
        opacity: 1.0,
        picture: Arc::clone(picture),
    })
}

/// The shot list's sheets: the shared writer, and the head and widths every sheet repeats.
struct Ctx<'a> {
    w: SheetWriter<'a>,
    widths: &'a [f64; COLUMNS],
    head: &'a [Vec<String>],
    /// Upright: the second head line, over the free text columns.
    head_extra: &'a [String],
    /// Upright: how far the free text lines are indented.
    indent: f64,
}

impl Ctx<'_> {
    /// Title and head row at the top of a new sheet.
    fn begin(&mut self) {
        self.w.begin();
        let (head, extra) = (self.head, self.head_extra);
        let rule = (HEAD_RULE_PT, self.w.palette().foreground);
        self.shot(head, extra, Weight::Bold, rule, None);
        self.w.reset_rows();
    }

    /// A row with the shot's image, and under it the free text lines of an upright table, with
    /// one rule below both.
    fn shot(
        &mut self,
        lines: &[Vec<String>],
        extra: &[String],
        weight: Weight,
        (rule_pt, rule): (f64, Rgb),
        picture: Option<&Arc<Picture>>,
    ) {
        if let Some(picture) = picture {
            let left: f64 = self.widths[..IMAGE_COLUMN].iter().sum();
            let at = (self.w.margin() + left + PAD_PT, self.w.y() + ROW_PAD_PT);
            let cell_w = self.widths[IMAGE_COLUMN] - 2.0 * PAD_PT;
            if let Some(prim) = thumb(picture, at, cell_w) {
                self.w.push(prim);
            }
        }

        let min_h = picture_row_h(picture);
        if extra.is_empty() {
            self.w
                .tall_row(lines, self.widths, weight, (rule_pt, rule), min_h);
            return;
        }

        self.w
            .tall_row(lines, self.widths, weight, (0.0, rule), min_h);
        let x = self.w.margin() + self.indent + PAD_PT;
        let top = self.w.y() - ROW_PAD_PT;
        for (k, text) in extra.iter().enumerate() {
            self.w
                .text(x, top + k as f64 * LINE_PT + CELL_PT, CELL_PT, weight, text);
        }
        self.w.advance(extra.len() as f64 * LINE_PT);
        self.w.rule(rule_pt, rule);
    }

    /// A heading over the rows that follow, e.g. "Setup 2".
    fn band(&mut self, text: &str) {
        let at = (self.w.margin() + PAD_PT, self.w.y() + ROW_PAD_PT + CELL_PT);
        self.w.text(at.0, at.1, CELL_PT, Weight::Bold, text);

        self.w.advance(BAND_PT);
        self.w.rule(ROW_RULE_PT, self.w.palette().muted);
    }
}

/// Upright: the short columns as wide as their words; the free text columns have no width of
/// their own, they run under the row (see `extra_lines`).
fn short_widths(
    head: &[String; COLUMNS],
    rows: &[[String; COLUMNS]],
    content_w: f64,
    thumbs: ImageColumn,
) -> [f64; COLUMNS] {
    let keep = |i: usize| i < FIRST_TEXT_COLUMN;
    let head: [String; COLUMNS] = std::array::from_fn(|i| {
        if keep(i) {
            head[i].clone()
        } else {
            String::new()
        }
    });
    let rows: Vec<[String; COLUMNS]> = rows
        .iter()
        .map(|r| std::array::from_fn(|i| if keep(i) { r[i].clone() } else { String::new() }))
        .collect();
    let widths = column_widths(&head, &rows, content_w, thumbs);

    std::array::from_fn(|i| if keep(i) { widths[i] } else { 0.0 })
}

/// Upright: the free text cells of a shot as "Name: text" lines, empty cells left out.
fn extra_lines(
    row: &[String; COLUMNS],
    head: &[String; COLUMNS],
    max_w: f64,
    orientation: Orientation,
) -> Vec<String> {
    let mut lines = Vec::new();
    if orientation == Orientation::Landscape {
        return lines;
    }

    for i in FIRST_TEXT_COLUMN..COLUMNS {
        if row[i].trim().is_empty() {
            continue;
        }

        lines.extend(cell_lines(
            &format!("{}: {}", head[i], row[i]),
            max_w,
            Weight::Regular,
        ));
    }

    lines
}

/// Upright: the names of the free text columns on one line under the head row.
fn head_extra(head: &[String; COLUMNS], max_w: f64, orientation: Orientation) -> Vec<String> {
    if orientation == Orientation::Landscape {
        return Vec::new();
    }

    let names: Vec<&str> = head[FIRST_TEXT_COLUMN..]
        .iter()
        .map(String::as_str)
        .collect();

    cell_lines(&names.join(HEAD_SEPARATOR), max_w, Weight::Bold)
}

/// Short columns as wide as their words, the image column as wide as its box when it is
/// shown, free text columns share the rest by need. When even the narrowest layout is too
/// wide, everything shrinks alike (long words then break).
fn column_widths(
    head: &[String; COLUMNS],
    rows: &[[String; COLUMNS]],
    content_w: f64,
    thumbs: ImageColumn,
) -> [f64; COLUMNS] {
    let mut widths = [0.0; COLUMNS];
    let mut used = [false; COLUMNS];

    for (i, title) in head.iter().enumerate() {
        let widest_head = title
            .split_whitespace()
            .map(|w| text_width_pt(w, CELL_PT, Weight::Bold))
            .fold(0.0, f64::max);
        if i == IMAGE_COLUMN {
            widths[i] = match thumbs {
                ImageColumn::Shown => widest_head.max(THUMB_W_PT) + 2.0 * PAD_PT,
                ImageColumn::Left => 0.0,
            };
            continue;
        }

        let widest_cell = rows.iter().map(|r| widest_line(&r[i])).fold(0.0, f64::max);
        used[i] = rows.iter().any(|r| !r[i].is_empty());

        widths[i] = if i < FIRST_TEXT_COLUMN {
            widest_head
                .max(widest_cell)
                .min(content_w * SHORT_COLUMN_MAX)
                + 2.0 * PAD_PT
        } else {
            widest_head + 2.0 * PAD_PT
        };
    }

    let total: f64 = widths.iter().sum();
    if total >= content_w {
        return widths.map(|w| w * content_w / total);
    }

    let weight = |i: usize| match (used[i], i) {
        (false, _) => 0.0,
        (true, DESCRIPTION_COLUMN) => DESCRIPTION_WEIGHT,
        (true, _) => TEXT_WEIGHT,
    };
    let weights: f64 = (FIRST_TEXT_COLUMN..COLUMNS).map(weight).sum();
    if weights == 0.0 {
        return widths;
    }

    let free = content_w - total;
    for (i, width) in widths.iter_mut().enumerate().skip(FIRST_TEXT_COLUMN) {
        *width += free * weight(i) / weights;
    }

    widths
}

fn widest_line(text: &str) -> f64 {
    text.lines()
        .map(|l| text_width_pt(l, CELL_PT, Weight::Regular))
        .fold(0.0, f64::max)
}

/// Greedy word wrap to `max_w`; words wider than the column break by letter, the leading
/// spaces of a paragraph stay on its first line. Cut at `MAX_CELL_LINES` with an ellipsis.
pub(crate) fn cell_lines(text: &str, max_w: f64, weight: Weight) -> Vec<String> {
    let fits = |t: &str| text_width_pt(t, CELL_PT, weight) <= max_w + FIT_SLACK_PT;
    let mut lines = Vec::new();

    if text.trim().is_empty() {
        return lines;
    }

    for paragraph in text.lines() {
        // Leading spaces indent the first line: `  HAUS – KÜCHE` under its group.
        let indent = &paragraph[..paragraph.len() - paragraph.trim_start_matches(' ').len()];
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            for piece in pieces(word, max_w, weight) {
                let joined = if line.is_empty() {
                    format!("{indent}{piece}")
                } else {
                    format!("{line} {piece}")
                };
                // The first piece stays on its line, indent and all.
                if fits(&joined) || line.is_empty() {
                    line = joined;
                    continue;
                }
                lines.push(std::mem::replace(&mut line, piece));
            }
        }
        lines.push(line);
    }

    if lines.len() > MAX_CELL_LINES {
        lines.truncate(MAX_CELL_LINES);
        if let Some(last) = lines.last_mut() {
            ellipsise(last, max_w, weight);
        }
    }

    lines
}

/// The word, or chunks of it that each fit `max_w` (at least one letter each).
fn pieces(word: &str, max_w: f64, weight: Weight) -> Vec<String> {
    if text_width_pt(word, CELL_PT, weight) <= max_w + FIT_SLACK_PT {
        return vec![word.to_owned()];
    }

    let mut out = Vec::new();
    let mut chunk = String::new();
    for c in word.chars() {
        chunk.push(c);
        if chunk.chars().count() > 1 && text_width_pt(&chunk, CELL_PT, weight) > max_w {
            chunk.pop();
            out.push(std::mem::take(&mut chunk));
            chunk.push(c);
        }
    }
    out.push(chunk);

    out
}

/// Ends the line with "…", dropping letters until it fits.
fn ellipsise(line: &mut String, max_w: f64, weight: Weight) {
    line.push(ELLIPSIS);
    while line.chars().count() > 1 && text_width_pt(line, CELL_PT, weight) > max_w {
        line.pop();
        line.pop();
        line.push(ELLIPSIS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NARROW_PT: f64 = 60.0;

    /// A short column is as wide as its widest cell: "12.1" stays on one line.
    #[test]
    fn short_cells_fit_their_column() {
        let head: [String; COLUMNS] = std::array::from_fn(|_| String::new());
        let numbers = ["12.1", "12.2", "12.3"];
        let rows: Vec<[String; COLUMNS]> = numbers
            .iter()
            .map(|n| std::array::from_fn(|i| if i == 0 { n.to_string() } else { String::new() }))
            .collect();

        let widths = column_widths(&head, &rows, 700.0, ImageColumn::Left);
        for row in &rows {
            let lines = wrapped(row, &widths, Weight::Regular);
            assert_eq!(lines[0], [row[0].clone()]);
        }
    }

    #[test]
    fn words_wrap_at_the_width() {
        let lines = cell_lines("Elisabeth tritt an den Tisch", NARROW_PT, Weight::Regular);

        assert!(lines.len() > 1);
        for line in &lines {
            assert!(
                text_width_pt(line, CELL_PT, Weight::Regular) <= NARROW_PT,
                "{line}"
            );
        }
        assert_eq!(lines.join(" "), "Elisabeth tritt an den Tisch");
    }

    #[test]
    fn a_long_word_breaks_by_letter() {
        let word = "Donaudampfschifffahrtsgesellschaft";
        let lines = cell_lines(word, NARROW_PT, Weight::Regular);

        assert!(lines.len() > 1);
        assert_eq!(lines.concat(), word);
        for line in &lines {
            assert!(
                text_width_pt(line, CELL_PT, Weight::Regular) <= NARROW_PT,
                "{line}"
            );
        }
    }

    #[test]
    fn line_breaks_stay_and_long_text_is_cut() {
        assert_eq!(
            cell_lines("eins\nzwei", NARROW_PT, Weight::Regular),
            ["eins", "zwei"]
        );

        let lines = cell_lines(&"wort ".repeat(500), NARROW_PT, Weight::Regular);
        assert_eq!(lines.len(), MAX_CELL_LINES);
        assert!(lines[MAX_CELL_LINES - 1].ends_with(ELLIPSIS));
    }

    #[test]
    fn an_empty_cell_has_no_lines() {
        assert!(cell_lines("  ", NARROW_PT, Weight::Regular).is_empty());
    }

    #[test]
    fn the_indent_of_a_cell_stays_on_its_first_line() {
        let wide = 500.0;

        assert_eq!(
            cell_lines("  HAUS – KÜCHE", wide, Weight::Regular),
            ["  HAUS – KÜCHE"]
        );
    }
}
