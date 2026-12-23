//! A screenplay as PDF: pages of text positioned in columns and rows, in Courier. The caller
//! has laid the text out; this only sets it on paper, so export knows nothing of Fountain.
//! Where each text stands (`sheet_pages`) is apart from the PDF, so a surface can show the pages
//! as they print (D-15).
//!
//! ```text
//! title page (optional)   then per page:  head    left · · · centre · · · right
//!                                         row 0   column 0 ………………… column 59
//!                                         foot    left · · · centre · · · right
//!
//! ScriptSheet ─► sheet_pages (texts in points) ─┬─► PDF
//!                                                └─► the editor's print view
//! ```
//!
//! One column is 1/10 inch (7.2 pt, Courier 12 pt), one row 1/6 inch (12 pt).

mod highlight;
mod strip;

use std::fmt::Write;

use klappe_model::{Paper, RevisionColor};

use crate::canvas::num;
use crate::layout::{paper_mm, PT_PER_MM};
use crate::page_lines::PageLine;
use crate::pdf::{pdf_string, write_text, Bookmark, DocInfo, TextPage};
use crate::watermark::Watermark;
use crate::winansi::printed;

pub use highlight::PlacedBox;

const COLUMN_PT: f64 = 7.2;
pub(crate) const ROW_PT: f64 = 12.0;
/// The size of the type, in points.
pub const FONT_PT: f64 = 12.0;
/// Left edge of the text: 1.5 inches.
const LEFT_PT: f64 = 108.0;
/// Top of the first row: 1 inch.
pub(crate) const TOP_PT: f64 = 72.0;
/// The foot of the text: this many points above the bottom edge.
pub(crate) const BOTTOM_PT: f64 = 60.0;
/// Baseline of the head of a page: half an inch down.
const HEADER_BASELINE_PT: f64 = 46.0;
/// Baseline of the foot of a page, this far above the bottom edge: half an inch, below the
/// last row of text.
const FOOT_BASELINE_PT: f64 = 36.0;
/// Distance of the baseline from the top of its row.
pub const ASCENT_PT: f64 = 10.0;
/// Where the title starts on the title page: a third down.
const TITLE_AT: f64 = 1.0 / 3.0;
/// Rows between the parts of the title page, and below the title.
const TITLE_GAP_ROWS: usize = 2;
/// The foot of the title page: this many points above the bottom edge.
const FOOT_PT: f64 = 72.0;
/// A scene number stands this many columns away from the text.
const NUMBER_GAP_COLUMNS: usize = 1;
/// The revision mark ends this far (10 mm) from the paper's right edge, where a printer
/// still reaches.
const REVISION_MARK_EDGE_PT: f64 = 10.0 * PT_PER_MM;
/// An underline is this thick and this far below the baseline, in points.
const UNDERLINE_PT: f64 = 0.6;
const UNDERLINE_DROP_PT: f64 = 1.5;

/// Whether a line is new or changed in the revision (DB-41): it gets the revision's mark in the
/// right margin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Revised {
    #[default]
    No,
    Marked(&'static str),
}

/// The Courier of a text: the four standard faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Face {
    #[default]
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

impl Face {
    pub fn is_bold(self) -> bool {
        matches!(self, Face::Bold | Face::BoldItalic)
    }

    pub fn is_italic(self) -> bool {
        matches!(self, Face::Italic | Face::BoldItalic)
    }
}

/// Whether a text has a line under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Underline {
    #[default]
    No,
    Yes,
}

/// The characters `start..end` of a line (not bytes) in one face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptRun {
    pub start: usize,
    pub end: usize,
    pub face: Face,
    pub underline: Underline,
}

/// A section of the script (`# Act one`): not printed, a bookmark in the PDF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptSection {
    /// The number of `#`, from 1.
    pub depth: usize,
    pub title: String,
}

/// Whether a line with a scene number gets a bookmark in the PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bookmarked {
    #[default]
    Yes,
    /// It repeats the number: the scene started on an earlier page (K-40).
    No,
}

