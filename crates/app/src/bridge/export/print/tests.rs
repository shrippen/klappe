use super::*;

fn page(width_pt: f64) -> SheetPage {
    SheetPage {
        width_pt,
        height_pt: 1.0,
        texts: Vec::new(),
        watermark: None,
        boxes: Vec::new(),
    }
}

#[test]
fn the_preview_stays_on_a_changed_page_else_goes_to_the_change() {
    let old = [page(1.0), page(2.0), page(3.0)];
    let later = [page(1.0), page(2.0), page(4.0)];

    assert_eq!(page_to_show(&old, &later, Some(2)), 2);
    assert_eq!(page_to_show(&old, &later, Some(0)), 2);
    assert_eq!(page_to_show(&old, &old, Some(1)), 1);
    assert_eq!(page_to_show(&old, &later, None), 0);
    assert_eq!(page_to_show(&old, &later[..1], Some(2)), 0);
}

#[test]
fn a_request_reads_as_an_order() {
    let json = q(
        r#"{"paper":"letter","numbers":true,"revisions":true,"strip":true,"scope":"changed",
        "recipients":["Bert"]}"#,
    );
    let order = Request::read(&json).order(Language::English, ScriptPaper::A4);

    assert_eq!(order.paper, ScriptPaper::Letter);
    assert_eq!(order.print.revisions, Revisions::ChangedPages);
    assert_eq!(order.print.scene_numbers, SceneNumbers::Shown);
    assert_eq!(order.print.revision_strip, RevisionStrip::On);
    assert_eq!(order.part, PrintPart::Book);
    assert_eq!(order.recipients, ["Bert"]);
    assert!(order.lines.is_none());
}
