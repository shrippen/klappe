//! The colour of each page's revision as a strip at its right side (K-52).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    error_text, Language, OnOutside, PageLines, PrintOrder, PrintPart, RevisionStrip, Revisions,
    SceneNumbers, ScriptPaper, ScriptPrint, ScriptSetup, ServiceError, Session, SheetPage,
};

/// Kante's revision colours of the papers (`palette.json`).
const BLUE: [u8; 3] = [0x6e, 0x9d, 0xf0];
/// `BLUE` as the PDF sets it.
const BLUE_FILL: &str = "0.43 0.62 0.94 rg";
const PINK: [u8; 3] = [0xf5, 0x8f, 0xb5];
const YELLOW: [u8; 3] = [0xf2, 0xdc, 0x4a];

/// Rows of action in a scene; with the break after it, a scene is one A4 page.
const ROWS: usize = 40;

fn scene(number: usize, rows: usize) -> String {
    let lines: Vec<String> = (0..rows)
        .map(|i| format!("Scene {number} line {i}."))
        .collect();

    format!(
        "INT. ROOM {number} - DAY\n\n{}\n\n===\n\n",
        lines.join("\n")
    )
}

fn dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

fn session(name: &str, scenes: &[usize]) -> Session {
    let _ = std::fs::remove_dir_all(dir(name));
    let mut s = Session::create(&dir(name), "Nachtwache", Language::English).unwrap();
    s.set_script_text(&scenes.iter().map(|&n| scene(n, ROWS)).collect::<String>());

    s
}

fn lock(s: &mut Session, name: &str) {
    s.lock_version(name, Language::English, OnOutside::Ask)
        .unwrap();
}

fn change(s: &mut Session, from: &str, to: &str) {
    let text = s.script_text().replace(from, to);

    s.set_script_text(&text);
}

fn strip_print() -> ScriptPrint {
    ScriptPrint {
        revision_strip: RevisionStrip::On,
        ..Default::default()
    }
}

/// Per page: its first action line or notice, and the colour of its strip.
fn strips(pages: &[SheetPage]) -> Vec<(String, Option<[u8; 3]>)> {
    pages
        .iter()
        .map(|page| {
            let name = page
                .texts
                .iter()
                .find(|t| t.text.starts_with("Scene") || t.text.contains("OMITTED"))
                .map(|t| t.text.clone())
                .unwrap_or_default();

            (name, page.boxes.first().map(|b| b.color))
        })
        .collect()
}

fn colors(s: &mut Session) -> Vec<Option<[u8; 3]>> {
    strips(&s.print_pages(&strip_print()))
        .into_iter()
        .map(|(_, color)| color)
        .collect()
}

#[test]
fn without_a_locked_version_no_page_has_a_strip() {
    let mut s = session("strip-none", &[1, 2]);

    assert_eq!(colors(&mut s), [None, None]);
}

#[test]
fn each_page_has_the_colour_of_the_youngest_revision_that_changed_it() {
    let mut s = session("strip-three", &[1, 2, 3, 4, 5]);
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");
    change(&mut s, "Scene 3 line 3.", "Blue 3.");
    lock(&mut s, "Blue");
    change(&mut s, "Scene 3 line 4.", "Pink 3.");
    lock(&mut s, "Pink");
    change(&mut s, "Scene 4 line 4.", "Yellow 4.");

    assert_eq!(
        colors(&mut s),
        [None, Some(BLUE), Some(PINK), Some(YELLOW), None]
    );
}

#[test]
fn without_unlocked_changes_the_locked_colours_stay() {
    let mut s = session("strip-locked", &[1, 2]);
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");
    lock(&mut s, "Blue");

    assert_eq!(colors(&mut s), [None, Some(BLUE)]);
}