/// Text at a column and row of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptLine {
    /// From 0 below the top margin.
    pub row: usize,
    /// From 0 at the left edge of the text.
    pub col: usize,
    pub text: String,
    /// The face of the whole text, where `runs` is empty.
    pub face: Face,
    /// Sections of the text in a face of their own, ascending; text between them has `face`.
    pub runs: Vec<ScriptRun>,
    /// The number of the line's scene, on its heading and on `CONTINUED:`: printed at both
    /// sides if asked for.
    pub scene_number: Option<String>,
    /// The sections that stand above the scene this heading starts, outermost first.
    pub sections: Vec<ScriptSection>,
    pub revised: Revised,
    /// The place of its speaker among the highlighted figures (K-15): picks the colour.
    pub highlight: Option<usize>,
    pub bookmarked: Bookmarked,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScriptPage {
    pub lines: Vec<ScriptLine>,
    /// The texts above and below the rows, e.g. the page number `2.` top right.
    pub head: PageLine,
    pub foot: PageLine,
    /// The revision the sheet belongs to (K-52): a strip down the right side and its name.
    pub strip: Option<SheetRevision>,
}

/// The revision of a sheet: the colour of its strip and the name beside it, `Blue 2`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetRevision {
    pub color: RevisionColor,
    pub name: String,
}

/// The title page, from the title page keys of the screenplay. Empty parts are left out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TitlePage {
    pub title: String,
    pub credit: String,
    pub author: String,
    pub source: String,
    pub draft_date: String,
    pub contact: String,
}

