//! The sheets of a `DayGrid` (N-24, N-25): the days that do not fit the width go on further
//! sheets, the names again on each; the sums stand once, after the last day.
//!
//! ```text
//! sheet 1                          sheet 2
//! Name │ Tag 1 … Tag 14            Name │ Tag 15 … Tag 20 │ Arbeitstage …
//! Anna │ SW    … H                 Anna │ W      … WF     │ 9
//! ```

use std::ops::Range;

use crate::canvas::{Fill, Geom, Prim, Rect, Sheet, Weight};
use crate::metrics::text_width_pt;
use crate::palette::Palette;
use crate::report::DayGrid;
use crate::report_sheets::{writer, Orientation};
use crate::sheet_writer::{row_height, wrapped, SheetWriter};
use crate::table::{cell_lines, CELL_PT, LINE_PT, PAD_PT, ROW_RULE_PT};

/// The widest a name column may be, as a share of the sheet; longer text wraps.
const LEAD_MAX_SHARE: f64 = 0.2;
/// How much of its colour the grey of a shaded cell keeps over the paper.
const SHADE_STRENGTH: f64 = 0.35;
const SHADE_CLASS: &str = "shade";

/// A sheet's columns: which days, and whether the sums follow them.
#[derive(Debug, PartialEq, Eq)]
struct Part {
    days: Range<usize>,
    tail: bool,
}

pub(crate) fn sheets(grid: &DayGrid, pal: &Palette) -> Vec<Sheet> {
    let mut out = writer(pal, Orientation::Landscape, &grid.table.title);
    let widths = widths(grid, out.content_w());
    let days_end = grid.table.head.len() - grid.tail;
    let lead_w: f64 = widths[..grid.lead].iter().sum();
    let tail_w: f64 = widths[days_end..].iter().sum();
    let parts = parts(
        &widths[grid.lead..days_end],
        tail_w,
        out.content_w() - lead_w,
    );

    for (i, part) in parts.iter().enumerate() {
        match i {
            0 => out.begin(),
            _ => out.next_sheet(),
        }
        let days = part.days.start + grid.lead..part.days.end + grid.lead;
        let mut columns: Vec<usize> = (0..grid.lead).chain(days).collect();
        if part.tail {
            columns.extend(days_end..grid.table.head.len());
        }
        table(&mut out, grid, &columns, &widths);
    }

    out.finish()
}

/// The rows of the grid's `columns`, over as many sheets as they need.
fn table(out: &mut SheetWriter, grid: &DayGrid, columns: &[usize], widths: &[f64]) {
    let pick =
        |row: &[String]| -> Vec<String> { columns.iter().map(|c| row[*c].clone()).collect() };
    let widths: Vec<f64> = columns.iter().map(|c| widths[*c]).collect();
    let head = wrapped(&pick(&grid.table.head), &widths, Weight::Bold);
    let muted = out.palette().muted;
    let grey = muted.faded(out.palette().paper, SHADE_STRENGTH);
    let bold_from = grid.table.rows.len().saturating_sub(grid.foot);

    legend(out, &grid.legend);
    out.table_head(&head, &widths);
    for (i, row) in grid.table.rows.iter().enumerate() {
        let weight = match i >= bold_from {
            true => Weight::Bold,
            false => Weight::Regular,
        };
        let lines = wrapped(&pick(row), &widths, weight);
        let height = row_height(&lines);
        if !out.fits(height) && out.rows() > 0 {
            out.next_sheet();
            legend(out, &grid.legend);
            out.table_head(&head, &widths);
        }

        let mut x = out.margin();
        for (column, width) in columns.iter().zip(&widths) {
            if grid.shaded.contains(&(i, *column)) {
                out.push(Prim::Shape {
                    class: SHADE_CLASS.into(),
                    geom: Geom::Rect(Rect {
                        x,
                        y: out.y(),
                        w: *width,
                        h: height,
                    }),
                    fill: Some(Fill {
                        rgb: grey,
                        opacity: 1.0,
                    }),
                    stroke: None,
                });
            }
            x += width;
        }
        out.row(&lines, &widths, weight, ROW_RULE_PT, muted);
    }
}

fn legend(out: &mut SheetWriter, text: &str) {
    if text.is_empty() {
        return;
    }

    for line in cell_lines(text, out.content_w(), Weight::Regular) {
        out.text(
            out.margin(),
            out.y() + CELL_PT,
            CELL_PT,
            Weight::Regular,
            &line,
        );
        out.advance(LINE_PT);
    }
    out.advance(LINE_PT);
}