#[test]
fn a_page_added_between_two_has_the_colour_that_added_it() {
    let mut s = session("strip-a-page", &[1, 2, 3]);
    lock(&mut s, "White");
    let more = format!("Scene 1 line 39.\n{}", "More text.\n".repeat(30));
    change(&mut s, "Scene 1 line 39.\n", &more);
    lock(&mut s, "Blue");
    change(&mut s, "Scene 3 line 3.", "Pink 3.");

    let pages = s.print_pages(&strip_print());
    let added = pages
        .iter()
        .find(|p| p.texts.iter().any(|t| t.text == "1A."))
        .unwrap();

    assert_eq!(added.boxes.first().map(|b| b.color), Some(BLUE));
    assert_eq!(colors(&mut s).last(), Some(&Some(PINK)));
}

#[test]
fn a_sheet_of_struck_pages_has_the_colour_that_struck_them() {
    let mut s = session("strip-struck", &[1, 2, 3]);
    lock(&mut s, "White");
    let text = s.script_text().to_owned();
    let (from, to) = (
        text.find("INT. ROOM 2").unwrap(),
        text.find("INT. ROOM 3").unwrap(),
    );
    s.set_script_text(&format!("{}{}", &text[..from], &text[to..]));
    lock(&mut s, "Blue");
    change(&mut s, "Scene 3 line 3.", "Pink 3.");

    let got = strips(&s.print_pages(&strip_print()));

    assert_eq!(
        got,
        [
            ("Scene 1 line 0.".to_owned(), None),
            ("OMITTED".to_owned(), Some(BLUE)),
            ("Scene 3 line 0.".to_owned(), Some(PINK)),
        ]
    );
}

#[test]
fn the_strip_stays_off_unless_asked_and_off_sides_and_title_page() {
    let mut s = session("strip-off", &[1, 2]);
    s.set_script_text(&format!("Title: Nachtwache\n\n{}", s.script_text()));
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");

    let plain = s.print_pages(&ScriptPrint::default());
    let with = s.print_pages(&strip_print());

    assert!(plain.iter().all(|p| p.boxes.is_empty()));
    assert!(with[0].boxes.is_empty(), "title page");
    assert!(!with[2].boxes.is_empty());
}

#[test]
fn a_print_of_changed_pages_has_the_strip_and_marks_keep_clear_of_it() {
    let mut s = session("strip-changed", &[1, 2]);
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");
    let print = ScriptPrint {
        revisions: Revisions::ChangedPages,
        scene_numbers: SceneNumbers::Shown,
        ..strip_print()
    };

    let pages = s.print_pages(&print);

    assert_eq!(pages.len(), 1);
    let strip = &pages[0].boxes[0];
    let mark = pages[0].texts.iter().find(|t| t.text == "**").unwrap();
    assert!(mark.x_pt + 2.0 * 7.2 <= strip.x_pt || mark.x_pt > strip.x_pt + strip.width_pt);
}

#[test]
fn a_missing_text_of_an_older_version_is_an_error() {
    let mut s = session("strip-missing", &[1]);
    lock(&mut s, "White");
    lock(&mut s, "Blue");
    let id = s.versions()[0].id.clone();
    std::fs::remove_file(dir("strip-missing").join(format!("drehbuch/fassungen/{id}.fountain")))
        .unwrap();
    let out = dir("strip-missing").join("out.pdf");

    let result = s.export_script_pdf(&out, &strip_print());

    assert!(matches!(result, Err(ServiceError::Store(_))), "{result:?}");
    assert!(!out.exists());
}

/// Page 2 starts inside the long paragraph.
fn split_book() -> String {
    let short: Vec<String> = (0..42).map(|i| format!("Short {i}.")).collect();
    let long: Vec<String> = (1..=40)
        .map(|i| format!("Sentence {i:02} goes on here."))
        .collect();

    format!(
        "INT. ROOM - DAY\n\n{}\n\n{}\n\nEnd.\n",
        short.join("\n"),
        long.join(" ")
    )
}