impl TitlePage {
    fn is_empty(&self) -> bool {
        *self == TitlePage::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SceneNumbers {
    #[default]
    Hidden,
    Shown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptSheet {
    pub paper: Paper,
    /// Columns of the text area; the right edge and the middle of the title page follow it.
    pub columns: usize,
    pub title_page: TitlePage,
    pub pages: Vec<ScriptPage>,
    pub scene_numbers: SceneNumbers,
    /// A line above the page number of every page but the title page, e.g. `Revision Blau`.
    pub revision: Option<String>,
    /// The bookmark of the title page, in the reader's language; none, no bookmark.
    pub title_page_mark: String,
    /// The sections after the last scene, at the end of the last page.
    pub closing_sections: Vec<ScriptSection>,
    /// The recipient's name, across every page (K-16).
    pub watermark: Option<String>,
}

/// A text on a page: `x_pt` from the left edge, its baseline `baseline_pt` below the top.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub x_pt: f64,
    pub baseline_pt: f64,
    pub face: Face,
    pub underline: Underline,
    pub text: String,
}

/// A page as it prints, upright, in points.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetPage {
    pub width_pt: f64,
    pub height_pt: f64,
    pub texts: Vec<Placed>,
    /// Under the texts.
    pub watermark: Option<Watermark>,
    /// Coloured fields under the texts (K-15).
    pub boxes: Vec<PlacedBox>,
}

/// The paper upright, in points.
pub(crate) fn size_pt(paper: Paper) -> (f64, f64) {
    let (width_mm, height_mm) = paper_mm(paper);

    (width_mm * PT_PER_MM, height_mm * PT_PER_MM)
}

/// The pages the PDF prints: the title page if it has a part, then the pages of text; at
/// least one page.
pub(crate) fn sheet_pages(sheet: &ScriptSheet) -> Vec<SheetPage> {
    let (width_pt, height_pt) = size_pt(sheet.paper);
    let name = sheet.watermark.as_deref().unwrap_or_default();
    let watermark = Watermark::across(name, width_pt, height_pt);
    let page = |texts, boxes| SheetPage {
        width_pt,
        height_pt,
        texts,
        boxes,
        watermark: watermark.clone(),
    };
    let mut pages = Vec::new();

    if !sheet.title_page.is_empty() {
        let texts = title_texts(&sheet.title_page, sheet.columns, height_pt);
        pages.push(page(texts, Vec::new()));
    }
    for one in &sheet.pages {
        let mut boxes = highlight::boxes(one);
        boxes.extend(strip::boxes(sheet, one));
        pages.push(page(page_texts(sheet, one), boxes));
    }
    if pages.is_empty() {
        pages.push(page(Vec::new(), Vec::new()));
    }

    pages
}

pub(crate) fn pdf(sheet: &ScriptSheet) -> Vec<u8> {
    let pages: Vec<TextPage> = sheet_pages(sheet)
        .into_iter()
        .map(|page| TextPage {
            width_pt: page.width_pt,
            height_pt: page.height_pt,
            content: content(&page).into_bytes(),
        })
        .collect();

    write_text(&pages, &bookmarks(sheet), &doc_info(sheet))
}

/// The program that made the PDF, in its document information.
const CREATOR: &str = "Klappe";

/// The document information: the title page's title and author, the draft date and the
/// revision as subject.
fn doc_info(sheet: &ScriptSheet) -> DocInfo {
    let set = |text: &str| Some(text.trim().to_owned()).filter(|t| !t.is_empty());
    let subject: Vec<&str> = [sheet.title_page.draft_date.as_str()]
        .into_iter()
        .chain(sheet.revision.as_deref())
        .filter(|t| !t.trim().is_empty())
        .collect();

    DocInfo {
        title: set(&sheet.title_page.title),
        author: set(&sheet.title_page.author),
        subject: set(&subject.join(", ")),
        creator: Some(CREATOR.to_owned()),
    }
}

/// One bookmark for the title page, then one per scene heading, at the heading's row. A
/// section is above the first scene after it, one level up from the scenes it holds.
///
/// ```text
/// # Act one          ─ Act one         (depth 0)
/// ## Part            │  ─ Part         (depth 1)
/// INT. HALL - DAY    │  │  ─ 1 INT…    (depth 2)
/// ```
fn bookmarks(sheet: &ScriptSheet) -> Vec<Bookmark> {
    let (_, height_pt) = size_pt(sheet.paper);
    let mut marks = Vec::new();
    let mut first = 0;
    // The depths (number of `#`) of the sections that hold what comes next.
    let mut open: Vec<usize> = Vec::new();

    if !sheet.title_page.is_empty() {
        first = 1;
        if !sheet.title_page_mark.is_empty() {
            marks.push(Bookmark {
                title: sheet.title_page_mark.clone(),
                depth: 0,
                page: 0,
                y_pt: height_pt,
            });
        }
    }

    for (i, page) in sheet.pages.iter().enumerate() {
        let starts = page
            .lines
            .iter()
            .filter(|l| l.bookmarked == Bookmarked::Yes);
        for line in starts.filter(|l| l.scene_number.is_some()) {
            let y_pt = height_pt - (TOP_PT + line.row as f64 * ROW_PT);
            for one in &line.sections {
                section_mark(&mut marks, &mut open, one, first + i, y_pt);
            }

            let title = match &line.scene_number {
                Some(number) => format!("{number} {}", line.text.trim()),
                None => line.text.trim().to_owned(),
            };
            marks.push(Bookmark {
                title,
                depth: open.len(),
                page: first + i,
                y_pt,
            });
        }
    }

    // No scene follows: the end of the last page.
    let last = sheet.pages.len().saturating_sub(1);
    let end_row = sheet
        .pages
        .last()
        .and_then(|p| p.lines.iter().map(|l| l.row + 1).max())
        .unwrap_or_default();
    for one in &sheet.closing_sections {
        let y_pt = height_pt - (TOP_PT + end_row as f64 * ROW_PT);
        section_mark(&mut marks, &mut open, one, first + last, y_pt);
    }

    marks
}

/// Adds the bookmark of a section below the open sections that are shallower, closing the rest.
fn section_mark(
    marks: &mut Vec<Bookmark>,
    open: &mut Vec<usize>,
    one: &ScriptSection,
    page: usize,
    y_pt: f64,
) {
    while open.last().is_some_and(|&d| d >= one.depth) {
        open.pop();
    }
    marks.push(Bookmark {
        title: one.title.clone(),
        depth: open.len(),
        page,
        y_pt,
    });
    open.push(one.depth);
}

/// A page as PDF operators, from the bottom up: watermark, highlight fields, texts.
fn content(page: &SheetPage) -> String {
    let mark = page.watermark.as_ref();
    let mut out = mark.map(|m| m.ops(page.height_pt)).unwrap_or_default();
    // The fields over it, the text over both.
    for field in &page.boxes {
        highlight::ops(&mut out, field, page.height_pt);
    }
    for placed in &page.texts {
        text_ops(&mut out, placed, page.height_pt);
    }

    out
}

/// `BT /F1 12 Tf x y Td (text) Tj ET`: `at_pt` is the baseline's distance from the top.
fn text_ops(out: &mut String, placed: &Placed, height_pt: f64) {
    let font = match placed.face {
        Face::Regular => "F1",
        Face::Bold => "F2",
        Face::Italic => "F3",
        Face::BoldItalic => "F4",
    };
    let y_pt = height_pt - placed.baseline_pt;
    let _ = writeln!(
        out,
        "BT /{font} {} Tf {} {} Td ({}) Tj ET",
        num(FONT_PT),
        num(placed.x_pt),
        num(y_pt),
        pdf_string(&placed.text)
    );

    if placed.underline == Underline::No {
        return;
    }

    // A line under the characters, not under the spaces after them.
    let under_pt = y_pt - UNDERLINE_DROP_PT;
    let _ = writeln!(
        out,
        "{} w {} {} m {} {} l S",
        num(UNDERLINE_PT),
        num(placed.x_pt),
        num(under_pt),
        num(placed.x_pt + printed_pt(&placed.text)),
        num(under_pt)
    );
}

/// Adds `text` at `x_pt` with its baseline `at_pt` below the top; blank text prints nothing.
fn place(out: &mut Vec<Placed>, face: Face, x_pt: f64, at_pt: f64, text: &str) {
    place_run(out, (face, Underline::No), x_pt, at_pt, text);
}

fn place_run(
    out: &mut Vec<Placed>,
    (face, underline): (Face, Underline),
    x_pt: f64,
    at_pt: f64,
    text: &str,
) {
    if text.trim().is_empty() {
        return;
    }

    out.push(Placed {
        x_pt,
        baseline_pt: at_pt,
        face,
        underline,
        text: text.to_owned(),
    });
}

/// The text of a line: one piece per run, each at its column.
fn place_line(out: &mut Vec<Placed>, line: &ScriptLine, x_pt: f64, at_pt: f64) {
    if line.runs.is_empty() {
        place(out, line.face, x_pt, at_pt, &line.text);
        return;
    }

    for run in &line.runs {
        let part: String = line
            .text
            .chars()
            .skip(run.start)
            .take(run.end - run.start)
            .collect();
        let run_pt = x_pt + run.start as f64 * COLUMN_PT;
        place_run(out, (run.face, run.underline), run_pt, at_pt, &part);
    }
}

fn width_pt(text: &str) -> f64 {
    text.chars().count() as f64 * COLUMN_PT
}

/// As wide as what is printed of it, without the spaces at the end.
fn printed_pt(text: &str) -> f64 {
    width_pt(printed(text).trim_end())
}

/// The right edge of the text.
fn right_pt(columns: usize) -> f64 {
    LEFT_PT + columns as f64 * COLUMN_PT
}

/// Where a revision mark stands: right of the text, and of the scene number if the line has
/// one. Where that would end past `limit_pt` (10 mm from the paper's edge, or the revision
/// strip), it stands left of the number
/// (or of the text without one) on the left instead, so it is printed and covers nothing.
fn mark_x_pt(sheet: &ScriptSheet, number: Option<&String>, (mark, limit_pt): (&str, f64)) -> f64 {
    let gap_pt = NUMBER_GAP_COLUMNS as f64 * COLUMN_PT;
    let beside_pt = right_pt(sheet.columns) + gap_pt + number.map_or(0.0, |n| width_pt(n) + gap_pt);

    if beside_pt + width_pt(mark) <= limit_pt {
        return beside_pt;
    }

    let number_pt = number.map_or(0.0, |n| width_pt(n) + gap_pt);

    LEFT_PT - gap_pt - number_pt - width_pt(mark)
}

/// A head or foot with its baseline `at_pt` below the top.
fn place_fields(out: &mut Vec<Placed>, line: &PageLine, columns: usize, at_pt: f64) {
    for (col, text) in line.fitted(columns) {
        let x_pt = LEFT_PT + col as f64 * COLUMN_PT;
        place(out, Face::Regular, x_pt, at_pt, &text);
    }
}

fn page_texts(sheet: &ScriptSheet, page: &ScriptPage) -> Vec<Placed> {
    let mut out = Vec::new();
    let mark_limit_pt = match page.strip {
        Some(_) => strip::limit_pt(sheet),
        None => size_pt(sheet.paper).0 - REVISION_MARK_EDGE_PT,
    };

    // The name of the sheet's revision stands on the line above the head; the line of the
    // running revision, if any, then shares it, left of the name.
    let name = page.strip.as_ref().map(|s| s.name.as_str());
    let (header_end_pt, header_at_pt) = match name {
        Some(name) => {
            let x_pt = strip::name_x_pt(sheet, name);
            place(&mut out, Face::Regular, x_pt, strip::NAME_BASELINE_PT, name);
            (x_pt - COLUMN_PT, strip::NAME_BASELINE_PT)
        }
        None => (right_pt(sheet.columns), HEADER_BASELINE_PT - ROW_PT),
    };
    if let Some(revision) = &sheet.revision {
        let x_pt = header_end_pt - width_pt(revision);
        place(&mut out, Face::Regular, x_pt, header_at_pt, revision);
    }
    let foot_pt = size_pt(sheet.paper).1 - FOOT_BASELINE_PT;
    place_fields(&mut out, &page.head, sheet.columns, HEADER_BASELINE_PT);
    place_fields(&mut out, &page.foot, sheet.columns, foot_pt);

    for line in &page.lines {
        let at_pt = TOP_PT + line.row as f64 * ROW_PT + ASCENT_PT;
        let x_pt = LEFT_PT + line.col as f64 * COLUMN_PT;
        place_line(&mut out, line, x_pt, at_pt);

        let number = line
            .scene_number
            .as_ref()
            .filter(|_| sheet.scene_numbers == SceneNumbers::Shown);
        if let Revised::Marked(mark) = line.revised {
            let mark_pt = mark_x_pt(sheet, number, (mark, mark_limit_pt));
            place(&mut out, Face::Regular, mark_pt, at_pt, mark);
        }

        let Some(number) = number else {
            continue;
        };
        let gap_pt = NUMBER_GAP_COLUMNS as f64 * COLUMN_PT;
        place(
            &mut out,
            line.face,
            LEFT_PT - gap_pt - width_pt(number),
            at_pt,
            number,
        );
        place(
            &mut out,
            line.face,
            right_pt(sheet.columns) + gap_pt,
            at_pt,
            number,
        );
    }

    out
}

/// Title, credit, author and source centred a third down; contact bottom left, draft date
/// bottom right.
fn title_texts(title: &TitlePage, columns: usize, height_pt: f64) -> Vec<Placed> {
    let mut out = Vec::new();
    let centre_pt = LEFT_PT + width_pt(&" ".repeat(columns)) / 2.0;
    let mut at_pt = height_pt * TITLE_AT;

    let parts = [
        (title.title.to_uppercase(), Face::Bold),
        (title.credit.clone(), Face::Regular),
        (title.author.clone(), Face::Regular),
        (title.source.clone(), Face::Regular),
    ];
    for (text, face) in parts.iter().filter(|(t, _)| !t.is_empty()) {
        for line in text.lines() {
            let x_pt = centre_pt - width_pt(line) / 2.0;
            place(&mut out, *face, x_pt, at_pt, line);
            at_pt += ROW_PT;
        }
        at_pt += TITLE_GAP_ROWS as f64 * ROW_PT;
    }

    let contact: Vec<&str> = title.contact.lines().collect();
    let foot_pt = height_pt - FOOT_PT - contact.len().saturating_sub(1) as f64 * ROW_PT;
    for (i, line) in contact.iter().enumerate() {
        place(
            &mut out,
            Face::Regular,
            LEFT_PT,
            foot_pt + i as f64 * ROW_PT,
            line,
        );
    }

    let date = &title.draft_date;
    let x_pt = right_pt(columns) - width_pt(date);
    place(&mut out, Face::Regular, x_pt, height_pt - FOOT_PT, date);

    out
}
