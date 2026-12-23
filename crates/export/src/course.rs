//! The figures over the running time (K-76) as PDF: a row per figure, the book from left to
//! right by the length of its scenes, the head and legend on every sheet. `services/` works
//! out every text and which figure is in which scene.
//!
//! ```text
//! Figuren im Verlauf
//! ██ mit Rede  ▁▁ ohne Rede
//!           1      2          3    4          Szenen   Längste Pause
//! ANNA      ██████            ████            2        1 3/8
//! BOB       ▁▁▁▁▁▁ ██████████                 2        –
//! ```

use crate::canvas::{Fill, Geom, Prim, Rect, Sheet, Weight};
use crate::error::ExportError;
use crate::metrics::text_width_pt;
use crate::palette::{palette, Palette, Rgb, Theme};
use crate::report::write_sheets;
use crate::report_sheets::{writer, Orientation};
use crate::sheet_writer::SheetWriter;
use crate::table::{cell_lines, CELL_PT, LINE_PT, PAD_PT, ROW_RULE_PT};

const ROW_PT: f64 = 14.0;
/// The block of a scene with speech; without speech it is a low bar at the bottom of it, so
/// the two differ without colour.
const SPEECH_PT: f64 = 9.0;
const SILENT_PT: f64 = 2.5;
/// Between two blocks, taken off a block that is wide enough.
const GAP_BLOCK_PT: f64 = 0.6;
const NAME_MAX_PT: f64 = 130.0;
const COUNT_PT: f64 = 50.0;
const PAUSE_PT: f64 = 76.0;
const KEY_PT: f64 = 14.0;

/// Whether a figure has a reply in a scene or is only there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Speaks,
    Silent,
}

/// The words of the sheet and what it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Course {
    pub title: String,
    pub speaks: String,
    pub silent: String,
    /// The heads of the two columns right of the rows.
    pub count_head: String,
    pub pause_head: String,
    /// Every scene of the book in order: its number and its length in eighths of a page.
    pub scenes: Vec<(String, usize)>,
    pub rows: Vec<CourseLine>,
}

/// One figure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseLine {
    pub name: String,
    /// The scenes it is in, as places in `Course::scenes`.
    pub marks: Vec<(usize, Cue)>,
    pub count: String,
    pub pause: String,
}

/// The course as PDF 1.4 on A4 landscape, more sheets for more figures. No row or no scene is
/// `ExportError::EmptyPlan`.
pub fn course_pdf(course: &Course, theme: Theme) -> Result<Vec<u8>, ExportError> {
    if course.rows.is_empty() || course.scenes.is_empty() {
        return Err(ExportError::EmptyPlan);
    }
    let pal = palette(theme)?;

    write_sheets(sheets(course, pal), theme)
}

/// Where the columns stand on the sheet.
struct Columns {
    name_x: f64,
    chart_x: f64,
    chart_w: f64,
    count_x: f64,
    pause_x: f64,
    /// Left edge and width of every scene, relative to `chart_x`.
    spans: Vec<(f64, f64)>,
}

impl Columns {
    fn of(course: &Course, margin: f64, content_w: f64) -> Self {
        let widest = course
            .rows
            .iter()
            .map(|r| text_width_pt(&r.name, CELL_PT, Weight::Regular))
            .fold(0.0, f64::max);
        let name_w = (widest + 2.0 * PAD_PT).min(NAME_MAX_PT);
        let chart_w = content_w - name_w - COUNT_PT - PAUSE_PT;
        let total: usize = course.scenes.iter().map(|s| s.1.max(1)).sum();
        let per_eighth = chart_w / total.max(1) as f64;

        let mut before = 0;
        let spans = course
            .scenes
            .iter()
            .map(|(_, eighths)| {
                let x = before as f64 * per_eighth;
                before += (*eighths).max(1);

                (x, (*eighths).max(1) as f64 * per_eighth)
            })
            .collect();

        Self {
            name_x: margin,
            chart_x: margin + name_w,
            chart_w,
            count_x: margin + name_w + chart_w + PAD_PT,
            pause_x: margin + name_w + chart_w + COUNT_PT,
            spans,
        }
    }
}

fn sheets(course: &Course, pal: &Palette) -> Vec<Sheet> {
    let mut out = writer(pal, Orientation::Landscape, &course.title);
    let columns = Columns::of(course, out.margin(), out.content_w());
    out.begin();
    head(&mut out, course, &columns);

    for line in &course.rows {
        if !out.fits(ROW_PT) && out.rows() > 0 {
            out.next_sheet();
            head(&mut out, course, &columns);
        }
        row(&mut out, line, &columns);
    }

    out.finish()
}

