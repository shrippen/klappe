//! The head and foot of the screenplay PDF (K-38): what prints where, what the placeholders
//! say on each page, and how the project keeps them.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    Existing, Language, OnOutside, PageLines, PrintOrder, PrintPart, ProjectEdit, ScriptPrint,
    Session, SheetPage, Venue,
};

/// The head's baseline, and the foot's on A4, in points from the top.
const HEAD_PT: f64 = 46.0;
const BELOW_TEXT_PT: f64 = 790.0;

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

/// A scene of `rows` rows of action under a heading with `number`.
fn scene(number: &str, rows: usize) -> String {
    let lines: Vec<String> = (0..rows).map(|i| format!("Line {i}.")).collect();

    format!("INT. ROOM - DAY #{number}#\n\n{}\n\n", lines.join("\n"))
}

/// Three pages of A4: scene 1 runs onto page 2, scene 2 onto page 3.
fn session(name: &str) -> (PathBuf, Session) {
    let dir = folder(name);
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(&format!("{}{}", scene("1", 60), scene("2", 60)));

    (dir, s)
}

/// The texts of a page's head and foot, top before bottom, left to right.
fn lines_of(page: &SheetPage) -> Vec<String> {
    let in_margin = |y: f64| y == HEAD_PT || y > BELOW_TEXT_PT;

    page.texts
        .iter()
        .filter(|t| in_margin(t.baseline_pt))
        .map(|t| t.text.clone())
        .collect()
}

/// Puts head and foot into the project, as `language` words them.
fn keep_lines(s: &mut Session, language: Language, lines: PageLines) {
    s.keep_page_lines(language, lines).unwrap();
}

/// The window's way: the print dialog's output keeps the lines.
fn print_with(s: &mut Session, dir: &Path, language: Language, lines: PageLines) {
    let order = PrintOrder {
        print: ScriptPrint {
            language,
            ..ScriptPrint::default()
        },
        part: PrintPart::Book,
        paper: s.project().script.paper,
        lines: Some(lines),
        recipients: Vec::new(),
    };
    s.export_order(&dir.join("lines.pdf"), &order).unwrap();
}

fn margins(s: &mut Session, print: &ScriptPrint) -> Vec<Vec<String>> {
    s.print_pages(print).iter().map(lines_of).collect()
}

/// The default prints what was printed before there were fields: the number from page 2.
#[test]
fn the_default_is_the_page_number_from_page_two() {
    let (_, mut s) = session("lines-default");

    let pages = s.print_pages(&ScriptPrint::default());

    assert_eq!(
        pages.iter().map(lines_of).collect::<Vec<_>>(),
        [vec![], vec!["2.".to_owned()], vec!["3.".to_owned()]]
    );
    // Right of the text: 540 pt less two columns.
    let number = pages[1].texts.iter().find(|t| t.text == "2.").unwrap();
    assert_eq!((number.x_pt, number.baseline_pt), (525.6, HEAD_PT));
}

#[test]
fn every_placeholder_is_filled_for_its_page() {
    let (_, mut s) = session("lines-filled");
    keep_lines(
        &mut s,
        Language::English,
        PageLines {
            top_left: "{title} {x}".into(),
            top_right: "{page}/{pages}".into(),
            bottom_left: "Scene {scene}".into(),
            first_page: true,
            ..PageLines::default()
        },
    );

    let got = margins(&mut s, &ScriptPrint::default());

    let want =
        |page: &str, scene: &str| ["Nachtwache {x}", page, scene].map(str::to_owned).to_vec();
    assert_eq!(
        got,
        [
            want("1/3", "Scene 1"),
            // Page 2 goes on with scene 1, page 3 with scene 2.
            want("2/3", "Scene 1"),
            want("3/3", "Scene 2"),
        ]
    );
}

#[test]
fn a_part_keeps_the_numbers_of_the_book_and_sides_their_own_head() {
    let dir = folder("lines-part");
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    let talk = "ANNA\nHallo.\n\n";
    s.set_script_text(&format!("{}{}{talk}", scene("1", 60), scene("2", 60)));
    keep_lines(
        &mut s,
        Language::English,
        PageLines {
            bottom_left: "{page} of {pages}".into(),
            ..PageLines::default()
        },
    );
    let out = dir.join("part.pdf");
    let pdf = |s: &mut Session, part: &PrintPart| {
        s.export_part_pdf(&out, &ScriptPrint::default(), part)
            .unwrap();
        String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned()
    };

    let part = pdf(&mut s, &PrintPart::Pages("3".into()));
    assert!(
        part.contains("(3 of 3) Tj") && part.contains("(3.) Tj"),
        "{part}"
    );

    let sides = pdf(&mut s, &PrintPart::Sides("ANNA".into()));
    assert!(
        sides.contains("(ANNA) Tj") && !sides.contains(" of "),
        "{sides}"
    );
}