/// The paragraph moves whole to page 2: page 1 loses its start, so both sheets are new.
#[test]
fn a_page_that_loses_part_of_a_paragraph_is_changed() {
    for (name, sentence) in [("strip-split-1", "01"), ("strip-split-39", "39")] {
        let mut s = session(name, &[]);
        s.set_script_text(&split_book());
        lock(&mut s, "White");
        assert!(
            s.versions()[0].pages[1].offset > 0,
            "page 2 starts inside a line"
        );
        change(
            &mut s,
            &format!("Sentence {sentence} goes"),
            "Sentence changed goes",
        );

        assert_eq!(colors(&mut s), [Some(BLUE), Some(BLUE)], "{sentence}");

        let changed = ScriptPrint {
            revisions: Revisions::ChangedPages,
            ..Default::default()
        };
        assert_eq!(s.print_pages(&changed).len(), 2, "{sentence}");
    }
}

/// Without a change a page cut inside a paragraph stays as it was.
#[test]
fn a_page_starting_inside_a_paragraph_is_unchanged_without_an_edit() {
    let mut s = session("strip-split-same", &[]);
    s.set_script_text(&split_book());
    lock(&mut s, "White");
    lock(&mut s, "Blue");
    change(&mut s, "End.", "The end.");

    assert_eq!(colors(&mut s), [None, Some(PINK)]);
}

/// Locks `count` versions, changing scene 2 before each but the first, then once more.
fn rounds(s: &mut Session, count: usize) {
    lock(s, "v1");
    for i in 2..=count {
        change(s, &format!("Round {}.", i - 1), &format!("Round {i}."));
        lock(s, &format!("v{i}"));
    }
}

fn names(pages: &[SheetPage]) -> Vec<Vec<String>> {
    pages
        .iter()
        .map(|page| {
            page.texts
                .iter()
                .map(|t| t.text.clone())
                .filter(|t| {
                    ["Blue", "Blau", "White", "Weiß", "Pink", "Blue 2", "White 2"].contains(&&**t)
                })
                .collect()
        })
        .collect()
}

#[test]
fn the_sheet_names_its_revision_with_the_round() {
    let mut s = session("strip-rounds", &[1, 2]);
    change(&mut s, "Scene 2 line 3.", "Round 1.");
    rounds(&mut s, 10);

    let tenth = s.print_pages(&strip_print());

    assert_eq!(names(&tenth), [vec![], vec!["White 2".to_owned()]]);
    // Grey, or it could not be seen on white paper.
    assert_eq!(tenth[1].boxes[0].color, [0x71, 0x71, 0x71]);

    change(&mut s, "Round 10.", "Round 11.");
    assert_eq!(
        names(&s.print_pages(&strip_print())),
        [vec![], vec!["Blue 2".to_owned()]]
    );
}

/// A character of 12 pt Courier, and how far it reaches above and below the baseline.
const CHAR_PT: f64 = 7.2;
const ASCENDER_PT: f64 = 7.5;
const DESCENDER_PT: f64 = 1.9;
/// 10 mm: how close to the paper's edge a printer reaches.
const EDGE_PT: f64 = 28.3;