/// The width of every column: a name as wide as its text up to `LEAD_MAX_SHARE`, all days
/// alike as wide as the widest of them, a sum as its widest word or value.
fn widths(grid: &DayGrid, content_w: f64) -> Vec<f64> {
    let table = &grid.table;
    let days_end = table.head.len() - grid.tail;
    let cells = |c: usize| table.rows.iter().map(move |r| r[c].as_str());
    let widest = |texts: &[&str], weight| {
        texts
            .iter()
            .flat_map(|t| t.lines())
            .map(|l| text_width_pt(l, CELL_PT, weight))
            .fold(0.0, f64::max)
    };
    let of_column = |c: usize| {
        // A head of the names and sums breaks between words, a day's only where it says so.
        let head: Vec<&str> = match c < grid.lead || c >= days_end {
            true => table.head[c].split_whitespace().collect(),
            false => vec![&table.head[c]],
        };
        let cells: Vec<&str> = cells(c).collect();
        let weight = match grid.foot {
            0 => Weight::Regular,
            _ => Weight::Bold,
        };

        widest(&head, Weight::Bold).max(widest(&cells, weight)) + 2.0 * PAD_PT
    };

    let mut widths: Vec<f64> = (0..table.head.len()).map(of_column).collect();
    let day = widths[grid.lead..days_end]
        .iter()
        .copied()
        .fold(0.0, f64::max);
    widths[grid.lead..days_end].fill(day);
    for width in &mut widths[..grid.lead] {
        *width = width.min(content_w * LEAD_MAX_SHARE);
    }

    widths
}

/// The days (their widths) over sheets with `room` beside the names; the sums (`tail_w` wide,
/// 0 for none) follow the last day, on a sheet of their own if they no longer fit.
fn parts(days: &[f64], tail_w: f64, room: f64) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut start = 0;

    loop {
        let rest: f64 = days[start..].iter().sum();
        if rest + tail_w <= room {
            parts.push(Part {
                days: start..days.len(),
                tail: true,
            });
            return parts;
        }

        let mut used = 0.0;
        let fit = days[start..]
            .iter()
            .take_while(|w| {
                used += **w;
                used <= room
            })
            .count();
        // A day wider than the sheet still moves on; sums wider than it stand alone.
        let end = (start + fit.max(1)).min(days.len());
        if start == end {
            parts.push(Part {
                days: start..end,
                tail: true,
            });
            return parts;
        }

        parts.push(Part {
            days: start..end,
            tail: false,
        });
        start = end;
        if start == days.len() && tail_w == 0.0 {
            return parts;
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::palette::palette;
    use crate::report::ReportTable;
    use crate::Theme;

    fn part(days: Range<usize>, tail: bool) -> Part {
        Part { days, tail }
    }

    #[test]
    fn days_split_and_sums_follow_the_last() {
        let ten = [10.0; 10];

        assert_eq!(parts(&ten, 20.0, 200.0), [part(0..10, true)]);
        assert_eq!(
            parts(&ten, 20.0, 40.0),
            [part(0..4, false), part(4..8, false), part(8..10, true)]
        );
        // The days fit, the sums no longer.
        assert_eq!(
            parts(&ten, 20.0, 100.0),
            [part(0..10, false), part(10..10, true)]
        );
        assert_eq!(parts(&ten, 0.0, 100.0), [part(0..10, true)]);
        assert_eq!(parts(&[], 20.0, 100.0), [part(0..0, true)]);
    }

    fn texts(sheet: &Sheet) -> Vec<&str> {
        sheet
            .prims
            .iter()
            .filter_map(|p| match p {
                Prim::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// Sixty days: several sheets, each with the name, every day once, the sum once, grey
    /// behind the blocked cell, and nothing right of the margin.
    #[test]
    fn sheets_repeat_the_names() {
        let days: Vec<String> = (1..=60).map(|n| format!("Tag {n}\n15.03.")).collect();
        let mut head = vec!["Rolle".to_owned()];
        head.extend(days);
        head.push("Arbeitstage".to_owned());
        let mut row = vec!["ANNA".to_owned()];
        row.extend((1..=60).map(|_| "SWF ×".to_owned()));
        row.push("60".to_owned());
        let grid = DayGrid {
            table: ReportTable {
                title: "Day out of Days".into(),
                head,
                rows: vec![row],
            },
            lead: 1,
            tail: 1,
            shaded: vec![(0, 60)],
            legend: "H: Halten".into(),
            foot: 0,
        };
        let pal = palette(Theme::Light).unwrap();

        let sheets = sheets(&grid, pal);

        assert!(sheets.len() > 1, "{}", sheets.len());
        let all: Vec<&str> = sheets.iter().flat_map(texts).collect();
        let count = |t: &str| all.iter().filter(|x| **x == t).count();
        assert_eq!(count("ANNA"), sheets.len());
        assert_eq!(count("H: Halten"), sheets.len());
        assert_eq!(count("SWF ×"), 60);
        assert_eq!(count("Arbeitstage"), 1);
        assert_eq!((count("Tag 1"), count("Tag 60")), (1, 1));
        let shades = sheets
            .iter()
            .flat_map(|s| &s.prims)
            .filter(|p| matches!(p, Prim::Shape { class, .. } if class == SHADE_CLASS))
            .count();
        assert_eq!(shades, 1);
        for sheet in &sheets {
            for prim in &sheet.prims {
                let Prim::Text {
                    at,
                    size_pt,
                    weight,
                    text,
                    ..
                } = prim
                else {
                    continue;
                };
                let end = at.0 + text_width_pt(text, *size_pt, *weight);
                assert!(end <= sheet.width_pt, "{text:?} ends at {end}");
            }
        }
    }
}
