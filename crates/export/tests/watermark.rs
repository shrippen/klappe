//! The recipient's name across every page (K-16).
#![allow(clippy::unwrap_used)]

use klappe_export::{
    script_pdf, script_sheet_pages, Bookmarked, Face, PageLine, Paper, Revised, SceneNumbers,
    ScriptLine, ScriptPage, ScriptRun, ScriptSheet, TitlePage, Underline, Watermark,
};

/// Width of a Courier character in em; what stands above and below the baseline.
const CHAR_EM: f64 = 0.6;
const ASCENT_EM: f64 = 0.8;
const DESCENT_EM: f64 = 0.2;

fn sheet(paper: Paper, watermark: Option<&str>) -> ScriptSheet {
    ScriptSheet {
        paper,
        columns: 60,
        title_page: TitlePage {
            title: "Nachtwache".into(),
            ..TitlePage::default()
        },
        pages: vec![ScriptPage {
            strip: None,
            head: PageLine::default(),
            foot: PageLine::default(),
            lines: vec![ScriptLine {
                row: 0,
                col: 0,
                text: "Hallo.".into(),
                face: Face::Regular,
                runs: Vec::new(),
                scene_number: None,
                sections: Vec::new(),
                revised: Revised::No,
                highlight: None,
                bookmarked: Bookmarked::Yes,
            }],
        }],
        scene_numbers: SceneNumbers::Hidden,
        revision: None,
        title_page_mark: String::new(),
        closing_sections: Vec::new(),
        watermark: watermark.map(str::to_owned),
    }
}

/// The corners of the box around the mark, from the top left of the page.
fn corners(mark: &Watermark) -> Vec<(f64, f64)> {
    let (sin, cos) = mark.angle_deg.to_radians().sin_cos();
    let width = mark.text.chars().count() as f64 * CHAR_EM * mark.size_pt;
    let mut found = Vec::new();
    for along in [0.0, width] {
        for up in [-DESCENT_EM * mark.size_pt, ASCENT_EM * mark.size_pt] {
            let x = mark.x_pt + along * cos - up * sin;
            let y = mark.baseline_pt - along * sin - up * cos;
            found.push((x, y));
        }
    }

    found
}

#[test]
fn every_page_carries_the_name_across_its_diagonal() {
    for paper in [Paper::A4, Paper::Letter] {
        let pages = script_sheet_pages(&sheet(paper, Some("Alma Ostwald")));

        // The title page and the page of text.
        assert_eq!(pages.len(), 2);
        for page in &pages {
            let mark = page.watermark.as_ref().unwrap();
            assert_eq!(mark.text, "Alma Ostwald");
            let rising = (page.height_pt / page.width_pt).atan().to_degrees();
            assert!((mark.angle_deg - rising).abs() < 0.01, "{mark:?}");
        }
    }
}

#[test]
fn the_name_never_runs_over_the_edge_and_shrinks_with_its_length() {
    let long = "Maximiliane Friederike von und zu Hohenlohe-Langenburg".repeat(2);
    let mut last = f64::MAX;
    for name in ["Bo", "Alma Ostwald", long.as_str()] {
        let page = &script_sheet_pages(&sheet(Paper::A4, Some(name)))[0];
        let mark = page.watermark.as_ref().unwrap();

        for (x, y) in corners(mark) {
            assert!(x > 0.0 && x < page.width_pt, "{name}: x {x}");
            assert!(y > 0.0 && y < page.height_pt, "{name}: y {y}");
        }
        assert!(mark.size_pt <= last, "{name}");
        last = mark.size_pt;
    }
}

#[test]
fn the_name_is_text_in_light_grey_under_the_page() {
    let bytes = script_pdf(&sheet(Paper::A4, Some("Jörg (Test)")));
    let pdf = String::from_utf8_lossy(&bytes);

    assert_eq!(pdf.matches("(J\\366rg \\(Test\\)) Tj").count(), 2, "{pdf}");
    // Kante's bg2 of the light palette, #d3c8ac; put back to black after it.
    let mark = pdf.find("q 0.827 0.784 0.675 rg").unwrap();
    // First on each page: the title and the line come over it.
    assert_eq!(pdf.matches("stream\nq 0.827 0.784 0.675 rg").count(), 2);
    assert!(mark < pdf.find("(Hallo.) Tj").unwrap());
}

#[test]
fn no_name_no_mark() {
    for none in [None, Some("   ")] {
        let one = sheet(Paper::A4, none);

        assert!(script_sheet_pages(&one)
            .iter()
            .all(|p| p.watermark.is_none()));
        assert!(!String::from_utf8_lossy(&script_pdf(&one)).contains(" rg "));
    }
}

