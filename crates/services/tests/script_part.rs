//! A PDF of some scenes or pages of the book, under the numbers it has (K-12).
#![allow(clippy::unwrap_used)]

use std::path::Path;

use klappe_services::{
    HeaderLine, Language, PrintPart, Revisions, SceneNumbers, ScriptPrint, ServiceError, Session,
};

const PRINT: ScriptPrint = ScriptPrint {
    scene_numbers: SceneNumbers::Shown,
    header: HeaderLine::Off,
    language: Language::English,
    revisions: Revisions::Off,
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

/// A book of six scenes on four pages, with a title page.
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
        .check_part(&PrintPart::Sides("Nobody".into()), Language::English)
        .is_err());
    assert!(s
        .check_part(&PrintPart::Scenes("2-3".into()), Language::English)
        .is_ok());
    assert!(s
        .check_part(&PrintPart::Scenes("x".into()), Language::English)
        .is_err());
}
