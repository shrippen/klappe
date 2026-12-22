//! A PDF of some scenes or pages of the book, under the numbers it has (K-12).
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{
    error_text, HeaderLine, Laid, Language, OnOutside, PrintNotes, PrintPart, Revisions,
    SceneNumbers, ScriptPaper, ScriptPrint, ServiceError, Session,
};

const PRINT: ScriptPrint = ScriptPrint {
    scene_numbers: SceneNumbers::Shown,
    header: HeaderLine::Off,
    language: Language::English,
    revisions: Revisions::Off,
    highlight: Vec::new(),
    notes: PrintNotes::Off,
};

/// Rows of action in a scene; one A4 page holds 59 rows, so a scene runs over a page.
const ROWS: usize = 40;

fn scene(number: usize) -> String {
    let lines: Vec<String> = (0..ROWS)
        .map(|i| format!("Scene {number} line {i}."))
        .collect();

    format!(
        "INT. ROOM {number} - DAY #{number}#\n\n{}\n\n",
        lines.join("\n")
    )
}

/// A book of six scenes on five pages, with a title page.
fn session(name: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    let book: String = (1..=6).map(scene).collect();
    s.set_script_text(&format!("Title: Nachtwache\n\n{book}"));

    s
}

fn pdf_of(s: &mut Session, name: &str, part: &PrintPart) -> Result<String, ServiceError> {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.pdf"));
    let _ = std::fs::remove_file(&path);
    s.export_part_pdf(&path, &PRINT, part)?;

    Ok(String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned())
}

/// The page numbers of the whole book that carry `needle`, as printed (`2.`).
fn pages_with(s: &mut Session, needle: &str) -> Vec<String> {
    s.print_pages(&PRINT)
        .iter()
        .filter(|page| page.texts.iter().any(|t| t.text.contains(needle)))
        .filter_map(|page| {
            page.texts
                .iter()
                .find(|t| {
                    t.text.ends_with('.')
                        && t.text.len() <= 3
                        && t.text.starts_with(|c: char| c.is_ascii_digit())
                })
                .map(|t| t.text.clone())
        })
        .collect()
}

#[test]
fn a_scene_list_prints_the_pages_of_those_scenes_under_their_numbers() {
    let mut s = session("part-scenes");
    let on = pages_with(&mut s, "Scene 3 line 5.");
    assert_eq!(on.len(), 1, "{on:?}");

    let pdf = pdf_of(&mut s, "part-scenes", &PrintPart::Scenes("3".into())).unwrap();

    assert!(pdf.contains("Scene 3 line 5."), "{pdf}");
    assert!(!pdf.contains("Scene 1 line 5."), "{pdf}");
    assert!(pdf.contains(&format!("({})", on[0])), "{pdf}");
    // No title page: the book's own prints it.
    assert!(!pdf.contains("(NACHTWACHE) Tj"), "{pdf}");
    // Under its own number, not counted anew.
    assert!(pdf.contains("(3) Tj"), "{pdf}");
}

#[test]
fn a_page_range_prints_exactly_those_pages() {
    let mut s = session("part-pages");
    let all = s.print_pages(&PRINT).len();

    let pdf = pdf_of(&mut s, "part-pages", &PrintPart::Pages("2-3".into())).unwrap();

    assert!(all > 3);
    assert!(pdf.contains("/Count 2"), "{pdf}");
    assert!(pdf.contains("(2.)"), "{pdf}");
    assert!(pdf.contains("(3.)"), "{pdf}");
    assert!(!pdf.contains("(4.)"), "{pdf}");
    assert!(!pdf.contains("(5.)"), "{pdf}");
}

#[test]
fn a_list_the_book_lacks_writes_nothing() {
    let mut s = session("part-unknown");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("part-unknown.pdf");
    let _ = std::fs::remove_file(&path);

    let scenes = s.export_part_pdf(&path, &PRINT, &PrintPart::Scenes("1, 9".into()));
    let pages = s.export_part_pdf(&path, &PRINT, &PrintPart::Pages("3-2".into()));

    assert!(matches!(scenes, Err(ServiceError::UnknownPick(n)) if n == "9"));
    assert!(matches!(pages, Err(ServiceError::BadPick(_))));
    assert!(!path.exists());
}

