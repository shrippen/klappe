//! The screenplay PDF: Courier pages, title page, scene numbers.
#![allow(clippy::unwrap_used)]

use klappe_export::{
    script_pdf, script_sheet_pages, BoxKind, Face, Paper, Placed, Revised, SceneNumbers,
    ScriptLine, ScriptNote, ScriptPage, ScriptRun, ScriptSection, ScriptSheet, SheetPage,
    TitlePage, Underline,
};

fn line(row: usize, col: usize, text: &str) -> ScriptLine {
    ScriptLine {
        row,
        col,
        text: text.into(),
        face: Face::Regular,
        runs: Vec::new(),
        scene_number: None,
        sections: Vec::new(),
        revised: Revised::No,
        highlight: None,
    }
}

fn sheet() -> ScriptSheet {
    let mut heading = line(0, 0, "INT. ROOM - DAY");
    heading.face = Face::Bold;
    heading.scene_number = Some("12".into());

    ScriptSheet {
        paper: Paper::A4,
        columns: 60,
        title_page: TitlePage::default(),
        pages: vec![
            ScriptPage {
                label: None,
                lines: vec![heading, line(2, 22, "ANNA")],
                notes: Vec::new(),
            },
            ScriptPage {
                label: Some("2.".into()),
                lines: vec![line(0, 10, "Hello (again).")],
                notes: Vec::new(),
            },
        ],
        scene_numbers: SceneNumbers::Hidden,
        header: None,
        revision: None,
        title_page_mark: String::new(),
        closing_sections: Vec::new(),
        notes_title: None,
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn a_pdf_with_one_page_per_page() {
    let bytes = script_pdf(&sheet());
    let pdf = text(&bytes);

    assert!(bytes.starts_with(b"%PDF-1.4"));
    assert!(pdf.contains("/Count 2"), "{pdf}");
    assert!(pdf.contains("/BaseFont /Courier "));
    assert!(pdf.contains("/BaseFont /Courier-Bold "));
    assert!(pdf.contains("(Hello \\(again\\).) Tj"));
    assert!(pdf.trim_end().ends_with("%%EOF"));
    // Standard fonts only: nothing is embedded.
    assert!(!pdf.contains("FontFile"));
}

#[test]
fn the_page_number_stands_top_right_from_page_two() {
    let pdf = text(&script_pdf(&sheet()));

    // 540 pt (right edge of the text) less two columns of 7.2 pt, 46 pt from the top.
    assert_eq!(pdf.matches("(2.) Tj").count(), 1);
    assert!(pdf.contains("525.6 795.89 Td (2.) Tj"), "{pdf}");
}

#[test]
fn scene_numbers_stand_left_and_right_when_asked_for() {
    let mut s = sheet();
    assert_eq!(text(&script_pdf(&s)).matches("(12) Tj").count(), 0);

    s.scene_numbers = SceneNumbers::Shown;
    let pdf = text(&script_pdf(&s));

    assert_eq!(pdf.matches("(12) Tj").count(), 2);
    // Left of the text (108 pt less a gap and two columns) and right of it (540 pt + gap).
    assert!(pdf.contains("86.4 759.89 Td (12) Tj"), "{pdf}");
    assert!(pdf.contains("547.2 759.89 Td (12) Tj"), "{pdf}");
}

#[test]
fn the_title_page_comes_first_and_the_header_is_optional() {
    let mut s = sheet();
    s.title_page = TitlePage {
        title: "Nachtwache".into(),
        author: "Studio Weber".into(),
        draft_date: "2026-11-16".into(),
        contact: "Studio Weber\nHamburg".into(),
        ..TitlePage::default()
    };
    s.header = Some("Nachtwache - Draft 2".into());
    let pdf = text(&script_pdf(&s));

    assert!(pdf.contains("/Count 3"), "{pdf}");
    assert!(pdf.contains("(NACHTWACHE) Tj"));
    assert!(pdf.contains("(Studio Weber) Tj"));
    assert!(pdf.contains("(Hamburg) Tj"));
    assert!(pdf.contains("(2026-11-16) Tj"));
    // The header is on the two script pages, not on the title page.
    assert_eq!(pdf.matches("(Nachtwache - Draft 2) Tj").count(), 2);
}

#[test]
fn an_empty_script_is_one_blank_page() {
    let mut s = sheet();
    s.pages.clear();

    assert!(text(&script_pdf(&s)).contains("/Count 1"));
}

#[test]
fn every_paper_has_its_size() {
    let sizes = [
        (Paper::A4, "595.28 841.89"),
        (Paper::A3, "841.89 1190.55"),
        (Paper::Letter, "612 792"),
    ];

    for (paper, size) in sizes {
        let mut s = sheet();
        s.paper = paper;

        let pdf = text(&script_pdf(&s));

        assert!(
            pdf.contains(&format!("/MediaBox [0 0 {size}]")),
            "{paper:?}: {pdf}"
        );
    }
}

#[test]
fn the_text_width_moves_the_right_edge() {
    let mut s = sheet();
    s.columns = 50;
    s.scene_numbers = SceneNumbers::Shown;

    let pdf = text(&script_pdf(&s));

    // 108 pt + 50 columns = 468 pt; page number two columns left, scene number a gap right.
    assert!(pdf.contains("453.6 795.89 Td (2.) Tj"), "{pdf}");
    assert!(pdf.contains("475.2 759.89 Td (12) Tj"), "{pdf}");
}

/// D-15: the print view gets the PDF's places: the cue 22 columns right of the 1.5 inch
/// margin, on the baseline of row 2 below the 1 inch top; the title page first.
#[test]
fn the_pages_place_each_text_as_the_pdf_does() {
    let mut with_title = sheet();
    with_title.title_page.title = "Nachtwache".into();

    let pages = script_sheet_pages(&with_title);
    let anna = pages[1].texts.iter().find(|t| t.text == "ANNA").unwrap();

    assert_eq!(pages.len(), 3);
    assert_eq!(pages[0].texts[0].text, "NACHTWACHE");
    assert!((anna.x_pt - (108.0 + 22.0 * 7.2)).abs() < 1e-9);
    assert!((anna.baseline_pt - (72.0 + 2.0 * 12.0 + 10.0)).abs() < 1e-9);
    assert!(pdf_has(&with_title, "266.4 735.89 Td (ANNA)"));
}

fn pdf_has(sheet: &ScriptSheet, ops: &str) -> bool {
    text(&script_pdf(sheet)).contains(ops)
}

#[test]
fn a_revised_line_has_a_mark_in_the_right_margin_and_the_page_a_revision_line() {
    let mut s = sheet();
    s.pages[1].lines[0].revised = Revised::Marked("*");
    s.revision = Some("Revision Blau · 2026-11-25".into());
    let pages = script_sheet_pages(&s);

    let marks = |page: usize| {
        pages[page]
            .texts
            .iter()
            .filter(|t| t.text == "*")
            .collect::<Vec<_>>()
    };
    assert!(marks(0).is_empty());
    let [mark] = marks(1)[..] else {
        panic!("one mark expected");
    };
    // Right of the text area (108 pt + 60 columns), on the row of the line.
    assert!(mark.x_pt > 108.0 + 60.0 * 7.2);
    let hello = pages[1]
        .texts
        .iter()
        .find(|t| t.text.starts_with("Hello"))
        .unwrap();
    assert_eq!(mark.baseline_pt, hello.baseline_pt);

    // The revision line is on both pages, above the page number's line.
    for page in &pages {
        let revision = page
            .texts
            .iter()
            .find(|t| t.text.starts_with("Revision"))
            .unwrap();
        assert!(revision.baseline_pt < 46.0);
    }
}

/// K-58: each revision colour prints its own mark.
#[test]
fn a_line_carries_the_mark_of_its_revision_colour() {
    let mut s = sheet();
    s.pages[0].lines[0].revised = Revised::Marked("**");
    s.pages[0].lines[1].revised = Revised::Marked("*");
    let pages = script_sheet_pages(&s);
    let page = &pages[0];

    // Row 0 is the heading (with a scene number), row 2 ANNA; the marks stand right of the text.
    let right = |text: &str| {
        page.texts
            .iter()
            .filter(|t| t.text == text && t.x_pt > 540.0)
            .count()
    };

    assert_eq!(right("**"), 1);
    assert_eq!(right("*"), 1);
}

/// DB-41: the mark ends 10 mm before the paper's edge (a printer does not reach it) and never
/// lies on a scene number.
#[test]
fn the_revision_mark_stays_on_the_paper_and_off_the_numbers() {
    const MM_PT: f64 = 72.0 / 25.4;
    const CHAR_PT: f64 = 7.2;

    for paper in [Paper::A4, Paper::Letter] {
        let mut s = sheet();
        s.paper = paper;
        s.scene_numbers = SceneNumbers::Shown;
        s.pages[0].lines[0].revised = Revised::Marked("*");
        s.pages[0].lines[0].scene_number = Some("12A".into());
        s.pages[0].lines[1].revised = Revised::Marked("*");
        let pages = script_sheet_pages(&s);
        let page = &pages[0];

        let marks: Vec<_> = page.texts.iter().filter(|t| t.text == "*").collect();
        assert_eq!(marks.len(), 2, "{paper:?}");
        for mark in marks {
            assert!(
                mark.x_pt + CHAR_PT <= page.width_pt - 10.0 * MM_PT,
                "{paper:?}: ends at {}",
                mark.x_pt + CHAR_PT
            );
            let numbers = page
                .texts
                .iter()
                .filter(|t| t.text == "12A" && t.baseline_pt == mark.baseline_pt);
            for number in numbers {
                let apart =
                    mark.x_pt + CHAR_PT <= number.x_pt || mark.x_pt >= number.x_pt + 3.0 * CHAR_PT;
                assert!(apart, "{paper:?}: mark at {} on number", mark.x_pt);
            }
        }
    }
}

/// D-36: a run is set in its own face at its column, with a line under it if asked; the PDF has
/// the four fonts, and the text has no marks.
#[test]
fn runs_are_set_in_their_faces() {
    let mut s = sheet();
    let run = |start, end, face, underline| ScriptRun {
        start,
        end,
        face,
        underline,
    };
    let mut emphasised = line(0, 0, "Sie ist sehr müde und allein.");
    emphasised.runs = vec![
        run(0, 8, Face::Regular, Underline::No),
        run(8, 12, Face::Bold, Underline::No),
        run(12, 13, Face::Regular, Underline::No),
        run(13, 17, Face::Italic, Underline::No),
        run(17, 22, Face::Regular, Underline::No),
        run(22, 28, Face::BoldItalic, Underline::Yes),
        run(28, 29, Face::Regular, Underline::No),
    ];
    s.pages[0].lines = vec![emphasised];

    let pages = script_sheet_pages(&s);
    let texts = &pages[0].texts;
    let faces: Vec<_> = texts.iter().map(|t| (t.text.as_str(), t.face)).collect();
    // The lone space between two runs prints nothing.
    assert_eq!(
        faces,
        [
            ("Sie ist ", Face::Regular),
            ("sehr", Face::Bold),
            ("müde", Face::Italic),
            (" und ", Face::Regular),
            ("allein", Face::BoldItalic),
            (".", Face::Regular),
        ]
    );
    let bold = texts.iter().find(|t| t.text == "sehr").unwrap();
    assert!((bold.x_pt - (108.0 + 8.0 * 7.2)).abs() < 1e-9);
    let under = texts.iter().find(|t| t.text == "allein").unwrap();
    assert_eq!(under.underline, Underline::Yes);
    assert_eq!(bold.underline, Underline::No);

    let pdf = text(&script_pdf(&s));
    for font in ["Courier-Oblique", "Courier-BoldOblique", "/F3 ", "/F4 "] {
        assert!(pdf.contains(font), "{font}: {pdf}");
    }
    assert!(pdf.contains("/F2 12 Tf 165.6 "), "{pdf}");
    assert!(pdf.contains("(allein) Tj ET"), "{pdf}");
    assert!(
        pdf.contains("0.6 w 266.4 758.39 m 309.6 758.39 l S"),
        "{pdf}"
    );
    assert!(!pdf.contains('*') && !pdf.contains('_'), "{pdf}");
}

fn scenes_sheet() -> ScriptSheet {
    let heading = |row, number: &str, name: &str| {
        let mut l = line(row, 0, name);
        l.scene_number = Some(number.into());
        l
    };
    let mut s = sheet();
    s.pages = vec![
        ScriptPage {
            label: None,
            lines: vec![
                heading(0, "1", "INT. LEUCHTTURM – NACHT"),
                heading(10, "2", "EXT. STRAND - TAG"),
            ],
            notes: Vec::new(),
        },
        ScriptPage {
            label: Some("2.".into()),
            lines: vec![heading(5, "3", "INT. KÜCHE (ALT) - ABEND")],
            notes: Vec::new(),
        },
    ];

    s
}

/// A text as the PDF writes it beyond ASCII: UTF-16BE with a byte order mark, as hex.
fn utf16(text: &str) -> String {
    let units: String = text.encode_utf16().map(|u| format!("{u:04X}")).collect();

    format!("<FEFF{units}>")
}

#[test]
fn every_scene_is_a_bookmark_on_its_page() {
    let mut s = scenes_sheet();
    s.title_page.title = "Nachtwache".into();
    s.title_page_mark = "Title page".into();
    let pdf = text(&script_pdf(&s));

    assert!(pdf.contains("/Outlines "), "{pdf}");
    assert!(pdf.contains("/Count 4"), "{pdf}");
    // Pages are objects 7, 9, 11 (title page, text), the outline root 13, its items from 14.
    let entry = |title: &str, dest: &str| format!("/Title {title} /Parent 13 0 R /Dest [{dest}");
    // A4 is 841.89 pt high: row 0 starts 72 pt down, each row is 12 pt.
    assert!(
        pdf.contains(&entry("(Title page)", "7 0 R /XYZ 0 841.89 null]")),
        "{pdf}"
    );
    assert!(
        pdf.contains(&entry(
            &utf16("1 INT. LEUCHTTURM – NACHT"),
            "9 0 R /XYZ 0 769.89 null]"
        )),
        "{pdf}"
    );
    assert!(
        pdf.contains(&entry("(2 EXT. STRAND - TAG)", "9 0 R /XYZ 0 649.89 null]")),
        "{pdf}"
    );
    assert!(
        pdf.contains(&entry(
            &utf16("3 INT. KÜCHE (ALT) - ABEND"),
            "11 0 R /XYZ 0 709.89 null]"
        )),
        "{pdf}"
    );
}

#[test]
fn no_title_page_no_such_bookmark() {
    let mut s = scenes_sheet();
    s.title_page_mark = "Title page".into();
    let pdf = text(&script_pdf(&s));

    assert!(!pdf.contains("Title page"));
    assert!(pdf.contains("/Count 3"));
    // The first scene is on the first page, object 7.
    assert!(pdf.contains("/Dest [7 0 R /XYZ"));
}

#[test]
fn no_scene_no_outline() {
    let mut s = sheet();
    s.pages[0].lines[0].scene_number = None;
    let pdf = text(&script_pdf(&s));

    assert!(!pdf.contains("/Outlines"));
}

#[test]
fn the_info_names_title_author_and_version() {
    let mut s = scenes_sheet();
    s.title_page.title = "Nacht (Teil 1)".into();
    s.title_page.author = "Ärger \\ Maß".into();
    s.title_page.draft_date = "12.03.2026".into();
    s.revision = Some("Revision Blau".into());
    let pdf = text(&script_pdf(&s));

    assert!(pdf.contains("/Info "), "{pdf}");
    // Parentheses and the backslash are escaped in a literal; umlauts and ß are hex.
    assert!(pdf.contains("/Title (Nacht \\(Teil 1\\))"), "{pdf}");
    assert!(
        pdf.contains(&format!("/Author {}", utf16("Ärger \\ Maß"))),
        "{pdf}"
    );
    assert!(pdf.contains("/Subject (12.03.2026, Revision Blau)"));
    assert!(pdf.contains("/Creator (Klappe)"));
}

#[test]
fn a_backslash_in_a_literal_is_escaped() {
    let mut s = scenes_sheet();
    s.title_page.title = "A\\B".into();

    assert!(text(&script_pdf(&s)).contains("/Title (A\\\\B)"));
}

/// The object the trailer's `/Info` points at.
fn info_dict(pdf: &str) -> String {
    let trailer = pdf.split("trailer").nth(1).unwrap();
    let number = trailer
        .split("/Info ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap();
    let object = pdf.split(&format!("\n{number} 0 obj\n")).nth(1).unwrap();

    object.split("\nendobj").next().unwrap().to_owned()
}

#[test]
fn a_field_that_is_missing_has_no_entry() {
    let pdf = text(&script_pdf(&scenes_sheet()));
    let info = info_dict(&pdf);

    assert_eq!(info, "<< /Creator (Klappe) >>", "{pdf}");
}

fn section(depth: usize, title: &str) -> ScriptSection {
    ScriptSection {
        depth,
        title: title.into(),
    }
}

/// Items: Akt eins(12) > Ankunft(13) > scene 1(14); Nacht(15) > scene 2(16); Akt zwei(17) >
/// scene 3(18); Epilog(19). Pages are objects 7, 9; the root is 11.
fn nested() -> String {
    let mut s = scenes_sheet();
    s.pages[0].lines[0].sections = vec![section(1, "Akt eins"), section(2, "Ankunft")];
    s.pages[0].lines[1].sections = vec![section(2, "Nacht")];
    s.pages[1].lines[0].sections = vec![section(1, "Akt zwei")];
    s.closing_sections = vec![section(1, "Epilog")];

    text(&script_pdf(&s))
}

/// The text of object `n`.
fn object(pdf: &str, n: usize) -> String {
    let at = pdf.find(&format!("\n{n} 0 obj")).unwrap();
    let end = pdf[at..].find("endobj").unwrap();

    pdf[at..at + end].to_owned()
}

#[test]
fn sections_nest_above_their_scenes() {
    let pdf = nested();
    let item = |n| object(&pdf, n);

    assert!(
        pdf.contains("/Type /Outlines /First 12 0 R /Last 19 0 R /Count 8"),
        "{pdf}"
    );
    let akt1 = item(12);
    assert!(
        akt1.contains("/Title (Akt eins) /Parent 11 0 R /Dest [7 0 R /XYZ 0 769.89 null]"),
        "{akt1}"
    );
    assert!(
        akt1.contains("/Next 17 0 R") && !akt1.contains("/Prev"),
        "{akt1}"
    );
    assert!(
        akt1.contains("/First 13 0 R /Last 15 0 R /Count 4"),
        "{akt1}"
    );

    let ankunft = item(13);
    assert!(
        ankunft.contains("/Parent 12 0 R") && ankunft.contains("/Next 15 0 R"),
        "{ankunft}"
    );
    assert!(
        ankunft.contains("/First 14 0 R /Last 14 0 R /Count 1"),
        "{ankunft}"
    );

    let scene1 = item(14);
    assert!(
        scene1.contains("/Parent 13 0 R")
            && !scene1.contains("/Next")
            && !scene1.contains("/Count"),
        "{scene1}"
    );

    let nacht = item(15);
    assert!(
        nacht.contains("/Parent 12 0 R /Dest [7 0 R /XYZ 0 649.89 null] /Prev 13 0 R"),
        "{nacht}"
    );
    assert!(
        nacht.contains("/First 16 0 R /Last 16 0 R /Count 1"),
        "{nacht}"
    );
}

#[test]
fn a_section_after_a_section_is_a_sibling_and_the_last_has_no_scene() {
    let pdf = nested();
    let item = |n| object(&pdf, n);

    let akt2 = item(17);
    assert!(
        akt2.contains("/Parent 11 0 R /Dest [9 0 R /XYZ 0 709.89 null] /Prev 12 0 R /Next 19 0 R"),
        "{akt2}"
    );
    assert!(
        akt2.contains("/First 18 0 R /Last 18 0 R /Count 1"),
        "{akt2}"
    );

    // No scene follows the epilogue: the end of the last page, below its last row (5).
    let epilog = item(19);
    assert!(
        epilog.contains("/Parent 11 0 R /Dest [9 0 R /XYZ 0 697.89 null] /Prev 17 0 R"),
        "{epilog}"
    );
}

#[test]
fn a_scene_before_the_first_section_stays_on_top() {
    let mut s = scenes_sheet();
    s.pages[0].lines[1].sections = vec![section(1, "Akt")];
    let pdf = text(&script_pdf(&s));

    // Scene 1 (item 12) and the section (13) are siblings; scene 2 is its child.
    assert!(
        pdf.contains(&format!(
            "/Title {} /Parent 11 0 R",
            utf16("1 INT. LEUCHTTURM – NACHT")
        )),
        "{pdf}"
    );
    assert!(pdf.contains("/Title (Akt) /Parent 11 0 R"), "{pdf}");
    assert!(pdf.contains("/First 14 0 R /Last 15 0 R /Count 2"), "{pdf}");
}

#[test]
fn a_section_title_with_umlauts_is_hex() {
    let mut s = scenes_sheet();
    s.pages[0].lines[0].sections = vec![section(1, "Größe (Ärger)")];
    let pdf = text(&script_pdf(&s));

    assert!(
        pdf.contains(&format!("/Title {} /Parent 11 0 R", utf16("Größe (Ärger)"))),
        "{pdf}"
    );
}

#[test]
fn sections_without_a_scene_are_bookmarks_too() {
    let mut s = sheet();
    s.pages[0].lines[0].scene_number = None;
    s.closing_sections = vec![section(1, "Nur Abschnitt")];
    let pdf = text(&script_pdf(&s));

    assert!(
        pdf.contains("/Title (Nur Abschnitt) /Parent 11 0 R"),
        "{pdf}"
    );
}

/// A mark that does not fit right of the text stands left of it, with or without a scene
/// number: it ends 10 mm before the paper's edge and keeps off the text.
#[test]
fn a_wide_mark_without_a_number_stays_on_the_paper() {
    const MM_PT: f64 = 72.0 / 25.4;

    let mut s = sheet();
    s.paper = Paper::A4;
    s.pages[0].lines[1].revised = Revised::Marked("***");
    let page = &script_sheet_pages(&s)[0];

    let mark = page.texts.iter().find(|t| t.text == "***").unwrap();
    let ends = mark.x_pt + 3.0 * 7.2;
    assert!(ends <= page.width_pt - 10.0 * MM_PT, "ends at {ends}");
    assert!(ends <= 108.0 || mark.x_pt >= 108.0 + 60.0 * 7.2);
}

/// Without a number a mark stays right of the text on A4 unless it is too wide: only `***`
/// does not fit within 10 mm of the edge.
#[test]
fn only_the_widest_mark_moves_left_on_a4() {
    let mut s = sheet();
    s.paper = Paper::A4;
    for (i, mark) in ["*", "**", "***"].into_iter().enumerate() {
        s.pages[0].lines[1].revised = Revised::Marked(mark);
        let page = &script_sheet_pages(&s)[0];
        let at = page.texts.iter().find(|t| t.text == mark).unwrap().x_pt;

        assert_eq!(at > 108.0 + 60.0 * 7.2, i < 2, "{mark} at {at}");
    }
}

/// K-15: one field per highlighted line, as wide as its text and drawn before it.
#[test]
fn a_highlighted_line_has_a_field_under_its_text() {
    let mut s = sheet();
    s.pages[0].lines[1].highlight = Some(0);

    let page = &script_sheet_pages(&s)[0];
    assert_eq!(page.boxes.len(), 1);
    let field = &page.boxes[0];
    // `ANNA` at column 22, row 2.
    assert_eq!(field.x_pt, 108.0 + 22.0 * 7.2);
    assert_eq!(field.y_pt, 72.0 + 2.0 * 12.0);
    assert_eq!((field.width_pt, field.height_pt), (4.0 * 7.2, 12.0));
    assert!(field.holds(field.x_pt, field.y_pt + 10.0));

    let pdf = text(&script_pdf(&s));
    let fill = pdf.find("re f Q").unwrap();
    assert!(fill < pdf.find("(ANNA) Tj").unwrap(), "{pdf}");
}

/// K-15: every figure has a colour of its own; after the last one they start over.
#[test]
fn the_colours_differ_and_start_over() {
    let mut s = sheet();
    s.pages[0].lines = (0..5)
        .map(|i| {
            let mut one = line(i, 10, "Hallo.");
            one.highlight = Some(i);
            one
        })
        .collect();

    let colours: Vec<[u8; 3]> = script_sheet_pages(&s)[0]
        .boxes
        .iter()
        .map(|b| b.color)
        .collect();
    assert_eq!(colours.len(), 5);
    for (i, one) in colours[..4].iter().enumerate() {
        assert!(!colours[..i].contains(one), "{colours:?}");
    }
    assert_eq!(colours[4], colours[0]);
}

fn note(row: usize, text: &str) -> ScriptNote {
    ScriptNote {
        row,
        text: text.into(),
        from: "Page 1, scene 12".into(),
    }
}

fn noted(notes: Vec<ScriptNote>) -> ScriptSheet {
    let mut s = sheet();
    s.notes_title = Some("Notes".into());
    s.scene_numbers = SceneNumbers::Shown;
    s.pages[0].notes = notes;

    s
}

/// The rows of the margin column of a page: texts in the small type.
fn margin(page: &SheetPage) -> Vec<&Placed> {
    page.texts.iter().filter(|t| t.size_pt == 7.0).collect()
}

/// K-17: the set text at 85 %, the note beside its row right of everything set, within 10 mm
/// of the edge, in rows of at least 12 characters; the title page stays.
#[test]
fn a_note_stands_right_of_the_shrunk_text() {
    let mut s = noted(vec![note(2, "Check the light over the whole stage again")]);
    s.title_page.title = "Night".into();
    s.pages[0].lines[0].revised = Revised::Marked("**");

    let pages = script_sheet_pages(&s);

    assert_eq!(pages[0].texts[0].size_pt, 12.0);
    let page = &pages[1];
    let rows = margin(page);
    let set = page.texts.iter().filter(|t| t.size_pt != 7.0);
    let right = set.clone().fold(0.0_f64, |max, t| {
        max.max(t.x_pt + t.text.chars().count() as f64 * 0.6 * t.size_pt)
    });
    assert!(set.clone().all(|t| t.size_pt == 12.0 * 0.85));
    assert_eq!(
        rows[0].baseline_pt,
        (72.0 + 2.0 * 12.0) * 0.85 + 10.0 * 0.85
    );
    assert!(rows[0].x_pt > right);
    assert!(rows.len() > 1);
    assert!(rows
        .iter()
        .all(|t| t.x_pt + t.text.chars().count() as f64 * 4.2 <= page.width_pt - 28.34));
    assert!(rows.iter().any(|t| t.text.chars().count() >= 12));
    let rule = page.boxes.iter().find(|b| b.kind == BoxKind::Rule).unwrap();
    assert!(rule.x_pt > right && rule.x_pt < rows[0].x_pt);
    assert_eq!(pages.len(), 3);
}

/// K-17: notes below each other never overlap; what does not fit ends in `…` and stands
/// whole on pages at the end.
#[test]
fn long_notes_are_cut_and_stand_whole_at_the_end() {
    let long = "word ".repeat(900);
    let s = noted(vec![note(2, &long), note(2, "Short one"), note(3, &long)]);

    let pages = script_sheet_pages(&s);

    let rows = margin(&pages[0]);
    assert!(rows
        .windows(2)
        .all(|w| w[0].baseline_pt + 8.0 < w[1].baseline_pt));
    assert!(rows
        .iter()
        .all(|t| t.baseline_pt < pages[0].height_pt - 60.0));
    assert!(rows.iter().any(|t| t.text.ends_with('…')));
    assert!(rows.iter().any(|t| t.text == "Short one"));

    let end: Vec<&SheetPage> = pages[2..].iter().collect();
    assert!(end.len() > 1);
    assert!(end.iter().all(|p| p.texts[0].text == "Notes"));
    let words: usize = end
        .iter()
        .flat_map(|p| &p.texts)
        .map(|t| t.text.matches("word").count())
        .sum();
    assert_eq!(words, 1800);
    let whole = end.iter().flat_map(|p| &p.texts);
    assert_eq!(whole.filter(|t| t.text == "Page 1, scene 12").count(), 2);
}