#[test]
fn the_version_is_the_locked_one_else_the_draft_date() {
    let (_, mut s) = session("lines-version");
    let text = format!("Title: Turm\nDraft date: Entwurf 3\n\n{}", scene("1", 3));
    s.set_script_text(&text);
    keep_lines(
        &mut s,
        Language::English,
        PageLines {
            top_left: "{title}, {version}".into(),
            first_page: true,
            ..PageLines::default()
        },
    );

    let page = |s: &mut Session| margins(s, &ScriptPrint::default())[1][0].clone();
    assert_eq!(page(&mut s), "Turm, Entwurf 3");

    s.save(OnOutside::Ask).unwrap();
    s.lock_version("Drehfassung", Language::English, OnOutside::Ask)
        .unwrap();
    assert_eq!(page(&mut s), "Turm, Drehfassung (White)");
}

/// A version's name is printed as it is, also where it looks like a placeholder.
#[test]
fn braces_in_a_version_name_stay() {
    let (_, mut s) = session("lines-version-braces");
    keep_lines(
        &mut s,
        Language::English,
        PageLines {
            top_left: "{version}".into(),
            first_page: true,
            ..PageLines::default()
        },
    );
    s.save(OnOutside::Ask).unwrap();
    s.lock_version("Cut {color}", Language::English, OnOutside::Ask)
        .unwrap();

    let head = margins(&mut s, &ScriptPrint::default())[0][0].clone();

    assert_eq!(head, "Cut {color} (White)");
}

/// The foot `{page}/{pages}` of every page, the first too.
fn count_foot(s: &mut Session) {
    keep_lines(
        s,
        Language::English,
        PageLines {
            bottom_left: "{page}/{pages}".into(),
            top_right: String::new(),
            first_page: true,
            ..PageLines::default()
        },
    );
}

fn feet(s: &mut Session) -> Vec<String> {
    let pages = margins(s, &ScriptPrint::default());

    pages.into_iter().map(|mut p| p.remove(0)).collect()
}

/// Locked pages keep their labels, so the total is the last label, not the number of sheets.
#[test]
fn the_total_of_locked_pages_is_the_last_label() {
    let (_, mut s) = session("lines-locked-total");
    let scenes =
        |from: &[u32]| -> String { from.iter().map(|n| scene(&n.to_string(), 80)).collect() };
    s.set_script_text(&scenes(&[1, 2, 3, 4, 5]));
    count_foot(&mut s);
    s.save(OnOutside::Ask).unwrap();
    s.lock_version("Drehfassung", Language::English, OnOutside::Ask)
        .unwrap();
    let locked = feet(&mut s);
    let last = locked.len();
    assert_eq!(locked[last - 1], format!("{last}/{last}"));

    // Scenes 3 and 4 struck: fewer sheets, the same last label.
    s.set_script_text(&scenes(&[1, 2, 5]));
    let struck = feet(&mut s);
    assert!(struck.len() < last, "{struck:?}");
    assert_eq!(
        struck[struck.len() - 1],
        format!("{last}/{last}"),
        "{struck:?}"
    );

    // A part of the book counts as the whole.
    let one = margins(&mut s, &ScriptPrint::default());
    assert!(
        one.iter().all(|p| p[0].ends_with(&format!("/{last}"))),
        "{one:?}"
    );
    let path = s.dir().join("part.pdf");
    s.export_part_pdf(
        &path,
        &ScriptPrint::default(),
        &PrintPart::Pages("2".into()),
    )
    .unwrap();
    let pdf = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
    assert!(pdf.contains(&format!("(2/{last}) Tj")), "{pdf}");

    // The book grown at its end ends on a page with a letter.
    s.set_script_text(&format!("{}{}", scenes(&[1, 2, 3, 4, 5]), scene("6", 80)));
    let grown = feet(&mut s);
    let end = grown[grown.len() - 1].split('/').collect::<Vec<_>>();
    assert_eq!(end[0], end[1], "{grown:?}");
    assert!(end[0].ends_with(char::is_alphabetic), "{grown:?}");
}