#[test]
fn sides_go_the_way_of_the_sides_export() {
    let mut s = session("part-sides");
    let text = s.script_text().replace("Scene 2 line 0.", "ANNA\nHallo.");
    s.set_script_text(&text);

    let sides = pdf_of(&mut s, "part-sides", &PrintPart::Sides("Anna".into())).unwrap();

    assert!(sides.contains("Hallo."), "{sides}");
    assert!(!sides.contains("Scene 1 line 5."), "{sides}");
    assert!(s
        .check_part(
            &PrintPart::Sides("Nobody".into()),
            ScriptPaper::A4,
            Language::English
        )
        .is_err());
    assert!(s
        .check_part(
            &PrintPart::Scenes("2-3".into()),
            ScriptPaper::A4,
            Language::English
        )
        .is_ok());
    assert!(s
        .check_part(
            &PrintPart::Scenes("x".into()),
            ScriptPaper::A4,
            Language::English
        )
        .is_err());
}

/// The dialog may choose another paper than the project's: 57 rows are one page of A4 and two
/// of Letter.
#[test]
fn the_check_asks_the_chosen_paper() {
    let mut s = session("part-paper");
    let rows: Vec<String> = (0..56).map(|i| format!("Row {i}.")).collect();
    s.set_script_text(&format!("INT. ROOM - DAY\n\n{}\n", rows.join("\n")));
    let second = PrintPart::Pages("2".into());

    let a4 = s.check_part(&second, ScriptPaper::A4, Language::English);
    let letter = s.check_part(&second, ScriptPaper::Letter, Language::English);

    assert!(matches!(a4, Err(ServiceError::UnknownPick(_))), "{a4:?}");
    assert!(letter.is_ok(), "{letter:?}");
}

/// The window shows the scene lengths of the last layout: a check must not make a new one
/// behind its back.
#[test]
fn the_check_keeps_the_layout() {
    let mut s = session("part-layout");
    s.paginate(Language::English);
    let longer = format!("{}{}", s.script_text(), scene(7));
    s.set_script_text(&longer);

    s.check_part(
        &PrintPart::Scenes("7".into()),
        ScriptPaper::A4,
        Language::English,
    )
    .unwrap();

    assert_eq!(s.paginate_if_changed(Language::English), Laid::Anew);
}

/// A sheet for struck pages belongs to no scene, also not to the first.
#[test]
fn struck_pages_go_with_no_scene() {
    let mut s = session("part-struck");
    let book: String = (1..=6).map(scene).collect();
    s.set_script_text(&book);
    s.lock_version("Drehfassung", Language::English, OnOutside::Ask)
        .unwrap();
    let cut: String = [1, 2, 6].into_iter().map(scene).collect();
    s.set_script_text(&cut);
    assert!(s
        .print_pages(&PRINT)
        .iter()
        .any(|p| p.texts.iter().any(|t| t.text.contains("OMITTED"))));

    let pdf = pdf_of(&mut s, "part-struck", &PrintPart::Scenes("1".into())).unwrap();

    assert!(pdf.contains("Scene 1 line 5."), "{pdf}");
    assert!(!pdf.contains("OMITTED"), "{pdf}");
}

/// A speaker typed but not saved has sides, so the dialog offers it.
#[test]
fn sides_offer_a_figure_typed_but_not_saved() {
    let mut s = session("part-typed");
    let text = s.script_text().replace(
        "Scene 2 line 0.",
        "ANNA\nHallo.\n\nBERT\nJa.\n\nANNA (V.O.)\nNein.",
    );
    s.set_script_text(&text);

    let offered = s.sides_figures();

    assert_eq!(
        offered,
        [("ANNA".to_owned(), 2), ("BERT".to_owned(), 1)],
        "{offered:?}"
    );
}

/// Pages changed outside the part asked for: the book has changed pages, the part has none.
#[test]
fn a_part_without_a_changed_page_says_so() {
    let mut s = session("part-unchanged");
    s.lock_version("Drehfassung", Language::English, OnOutside::Ask)
        .unwrap();
    let text = s.script_text().replace("Scene 6 line 30.", "Changed.");
    s.set_script_text(&text);
    let print = ScriptPrint {
        revisions: Revisions::ChangedPages,
        ..PRINT
    };
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("part-unchanged.pdf");

    let refused = s
        .export_part_pdf(&path, &print, &PrintPart::Scenes("1".into()))
        .unwrap_err();

    assert_eq!(
        error_text(Language::English, &refused),
        "No selected page has changed since the locked version."
    );
}
