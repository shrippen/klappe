//! A treatment as PDF: title, author, headings and paragraphs as running text in Courier, set
//! on the pages of the screenplay's PDF (`script`), which does the file. Services works out the
//! texts; this only wraps them to the columns and breaks the pages.
//!
//! ```text
//! Treatment ─► wrap to columns ─► pages of rows ─► ScriptSheet ─► script::pdf
//! ```

use klappe_model::Paper;

use crate::error::ExportError;
use crate::page_lines::PageLine;
use crate::script::{
    pdf, size_pt, Face, Revised, SceneNumbers, ScriptLine, ScriptPage, ScriptSheet, TitlePage,
    BOTTOM_PT, ROW_PT, TOP_PT,
};

/// Columns of the text, as in the screenplay.
const COLUMNS: usize = 60;
/// Rows that stay on a page together from a heading on: the heading, a blank row and two lines
/// of the paragraph under it.
const HEADING_HOLD: usize = 4;

/// A piece of the treatment: a heading of a section (`depth` from 1) or a paragraph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreatmentPart {
    Heading { depth: usize, text: String },
    Paragraph(String),
}

/// What the treatment says: the title and the author at the top, then the parts in order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Treatment {
    pub title: String,
    pub author: String,
    pub parts: Vec<TreatmentPart>,
    /// The recipient's name, across every page (K-16).
    pub watermark: Option<String>,
}

/// A row of text and how many rows from here on must stay on one page with it (0: none).
struct Row {
    text: String,
    face: Face,
    hold: usize,
}

pub(crate) fn treatment_pdf(treatment: &Treatment, paper: Paper) -> Result<Vec<u8>, ExportError> {
    let has_text = |p: &TreatmentPart| matches!(p, TreatmentPart::Paragraph(_));
    if !treatment.parts.iter().any(has_text) {
        return Err(ExportError::EmptyTreatment);
    }

    let rows = rows_of(treatment);
    let sheet = ScriptSheet {
        paper,
        columns: COLUMNS,
        title_page: TitlePage::default(),
        pages: pages_of(rows, rows_per_page(paper)),
        scene_numbers: SceneNumbers::Hidden,
        revision: None,
        title_page_mark: String::new(),
        closing_sections: Vec::new(),
        watermark: treatment.watermark.clone(),
    };

    Ok(pdf(&sheet))
}

/// Rows between the top and bottom margins.
fn rows_per_page(paper: Paper) -> usize {
    let (_, height_pt) = size_pt(paper);

    ((height_pt - TOP_PT - BOTTOM_PT) / ROW_PT) as usize
}

/// Every row of the treatment, a blank one between the parts.
fn rows_of(treatment: &Treatment) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut add = |text: &str, face: Face, hold: usize| {
        let wrapped = wrap(text, COLUMNS);
        for (i, line) in wrapped.into_iter().enumerate() {
            let hold = if i == 0 { hold } else { 0 };
            rows.push(Row {
                text: line,
                face,
                hold,
            });
        }
        rows.push(Row {
            text: String::new(),
            face,
            hold: 0,
        });
    };

    if !treatment.title.trim().is_empty() {
        add(&treatment.title.to_uppercase(), Face::Bold, HEADING_HOLD);
    }
    if !treatment.author.trim().is_empty() {
        add(&treatment.author, Face::Regular, 0);
    }

    for part in &treatment.parts {
        match part {
            TreatmentPart::Heading { depth: 1, text } => {
                add(&text.to_uppercase(), Face::Bold, HEADING_HOLD)
            }
            TreatmentPart::Heading { text, .. } => add(text, Face::Bold, HEADING_HOLD),
            TreatmentPart::Paragraph(text) => add(text, Face::Regular, 0),
        }
    }

    rows
}

/// Breaks the rows into pages of `height` rows; a blank row at the top of a page is left out,
/// a heading goes to the next page unless some of its paragraph fits beneath it.
fn pages_of(rows: Vec<Row>, height: usize) -> Vec<ScriptPage> {
    let mut pages: Vec<ScriptPage> = Vec::new();
    let mut lines: Vec<ScriptLine> = Vec::new();
    let mut at = 0;

    for row in rows {
        if at > 0 && at + row.hold.max(1) > height {
            close(&mut pages, &mut lines);
            at = 0;
        }
        if at == 0 && row.text.is_empty() {
            continue;
        }

        lines.push(ScriptLine {
            row: at,
            col: 0,
            text: row.text,
            face: row.face,
            runs: Vec::new(),
            scene_number: None,
            sections: Vec::new(),
            revised: Revised::No,
            highlight: None,
        });
        at += 1;
    }
    if !lines.is_empty() || pages.is_empty() {
        close(&mut pages, &mut lines);
    }

    pages
}

/// Ends the page of `lines`; the first page has no number.
fn close(pages: &mut Vec<ScriptPage>, lines: &mut Vec<ScriptLine>) {
    let mut head = PageLine::default();
    if !pages.is_empty() {
        head.right = format!("{}.", pages.len() + 1);
    }

    pages.push(ScriptPage {
        strip: None,
        lines: std::mem::take(lines),
        head,
        foot: PageLine::default(),
    });
}

/// `text` broken at spaces into lines of at most `width` characters; a word longer than that
/// is cut.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();

    for word in text.split_whitespace() {
        let mut word = word.chars().collect::<Vec<_>>();
        while word.len() > width {
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            let rest = word.split_off(width);
            lines.push(word.iter().collect());
            word = rest;
        }

        let word: String = word.iter().collect();
        let used = line.chars().count();
        if used > 0 && used + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    if !line.is_empty() {
        lines.push(line);
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_breaks_at_a_space() {
        assert_eq!(wrap("aa bb cc", 5), ["aa bb", "cc"]);
    }

    #[test]
    fn a_word_longer_than_a_line_is_cut() {
        assert_eq!(wrap("abcdefg", 3), ["abc", "def", "g"]);
    }
}