#[test]
fn the_name_is_printable_and_touches_nothing() {
    for (dir, paper) in [
        ("strip-name-a4", ScriptPaper::A4),
        ("strip-name-letter", ScriptPaper::Letter),
    ] {
        let mut s = session(dir, &[1, 2]);
        s.set_script_setup(ScriptSetup {
            paper,
            ..s.project().script
        });
        let full = "A long field of the head or foot".to_owned();
        s.keep_page_lines(
            Language::English,
            PageLines {
                top_left: full.clone(),
                top_center: full.clone(),
                top_right: full.clone(),
                bottom_left: full.clone(),
                bottom_center: full.clone(),
                bottom_right: full,
                first_page: true,
            },
        )
        .unwrap();
        lock(&mut s, "White");
        change(&mut s, "Scene 2 line 3.", "Blue 2.");
        let print = ScriptPrint {
            revisions: Revisions::On,
            scene_numbers: SceneNumbers::Shown,
            ..strip_print()
        };

        let page = s.print_pages(&print).remove(1);

        let at = page.texts.iter().position(|t| t.text == "Blue").unwrap();
        let name = &page.texts[at];
        let span = |t: &klappe_services::Placed| {
            let end = t.x_pt + t.text.chars().count() as f64 * CHAR_PT;
            (
                t.x_pt,
                end,
                t.baseline_pt - ASCENDER_PT,
                t.baseline_pt + DESCENDER_PT,
            )
        };
        let (left, right, top, bottom) = span(name);
        assert!(top >= EDGE_PT && right <= page.width_pt - EDGE_PT);
        assert!(right <= page.boxes[0].x_pt);
        for (i, other) in page.texts.iter().enumerate().filter(|(i, _)| *i != at) {
            let (l, r, t, b) = span(other);
            let apart = r <= left || l >= right || b <= top || t >= bottom;
            assert!(apart, "{i}: {} touches the name", other.text);
        }
    }
}

#[test]
fn a_version_without_pages_is_named() {
    let mut s = session("strip-no-pages", &[1]);
    lock(&mut s, "Drehfassung");
    let file = dir("strip-no-pages").join("drehbuch/fassungen.toml");
    let list = std::fs::read_to_string(&file).unwrap();
    let cut = list.find("[[fassung.seiten]]").unwrap();
    std::fs::write(&file, &list[..cut]).unwrap();
    let mut s = Session::open(&dir("strip-no-pages")).unwrap();

    let error = s
        .export_script_pdf(&dir("strip-no-pages").join("out.pdf"), &strip_print())
        .unwrap_err();

    assert_eq!(
        error_text(Language::German, &error),
        "Fassung „Drehfassung“ hat keine festen Seiten. Ohne Farbstreifen drucken."
    );
}

/// The print dialog's order: the preview shows the pages the file has (D-81).
#[test]
fn the_preview_has_the_strips_of_the_file() {
    let mut s = session("strip-preview", &[1, 2]);
    lock(&mut s, "White");
    change(&mut s, "Scene 2 line 3.", "Blue 2.");

    for (revisions, colored) in [
        (Revisions::On, vec![None, Some(BLUE)]),
        (Revisions::ChangedPages, vec![Some(BLUE)]),
    ] {
        let mut order = PrintOrder {
            print: ScriptPrint {
                revisions,
                ..strip_print()
            },
            part: PrintPart::Book,
            paper: ScriptPaper::A4,
            lines: None,
            recipients: Vec::new(),
        };

        let preview = s.preview_pages(&order).unwrap();

        let found: Vec<_> = strips(&preview).into_iter().map(|(_, c)| c).collect();
        assert_eq!(found, colored);
        let file = dir("strip-preview").with_extension("pdf");
        s.export_order(&file, &order).unwrap();
        let pdf = String::from_utf8_lossy(&std::fs::read(&file).unwrap()).into_owned();
        assert!(pdf.contains(&format!("/Count {}", preview.len())), "{pdf}");
        // The PDF encodes other characters in one byte.
        let texts = preview.iter().flat_map(|p| &p.texts);
        for text in texts.filter(|t| t.text.is_ascii()) {
            assert!(pdf.contains(&format!("({})", text.text)), "{}", text.text);
        }
        // One strip, on the changed page, named beside it.
        assert_eq!(pdf.matches(BLUE_FILL).count(), 1, "{pdf}");
        assert!(pdf.contains("(Blue)"), "{pdf}");

        order.print.revision_strip = RevisionStrip::Off;
        let plain = s.preview_pages(&order).unwrap();
        assert!(plain.iter().all(|p| p.boxes.is_empty()));
    }
}
