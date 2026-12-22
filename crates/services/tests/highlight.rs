//! Speeches highlighted in the screenplay PDF (K-15).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::{Character, FigureColor, Project};
use klappe_services::{
    HeaderLine, Language, PrintNotes, PrintPart, Revisions, SceneNumbers, ScriptPrint,
    ServiceError, Session, SheetPage,
};

/// Anna speaks as ANNA (V.O.) and by her other name, Bert beside her in a dual dialogue.
const BOOK: &str = "INT. SAAL – TAG\n\nANNA (V.O.)\n(leise)\nHallo.\n\nCARL\nWer ruft?\n\n\
INT. HOF – TAG\n\nANNI\nIch.\n\nBERT ^\nDu nicht.\n\nDer Hof ist leer.\n\n\
INT. KELLER – NACHT\n\nCARL\nStill.\n";

fn character(id: &str, name: &str, aliases: &[&str]) -> Character {
    Character {
        id: id.into(),
        name: name.into(),
        short: name[..1].into(),
        color: FigureColor::Red,
        aliases: aliases.iter().map(|a| (*a).into()).collect(),
        ..Default::default()
    }
}

fn open(name: &str, book: &str) -> Session {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = Project::new("Test");
    project.characters = vec![
        character("anna", "Anna", &["ANNI"]),
        character("bert", "Bert", &[]),
        character("dora", "Dora", &[]),
    ];
    klappe_store::save(&dir, &project, Some(book)).unwrap();

    Session::open(&dir).unwrap()
}

fn print(names: &[&str]) -> ScriptPrint {
    ScriptPrint {
        scene_numbers: SceneNumbers::Shown,
        header: HeaderLine::Off,
        language: Language::German,
        revisions: Revisions::Off,
        highlight: names.iter().map(|n| (*n).into()).collect(),
        notes: PrintNotes::Off,
    }
}

/// The texts that stand on a field, page by page, each with its colour.
fn shaded(pages: &[SheetPage]) -> Vec<(usize, String, [u8; 3])> {
    let mut out = Vec::new();
    for (n, page) in pages.iter().enumerate() {
        for text in &page.texts {
            let field = page
                .boxes
                .iter()
                .find(|b| b.holds(text.x_pt, text.baseline_pt));
            if let Some(field) = field {
                out.push((n, text.text.clone(), field.color));
            }
        }
    }

    out
}

fn words(pages: &[SheetPage]) -> Vec<String> {
    shaded(pages).into_iter().map(|(_, text, _)| text).collect()
}

fn out(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.pdf"));
    let _ = std::fs::remove_file(&path);

    path
}

#[test]
fn name_parenthetical_and_dialogue_of_the_figure_are_highlighted() {
    let mut s = open("highlight-anna", BOOK);

    let pages = s.print_pages(&print(&["anna"]));

    assert_eq!(
        words(&pages),
        ["ANNA (V.O.)", "(leise)", "Hallo.", "ANNI", "Ich."]
    );
}

#[test]
fn each_figure_has_its_colour_also_in_a_dual_dialogue() {
    let mut s = open("highlight-two", BOOK);

    // ANNI is Anna again: no second colour for her.
    let found = shaded(&s.print_pages(&print(&["Bert", "Anna", "ANNI"])));

    let colour = |word: &str| found.iter().find(|f| f.1 == word).unwrap().2;
    assert_ne!(colour("Ich."), colour("Du nicht."));
    assert_eq!(colour("Ich."), colour("Hallo."));
    assert!(found.iter().all(|f| f.1 != "Still."));
}

#[test]
fn the_repeated_name_after_a_page_break_is_highlighted_and_more_is_not() {
    let speech: String = (0..90)
        .map(|i| format!("Satz Nummer {i} steht hier. "))
        .collect();
    let book = format!("INT. SAAL – TAG\n\nANNA\n{speech}\n");
    let mut s = open("highlight-long", &book);

    let pages = s.print_pages(&print(&["Anna"]));

    assert_eq!(pages.len(), 2);
    let found = words(&pages);
    assert!(found.contains(&"ANNA (FORTS.)".to_owned()), "{found:?}");
    assert!(!found.contains(&"(WEITER)".to_owned()), "{found:?}");
}

#[test]
fn a_part_and_sides_are_highlighted_too() {
    let mut s = open("highlight-part", BOOK);

    let path = out("highlight-part");
    let part = PrintPart::Scenes("3".into());
    s.export_part_pdf(&path, &print(&["Carl"]), &part).unwrap();
    assert!(std::fs::read(&path)
        .unwrap()
        .windows(6)
        .any(|w| w == b"re f Q"));

    // Carl does not speak in Bert's sides; that is no error.
    let path = out("highlight-sides");
    s.export_sides_pdf(&path, "Bert", &print(&["Carl"]))
        .unwrap();
    assert!(!std::fs::read(&path)
        .unwrap()
        .windows(6)
        .any(|w| w == b"re f Q"));
    s.export_sides_pdf(&path, "Bert", &print(&["Bert"]))
        .unwrap();
    assert!(std::fs::read(&path)
        .unwrap()
        .windows(6)
        .any(|w| w == b"re f Q"));
}

#[test]
fn a_name_that_does_not_speak_is_refused() {
    let mut s = open("highlight-none", BOOK);
    let path = out("highlight-none");

    let silent = s.export_script_pdf(&path, &print(&["Dora"]));
    assert!(matches!(silent, Err(ServiceError::NoDialogue(n)) if n == "Dora"));
    let unknown = s.export_sides_pdf(&path, "Anna", &print(&["Emil"]));
    assert!(matches!(unknown, Err(ServiceError::NoCharacter(n)) if n == "Emil"));
    assert!(!path.exists());
}

/// Lyrics after a figure's speech are still its own, as far as the next cue or action.
#[test]
fn lyrics_after_the_speech_are_highlighted() {
    let book = "INT. SAAL – TAG\n\nANNA\nHallo.\n\n~Ein Lied\n\nSie geht.\n\n~Niemands Lied\n";
    let mut s = open("highlight-lyrics", book);

    let pages = s.print_pages(&print(&["Anna"]));

    assert_eq!(words(&pages), ["ANNA", "Hallo.", "Ein Lied"]);
}