/// A title page of several lines, with marks and a note, is one plain line in head and foot.
#[test]
fn title_and_draft_date_are_one_plain_line() {
    let (_, mut s) = session("lines-plain");
    s.set_script_text(&format!(
        "Title:\n    **DER TURM**\n    Teil zwei\nDraft date:\n    _Entwurf_ [[neu]]\n    drei\n\n{}",
        scene("1", 3)
    ));
    keep_lines(
        &mut s,
        Language::English,
        PageLines {
            top_left: "{title}".into(),
            bottom_left: "{version}".into(),
            top_right: String::new(),
            first_page: true,
            ..PageLines::default()
        },
    );

    // The first page of text comes after the title page.
    let lines = margins(&mut s, &ScriptPrint::default())[1].clone();

    assert_eq!(lines, ["DER TURM Teil zwei", "Entwurf drei"]);
}

#[test]
fn the_date_is_the_day_of_the_print() {
    let (_, mut s) = session("lines-date");
    keep_lines(
        &mut s,
        Language::German,
        PageLines {
            bottom_right: "{datum}".into(),
            ..PageLines::default()
        },
    );

    let date = margins(&mut s, &ScriptPrint::default())[1][1].clone();

    assert_eq!(date.len(), "2026-12-22".len(), "{date}");
    assert!(date.starts_with("20"), "{date}");
}

#[test]
fn the_project_keeps_the_lines_in_the_words_of_the_file() {
    let (dir, mut s) = session("lines-kept");
    let header = || std::fs::read_to_string(dir.join("projekt.toml")).unwrap();
    s.save(OnOutside::Ask).unwrap();
    assert!(!header().contains("page_lines"), "{}", header());

    let shown = PageLines {
        top_left: "{titel} {szene}".into(),
        top_right: String::new(),
        ..PageLines::default()
    };
    print_with(&mut s, &dir, Language::German, shown.clone());
    s.save(OnOutside::Ask).unwrap();

    assert!(
        header().contains("top_left = \"{title} {scene}\""),
        "{}",
        header()
    );
    let again = Session::open(&dir).unwrap();
    assert_eq!(again.page_lines(Language::German), shown);
    assert_eq!(
        again.page_lines(Language::English).top_left,
        "{title} {scene}"
    );
}

/// Watermark (K-16), highlight field (K-15), head and foot stand on one page together, also in
/// each recipient's PDF.
#[test]
fn watermark_field_head_and_foot_share_a_page() {
    let dir = folder("lines-together");
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text("INT. SAAL - DAY\n\nANNA\nHallo.\n");
    keep_lines(
        &mut s,
        Language::English,
        PageLines {
            top_left: "CONFIDENTIAL".into(),
            bottom_right: "END {page}".into(),
            first_page: true,
            ..PageLines::default()
        },
    );
    let print = ScriptPrint {
        watermark: Some("Alma Ostwald".into()),
        highlight: vec!["ANNA".into()],
        ..ScriptPrint::default()
    };

    let pages = s.print_pages(&print);

    assert_eq!(pages.len(), 1);
    let mark = pages[0].watermark.as_ref().map(|w| w.text.as_str());
    assert_eq!(mark, Some("Alma Ostwald"));
    assert!(!pages[0].boxes.is_empty());
    assert_eq!(lines_of(&pages[0]), ["CONFIDENTIAL", "1.", "END 1"]);

    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let names = ["Alma Ostwald", "Zora Quandt"].map(str::to_owned);
    let job = (&print, &PrintPart::Book);
    let written = s
        .export_recipient_pdfs(&out, &names, job, Existing::Keep)
        .unwrap();

    assert_eq!(written.len(), names.len());
    for (path, name) in written.iter().zip(&names) {
        let pdf = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        for want in [name.as_str(), "CONFIDENTIAL", "END 1"] {
            assert!(pdf.contains(&format!("({want}) Tj")), "{want}: {pdf}");
        }
        assert!(pdf.contains(" re f Q"), "{pdf}");
    }
}

/// A setting, as the paper: undoing an edit keeps the lines.
#[test]
fn undo_keeps_the_lines() {
    let (dir, mut s) = session("lines-undo");
    s.edit_project(ProjectEdit::AddLocation {
        name: "Turm".into(),
        venue: Venue::Indoor,
        width_m: 8.0,
        depth_m: 5.5,
        wall_height_m: 2.6,
        site: None,
    })
    .unwrap();
    let lines = PageLines {
        top_left: "bleibt".into(),
        ..PageLines::default()
    };
    print_with(&mut s, &dir, Language::English, lines.clone());

    s.undo();

    assert_eq!(s.page_lines(Language::English), lines);
}
