//! Saved views, export formats and the choices of the dialogs.

use serde::Serialize;

use klappe_export::ReportTable;
use klappe_model::FormatCheck;
use klappe_script::TextKind;

use super::sort_key::column_keys;
use crate::{Report, ScriptFormat};

/// One saved view of the View menu and the palette (LH-119).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ViewRow {
    pub id: String,
    pub name: String,
}

/// One export format: `id` is `pdf`; `paper` says it asks for a sheet, `video` for frame rate,
/// size and time range; `extension` is that of the file written, `None` for a folder.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ExportRow {
    pub id: &'static str,
    pub paper: bool,
    pub video: bool,
    pub extension: Option<&'static str>,
}

/// One file format of the screenplay: `id` is `fadeIn` (the catalogue's `script.<id>`),
/// `extension` that of the file written.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScriptFormatRow {
    pub id: &'static str,
    pub extension: &'static str,
}

impl ScriptFormatRow {
    /// Every format, in the order the menu offers them. It does not depend on a project.
    pub fn all() -> Vec<ScriptFormatRow> {
        ScriptFormat::ALL
            .map(|f| ScriptFormatRow {
                id: f.name(),
                extension: f.extension(),
            })
            .into()
    }
}

/// A placeholder of the head and foot of the screenplay PDF (K-38): `name` is the word the
/// file keeps (`page`, also the end of `pageLines.menu.<name>`), `token` what a surface
/// inserts (`{seite}`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceholderRow {
    pub name: &'static str,
    pub token: String,
}

/// One format check of the project dialog (K-23): `name` is `edge_space` as in `projekt.toml`
/// (and the key of `Overview.format_checks`), `key` the catalogue key (`project.check.<key>`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FormatCheckRow {
    pub name: &'static str,
    pub key: &'static str,
}

impl FormatCheckRow {
    /// Every check, in the order the dialog offers them. It does not depend on a project.
    pub fn all() -> Vec<FormatCheckRow> {
        FormatCheck::ALL
            .map(|c| FormatCheckRow {
                name: c.name(),
                key: c.key(),
            })
            .into()
    }
}

/// One kind of line the search can be limited to (K-81): `name` is `heading`, `key` the
/// catalogue key of its name (`search.kind.<name>`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KindRow {
    pub name: &'static str,
    pub key: String,
}

impl KindRow {
    /// Every kind, in the order the search offers them. It does not depend on a project.
    pub fn all() -> Vec<KindRow> {
        TextKind::SEARCHABLE
            .map(|k| KindRow {
                name: k.name(),
                key: format!("search.kind.{}", k.name()),
            })
            .into()
    }
}

/// One report of the menu: `id` is `szenen`, `key` the catalogue key of its name.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReportRow {
    pub id: &'static str,
    pub key: String,
}

impl ReportRow {
    /// Every report, in the order the menu offers them. It does not depend on a project.
    pub fn all() -> Vec<ReportRow> {
        Report::ALL
            .map(|r| ReportRow {
                id: r.name(),
                key: format!("report.{}", r.name()),
            })
            .into()
    }
}

/// A table of a report as the file holds it: its title, the head row and the rows, every
/// cell as text; and what a surface needs to sort it and to jump from a row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportTableView {
    pub title: String,
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// The id of the scene each row belongs to; empty for a row without one.
    pub scenes: Vec<String>,
    /// What each cell is sorted by (`keys[row][column]`): plain text, compared as it is.
    pub keys: Vec<Vec<String>>,
    /// Cells shown on grey, as (row, column): blocked days of a report by day.
    pub shaded: Vec<(usize, usize)>,
    /// Rows at the end that stay there, neither sorted nor filtered away: a sum.
    pub foot: usize,
}

impl ReportTableView {
    /// `table` with the scene of each row (`scenes`, one per row).
    pub fn new(table: ReportTable, mut scenes: Vec<String>) -> Self {
        scenes.resize(table.rows.len(), String::new());

        let columns: Vec<Vec<String>> = (0..table.head.len())
            .map(|c| {
                let cells: Vec<&str> = table
                    .rows
                    .iter()
                    .map(|r| r.get(c).map_or("", String::as_str))
                    .collect();

                column_keys(&cells)
            })
            .collect();
        let keys = (0..table.rows.len())
            .map(|r| columns.iter().map(|column| column[r].clone()).collect())
            .collect();

        Self {
            title: table.title,
            head: table.head,
            rows: table.rows,
            scenes,
            keys,
            shaded: Vec::new(),
            foot: 0,
        }
    }

    /// Sorts `column` by the place of each row's day in the plan (`places`, one per row), not by
    /// the text of its date.
    pub(crate) fn sort_by_places(&mut self, column: usize, places: &[usize]) {
        let cells: Vec<String> = places.iter().map(ToString::to_string).collect();
        let cells: Vec<&str> = cells.iter().map(String::as_str).collect();
        for (keys, key) in self.keys.iter_mut().zip(column_keys(&cells)) {
            keys[column] = key;
        }
    }
}

/// The figures over the running time (K-76).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FigureCourse {
    /// Every scene of the book in order.
    pub scenes: Vec<CourseScene>,
    /// Every figure that is in a scene, in the order asked for.
    pub rows: Vec<CourseRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CourseScene {
    pub id: String,
    /// As printed.
    pub number: String,
    pub heading: String,
    pub eighths: usize,
    /// The length in pages, as `1 3/8`.
    pub length: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CourseRow {
    pub id: String,
    pub name: String,
    /// The scenes the figure is in, in book order.
    pub marks: Vec<CourseMark>,
    /// The longest stretch without the figure between two of its scenes, in pages; `–` for
    /// none.
    pub pause: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CourseMark {
    /// The place of the scene in `FigureCourse::scenes`.
    pub scene: usize,
    /// Whether the figure has a reply there.
    pub speaks: bool,
}

/// Where a camera's body stands on the plan at the playhead, in metres (LH-113).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CameraSpot {
    pub id: String,
    pub x_m: f64,
    pub y_m: f64,
    /// Where the camera looks: 0° right, clockwise; the picture lies on the other side.
    pub facing_deg: f64,
    /// Width to height of the camera's frame, for the picture beside it.
    pub aspect: f64,
    pub label: String,
    /// How far the body reaches from `x_m`, `y_m`, in metres; the picture keeps clear of it.
    pub reach_m: f64,
    /// The camera's colour role (`FigureColor::name`), for the picture's frame.
    pub color: String,
    /// Number of the camera's shot now, else the selected shot if it is this camera's; empty
    /// for none (D-59).
    pub shot: String,
}

/// One paper size of the export dialog: `id` is `a4`, `label` what the dialog shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PaperRow {
    pub id: &'static str,
    pub label: &'static str,
}

/// What the video export offers and what it starts from (LH-84).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VideoChoices {
    /// The frame rates, in frames per second.
    pub rates: Vec<u32>,
    /// The sizes, smallest first.
    pub sizes: Vec<VideoSizeRow>,
    /// The kinds of time range, as `whole`; the surface names them (`export.range.<name>`).
    pub ranges: Vec<&'static str>,
    /// What the dialog starts from: a rate, a size id and a kind of range.
    pub fps: u32,
    pub size: &'static str,
    pub range: &'static str,
}

/// One size of the video export: `id` is `1080p`, `label` what the dialog shows (`1920 × 1080`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VideoSizeRow {
    pub id: &'static str,
    pub label: String,
}