/// The legend, then the scene numbers over the chart and the heads of the columns.
fn head(out: &mut SheetWriter, course: &Course, columns: &Columns) {
    let ink = out.palette().foreground;
    let quiet = out.palette().muted;
    let mut x = columns.name_x;
    let top = out.y();
    for (cue, word) in [(Cue::Speaks, &course.speaks), (Cue::Silent, &course.silent)] {
        block(out, (x, KEY_PT), top, cue, (ink, quiet));
        out.text(
            x + KEY_PT + PAD_PT,
            top + CELL_PT,
            CELL_PT,
            Weight::Regular,
            word,
        );
        x += KEY_PT + 4.0 * PAD_PT + text_width_pt(word, CELL_PT, Weight::Regular);
    }
    out.advance(2.0 * LINE_PT);

    // A number that would run into the one before it is left out.
    let base = out.y() + CELL_PT;
    let mut free = columns.chart_x;
    for ((number, _), (at, _)) in course.scenes.iter().zip(&columns.spans) {
        let x = columns.chart_x + at;
        let end = x + text_width_pt(number, CELL_PT, Weight::Regular);
        if x < free || end > columns.chart_x + columns.chart_w {
            continue;
        }
        out.text(x, base, CELL_PT, Weight::Regular, number);
        free = end + PAD_PT;
    }

    // A long head takes two lines.
    let mut lines = 1;
    for (x, width, text) in [
        (columns.count_x, COUNT_PT, &course.count_head),
        (columns.pause_x, PAUSE_PT, &course.pause_head),
    ] {
        let wrapped = cell_lines(text, width - PAD_PT, Weight::Bold);
        for (k, part) in wrapped.iter().enumerate() {
            out.text(x, base + k as f64 * LINE_PT, CELL_PT, Weight::Bold, part);
        }
        lines = lines.max(wrapped.len());
    }
    out.advance(lines as f64 * LINE_PT);
    out.rule(ROW_RULE_PT, ink);
    out.reset_rows();
}

fn row(out: &mut SheetWriter, line: &CourseLine, columns: &Columns) {
    let ink = out.palette().foreground;
    let quiet = out.palette().muted;
    let top = out.y() + (ROW_PT - SPEECH_PT) / 2.0;
    let base = top + CELL_PT;
    let name = cell_lines(
        &line.name,
        columns.chart_x - columns.name_x,
        Weight::Regular,
    );
    if let Some(first) = name.first() {
        out.text(columns.name_x, base, CELL_PT, Weight::Regular, first);
    }

    for (scene, cue) in &line.marks {
        let Some((at, width)) = columns.spans.get(*scene) else {
            continue;
        };
        let width = (width - GAP_BLOCK_PT).max(width / 2.0);
        block(out, (columns.chart_x + at, width), top, *cue, (ink, quiet));
    }

    out.text(columns.count_x, base, CELL_PT, Weight::Regular, &line.count);
    out.text(columns.pause_x, base, CELL_PT, Weight::Regular, &line.pause);
    out.advance(ROW_PT);
    out.rule(ROW_RULE_PT / 2.0, quiet);
    out.count_row();
}

/// The block of one scene from `x`, `width` wide, in a row whose full block starts at `top`.
fn block(
    out: &mut SheetWriter,
    (x, width): (f64, f64),
    top: f64,
    cue: Cue,
    (ink, quiet): (Rgb, Rgb),
) {
    let (y, h, rgb) = match cue {
        Cue::Speaks => (top, SPEECH_PT, ink),
        Cue::Silent => (top + SPEECH_PT - SILENT_PT, SILENT_PT, quiet),
    };

    out.push(Prim::Shape {
        class: "scene".into(),
        geom: Geom::Rect(Rect { x, y, w: width, h }),
        fill: Some(Fill { rgb, opacity: 1.0 }),
        stroke: None,
    });
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// `rows` figures, each in every one of `scenes` scenes, by turns speaking and silent.
    fn course(scenes: usize, rows: usize) -> Course {
        let marks: Vec<(usize, Cue)> = (0..scenes)
            .map(|i| (i, [Cue::Speaks, Cue::Silent][i % 2]))
            .collect();

        Course {
            title: "Figuren im Verlauf".into(),
            speaks: "mit Rede".into(),
            silent: "ohne Rede".into(),
            count_head: "Szenen".into(),
            pause_head: "Längste Pause".into(),
            scenes: (0..scenes).map(|i| ((i + 1).to_string(), 8)).collect(),
            rows: (0..rows)
                .map(|i| CourseLine {
                    name: format!("FIGUR {i}"),
                    marks: marks.clone(),
                    count: scenes.to_string(),
                    pause: "–".into(),
                })
                .collect(),
        }
    }

    fn blocks(sheet: &Sheet) -> Vec<Rect> {
        sheet
            .prims
            .iter()
            .filter_map(|p| match p {
                Prim::Shape {
                    class,
                    geom: Geom::Rect(r),
                    ..
                } if class == "scene" => Some(*r),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn silent_and_speaking_differ_in_height() {
        let pal = palette(Theme::Light).unwrap();

        let sheets = sheets(&course(2, 1), pal);

        // Two keys of the legend, then the two blocks of the row.
        let heights: Vec<f64> = blocks(&sheets[0]).iter().map(|r| r.h).collect();
        assert_eq!(heights, [SPEECH_PT, SILENT_PT, SPEECH_PT, SILENT_PT]);
    }

    #[test]
    fn many_figures_take_more_sheets_each_with_the_head_and_inside_the_margins() {
        let pal = palette(Theme::Light).unwrap();

        let sheets = sheets(&course(300, 60), pal);

        assert!(sheets.len() > 1);
        for sheet in &sheets {
            let texts = sheet.prims.iter().filter_map(|p| match p {
                Prim::Text { text, .. } => Some(text.as_str()),
                _ => None,
            });
            assert!(texts.clone().any(|t| t == "ohne Rede"));
            assert!(blocks(sheet)
                .iter()
                .all(|r| r.x + r.w <= sheet.width_pt && r.y + r.h <= sheet.height_pt));
        }
        let all: usize = sheets.iter().map(|s| blocks(s).len()).sum();
        assert_eq!(all, 300 * 60 + 2 * sheets.len());
    }

    #[test]
    fn nothing_to_show_is_no_file() {
        let none = course(0, 0);

        assert!(course_pdf(&none, Theme::Light).is_err());
    }
}
