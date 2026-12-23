//! What the print dialog orders (D-81): the preview changes nothing, the output keeps paper,
//! head and foot only with what it wrote.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    Existing, Language, PageLines, PrintOrder, PrintPart, ScriptPaper, ScriptPrint, ServiceError,
    Session, SheetPage,
};

const BOOK: &str = "INT. SAAL - TAG\n\nANNA\nHallo.\n\nINT. HOF - NACHT\n\nBERT\nNein.\n";

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);

    dir
}

/// A saved project with a book, and the folder it is in.
fn session(name: &str) -> (PathBuf, Session) {
    let dir = folder(name).join("Nachtwache");
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(BOOK);
    s.save(klappe_services::OnOutside::Overwrite).unwrap();

    (dir, s)
}

/// Letter and a head of its own, for two recipients.
fn order(part: PrintPart) -> PrintOrder {
    PrintOrder {
        print: ScriptPrint::default(),
        part,
        paper: ScriptPaper::Letter,
        lines: Some(PageLines {
            top_left: "Entwurf".to_owned(),
            first_page: true,
            ..PageLines::default()
        }),
        recipients: vec!["Dora".to_owned(), "Emil".to_owned()],
    }
}

fn texts(pages: &[SheetPage]) -> Vec<&str> {
    pages
        .iter()
        .flat_map(|p| &p.texts)
        .map(|t| t.text.as_str())
        .collect()
}

#[test]
fn a_preview_shows_the_order_and_changes_nothing() {
    let (dir, mut s) = session("preview-clean");
    s.paginate(Language::English);
    let (project, laid) = (s.project().clone(), s.script_pages().cloned());

    for part in [PrintPart::Book, PrintPart::Sides("ANNA".to_owned())] {
        let pages = s.preview_pages(&order(part.clone())).unwrap();

        let watermark = pages[0].watermark.as_ref().unwrap();
        assert_eq!(watermark.text, "Dora");
        assert!(
            pages[0].width_pt > 600.0,
            "not Letter: {}",
            pages[0].width_pt
        );
        // Sides keep their own head.
        let headed = texts(&pages).contains(&"Entwurf");
        assert_eq!(headed, part == PrintPart::Book);
    }

    assert_eq!(*s.project(), project);
    assert_eq!(s.script_pages().cloned(), laid);
    assert!(!s.is_dirty());
    let beside = std::fs::read_dir(dir.parent().unwrap()).unwrap().count();
    assert_eq!(beside, 1, "a preview wrote a file");
}

#[test]
fn a_preview_says_what_cannot_be_printed() {
    let (_, mut s) = session("preview-refused");

    let refused = s.preview_pages(&order(PrintPart::Scenes("7".to_owned())));

    assert!(refused.is_err());
}

#[test]
fn an_order_is_kept_in_the_project_only_with_its_files() {
    let (dir, mut s) = session("order-kept");
    let out = dir.parent().unwrap().to_path_buf();
    std::fs::write(out.join("Nachtwache - Emil.pdf"), "there").unwrap();

    let refused = s.export_order_to(&out, &order(PrintPart::Book), Existing::Keep);

    assert!(matches!(refused, Err(ServiceError::Recipients(_))));
    assert_eq!(s.project().script.paper, ScriptPaper::A4);
    assert_eq!(s.project().page_lines, PageLines::default());
    assert!(!s.is_dirty());

    let files = s
        .export_order_to(&out, &order(PrintPart::Book), Existing::Overwrite)
        .unwrap();

    assert_eq!(files.len(), 2);
    assert_eq!(s.project().script.paper, ScriptPaper::Letter);
    assert_eq!(s.project().page_lines.top_left, "Entwurf");
    assert!(s.is_dirty());
}

#[test]
fn one_recipient_is_offered_under_the_name() {
    let (dir, s) = session("order-target");
    let mut one = order(PrintPart::Book);

    assert_eq!(s.order_target(&one).0, 2);
    one.recipients = vec![" Dora ".to_owned(), "Dora".to_owned()];
    let (count, path) = s.order_target(&one);

    assert_eq!(count, 1);
    assert_eq!(path, dir.parent().unwrap().join("Nachtwache - Dora.pdf"));
    one.recipients.clear();
    assert_eq!(
        s.order_target(&one).1,
        dir.parent().unwrap().join("Nachtwache.pdf")
    );
}
