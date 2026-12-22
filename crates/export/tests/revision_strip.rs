//! The revision strip on paper (K-52): within reach of a printer, clear of scene numbers.
#![allow(clippy::unwrap_used)]

use klappe_export::{
    script_sheet_pages, Face, PageLine, Paper, Revised, SceneNumbers, ScriptLine, ScriptPage,
    ScriptSheet, SheetPage, TitlePage,
};
use klappe_model::RevisionColor;

const PT_PER_MM: f64 = 72.0 / 25.4;
const EDGE_PT: f64 = 10.0 * PT_PER_MM;
const COLUMN_PT: f64 = 7.2;

fn heading(number: &str) -> ScriptLine {
    ScriptLine {
        row: 4,
        col: 0,
        text: "INT. ROOM - DAY".into(),
        face: Face::Bold,
        runs: Vec::new(),
        scene_number: Some(number.into()),
        sections: Vec::new(),
        revised: Revised::Marked("**"),
        highlight: None,
    }
}

fn page(paper: Paper, numbers: SceneNumbers, number: &str) -> SheetPage {
    let sheet = ScriptSheet {
        paper,
        columns: 60,
        title_page: TitlePage::default(),
        pages: vec![ScriptPage {
            lines: vec![heading(number)],
            head: PageLine::default(),
            foot: PageLine::default(),
            strip: Some(RevisionColor::Blue),
        }],
        scene_numbers: numbers,
        revision: None,
        title_page_mark: String::new(),
        closing_sections: Vec::new(),
        watermark: None,
    };

    script_sheet_pages(&sheet).remove(0)
}

/// No text reaches into a piece of the strip.
fn assert_clear(page: &SheetPage) {
    for field in &page.boxes {
        assert!(field.width_pt >= 2.0 * PT_PER_MM);
        assert!(field.x_pt + field.width_pt <= page.width_pt - EDGE_PT + 1e-6);
        for text in &page.texts {
            let end = text.x_pt + text.text.chars().count() as f64 * COLUMN_PT;
            let row =
                text.baseline_pt > field.y_pt && text.baseline_pt <= field.y_pt + field.height_pt;
            assert!(!row || end <= field.x_pt, "{}: {end}", text.text);
        }
    }
}

#[test]
fn the_strip_runs_from_top_to_bottom() {
    for paper in [Paper::A4, Paper::Letter] {
        let page = page(paper, SceneNumbers::Hidden, "1");

        assert_eq!(page.boxes.len(), 1);
        assert_eq!(page.boxes[0].y_pt, 0.0);
        assert_eq!(page.boxes[0].height_pt, page.height_pt);
        assert_clear(&page);
    }
}

#[test]
fn the_strip_breaks_only_where_a_scene_number_needs_the_room() {
    for (number, pieces) in [("1", 1), ("12", 2), ("123A", 2)] {
        let page = page(Paper::A4, SceneNumbers::Shown, number);

        assert_eq!(page.boxes.len(), pieces, "{number}");
        assert_clear(&page);
    }

    for (number, pieces) in [("12", 1), ("123A", 2)] {
        let page = page(Paper::Letter, SceneNumbers::Shown, number);

        assert_eq!(page.boxes.len(), pieces, "{number}");
        assert_clear(&page);
    }
}