#[test]
fn the_name_lies_under_the_highlight_and_both_under_the_text() {
    let mut one = sheet(Paper::A4, Some("Alma Ostwald"));
    one.pages[0].lines[0].highlight = Some(0);

    let page = &script_sheet_pages(&one)[1];
    assert!(page.watermark.is_some() && page.boxes.len() == 1);
    let pdf = String::from_utf8_lossy(&script_pdf(&one)).into_owned();

    // On the page of text, the second stream.
    let text_page = &pdf[pdf.rfind("stream\nq 0.827").unwrap()..];
    let mark = text_page.find("(Alma Ostwald) Tj").unwrap();
    let field = text_page.find("re f Q").unwrap();
    let line = text_page.find("(Hallo.) Tj").unwrap();
    assert!(mark < field && field < line, "{text_page}");
}

/// What the one line of the page of text prints, as the PDF writes it.
fn printed_line(text: &str) -> String {
    let mut one = sheet(Paper::A4, None);
    one.pages[0].lines[0].text = text.into();
    let pdf = String::from_utf8_lossy(&script_pdf(&one)).into_owned();
    let end = pdf.rfind(") Tj").unwrap();
    let start = pdf[..end].rfind('(').unwrap();

    pdf[start + 1..end].to_owned()
}

#[test]
fn every_letter_of_windows_1252_prints() {
    assert_eq!(
        printed_line("ŠšŽžŒœŸƒˆ˜†‡‰‹›"),
        "\\212\\232\\216\\236\\214\\234\\237\\203\\210\\230\\206\\207\\211\\213\\233"
    );
}

#[test]
fn a_latin_letter_without_a_glyph_prints_as_its_base_letter() {
    assert_eq!(
        printed_line("Łukasz Şahin ćĞğİıĐđŐőŘř"),
        "Lukasz Sahin cGgIiDdOoRr"
    );
    assert_eq!(printed_line("ħŧŋĦŦŊ"), "htnHTN");
    assert_eq!(printed_line("Məmməd Əliyev"), "Memmed Eliyev");
    assert_eq!(printed_line("Ĳsbrand Ǆemal"), "Isbrand Demal");
}

/// The hyphens a word processor sets print as the plain one.
#[test]
fn a_typeset_hyphen_prints_as_a_hyphen() {
    assert_eq!(
        printed_line("Anna\u{2010}Lena\u{2011}Marie"),
        "Anna-Lena-Marie"
    );
}

/// Typed as letter and combining mark: the word closes up, the next one keeps its column.
#[test]
fn a_decomposed_letter_prints_without_a_question_mark() {
    assert_eq!(printed_line("S\u{327}ahin ruft"), "Sahin  ruft");
    assert_eq!(printed_line("Mu\u{308}ller q\u{303}"), "M\\374ller  q ");
}

#[test]
fn the_mark_holds_what_is_printed() {
    let name = "Łukasz S\u{327}ahin";

    let pages = script_sheet_pages(&sheet(Paper::A4, Some(name)));

    assert_eq!(pages[0].watermark.as_ref().unwrap().text, "Lukasz Sahin");
}

/// Underline and colour field are as wide as what is printed: `u` and `¨` are one letter.
#[test]
fn fields_and_lines_end_with_a_decomposed_letter() {
    let field = |text: &str| {
        let mut one = sheet(Paper::A4, None);
        one.pages[0].lines[0].text = text.into();
        one.pages[0].lines[0].highlight = Some(0);
        script_sheet_pages(&one).last().unwrap().boxes[0].width_pt
    };
    let line = |text: &str| {
        let mut one = sheet(Paper::A4, None);
        one.pages[0].lines[0].text = text.into();
        one.pages[0].lines[0].runs = vec![ScriptRun {
            start: 0,
            end: text.chars().count(),
            face: Face::Regular,
            underline: Underline::Yes,
        }];
        let pdf = String::from_utf8_lossy(&script_pdf(&one)).into_owned();
        pdf.lines()
            .find(|l| l.ends_with(" l S"))
            .unwrap()
            .to_owned()
    };

    assert_eq!(field("Mu\u{308}ller"), field("Müller"));
    assert_eq!(line("Mu\u{308}ller"), line("Müller"));
}

/// The title stands in the middle of the text column, not of the paper.
#[test]
fn the_title_is_centred_over_the_text() {
    const COLUMN_PT: f64 = 7.2;
    let one = sheet(Paper::A4, None);
    let pages = script_sheet_pages(&one);
    let left_pt = pages.last().unwrap().texts[0].x_pt;

    let title = pages[0]
        .texts
        .iter()
        .find(|t| t.text.eq_ignore_ascii_case("Nachtwache"))
        .unwrap();
    let middle_pt = title.x_pt + title.text.len() as f64 * COLUMN_PT / 2.0;

    assert!((middle_pt - left_pt - one.columns as f64 * COLUMN_PT / 2.0).abs() < 0.01);
}
