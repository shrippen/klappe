//! K-40: a scene that runs over a page break is marked at both pages.

use super::*;
use crate::parse;
use klappe_model::SceneContinued;

fn lay(text: &str, body_lines: usize) -> Pagination {
    let mut options = PageOptions::new(PageSize::A4, Words::GERMAN);
    options.body_lines = body_lines;
    options.scene_continued = SceneContinued::On;

    paginate(&parse(text).elements, &options)
}

/// `(row, x, text)` of every line of page `n` (from 1).
fn page(p: &Pagination, n: usize) -> Vec<(usize, usize, String)> {
    p.pages[n - 1]
        .lines
        .iter()
        .map(|l| (l.row, l.x, l.text.clone()))
        .collect()
}

fn row(row: usize, x: usize, text: &str) -> (usize, usize, String) {
    (row, x, text.to_string())
}

/// `n` actions of one row, a blank row between them.
fn actions(n: usize) -> String {
    (1..=n).map(|i| format!("Action {i}.\n\n")).collect()
}

/// Column of `(FORTS.)`: flush right.
const FOOT_X: usize = TEXT_COLUMNS - "(FORTS.)".len();

/// Every page keeps to its rows, and the marks stand where the scene goes on.
fn check(p: &Pagination, body_lines: usize) {
    for page in &p.pages {
        assert!(page.lines.iter().all(|l| l.row < body_lines), "{page:?}");
    }
    for pair in p.pages.windows(2) {
        let head = pair[1].lines[0].kind != PageKind::Heading;
        let top = pair[1].lines[0].kind == PageKind::ContinuedTop;
        let foot = pair[0].lines.last().map(|l| l.kind) == Some(PageKind::ContinuedFoot);
        assert_eq!((top, foot), (head, head), "{pair:?}");
    }
}

#[test]
fn a_scene_over_a_page_break_is_marked() {
    let text = format!("INT. ROOM - DAY #4#\n\n{}", actions(6));
    let p = lay(&text, 10);

    assert_eq!(p.pages.len(), 2);
    assert_eq!(page(&p, 1).last(), Some(&row(8, FOOT_X, "(FORTS.)")));
    assert_eq!(page(&p, 2)[0], row(0, 0, "FORTSETZUNG:"));
    assert_eq!(page(&p, 2)[1], row(2, 0, "Action 4."));
    // The mark names its scene by the heading.
    assert_eq!(p.pages[1].lines[0].element, 0);
    assert!(p.pages[1].lines[0].added);
    check(&p, 10);
}

#[test]
fn the_marks_do_not_count_for_the_length() {
    let text = format!("INT. ROOM - DAY\n\n{}", actions(6));
    let p = lay(&text, 10);

    // The heading and six actions with their blank rows, one of them at a page top.
    assert_eq!(p.scenes.len(), 1);
    assert_eq!(p.scenes[0].lines, 12);
}

#[test]
fn a_scene_over_three_pages_is_marked_twice() {
    let text = format!("INT. ROOM - DAY\n\n{}", actions(10));
    let p = lay(&text, 10);

    assert_eq!(p.pages.len(), 3);
    check(&p, 10);
}

#[test]
fn a_page_that_starts_with_a_heading_has_no_marks() {
    let text = "INT. A - DAY\n\n1.\n\n2.\n\n3.\n\n4.\n\nINT. B - DAY\n\nx\n";
    let p = lay(text, 9);

    // The scene ends on the last row of page 1: nothing is kept free.
    assert_eq!(p.pages.len(), 2);
    assert_eq!(page(&p, 1).last(), Some(&row(8, 0, "4.")));
    assert_eq!(page(&p, 2)[0], row(0, 0, "INT. B - DAY"));
}

#[test]
fn text_before_the_first_scene_is_not_marked() {
    let p = lay(&actions(8), 10);

    assert_eq!(p.pages.len(), 2);
    assert!(p.pages.iter().flat_map(|p| &p.lines).all(|l| !l.added));
}

#[test]
fn a_cut_dialogue_has_both_marks() {
    let text = "INT. A - DAY\n\na\n\nANNA\nD1.\nD2.\nD3.\nD4.\nD5.\nD6.\nD7.\nD8.\n";
    let p = lay(text, 11);

    assert_eq!(
        page(&p, 1)[2..],
        [
            row(4, 22, "ANNA"),
            row(5, 10, "D1."),
            row(6, 10, "D2."),
            row(7, 10, "D3."),
            row(8, 22, "(WEITER)"),
            row(10, FOOT_X, "(FORTS.)"),
        ]
    );
    assert_eq!(
        page(&p, 2)[..2],
        [row(0, 0, "FORTSETZUNG:"), row(2, 22, "ANNA (FORTS.)")]
    );
    check(&p, 11);
}

#[test]
fn a_forced_break_in_a_scene_is_marked() {
    let p = lay("INT. A - DAY\n\nx\n\n===\n\ny\n", 20);

    assert_eq!(page(&p, 1).last(), Some(&row(4, FOOT_X, "(FORTS.)")));
    assert_eq!(page(&p, 2)[0], row(0, 0, "FORTSETZUNG:"));
    check(&p, 20);
}

#[test]
fn a_forced_break_before_a_heading_is_not_marked() {
    let p = lay("INT. A - DAY\n\nx\n\n===\n\nINT. B - DAY\n\ny\n", 20);

    assert!(p.pages.iter().flat_map(|p| &p.lines).all(|l| !l.added));
}

#[test]
fn no_page_of_a_long_book_runs_over() {
    let scene = "INT. A - DAY\n\nOne.\nTwo.\nThree.\nFour.\nFive.\n\nANNA\nSix. Seven. \
                 Eight. Nine. Ten. Eleven. Twelve. Thirteen. Fourteen.\n\n~La\n~Lu\n\n";
    let text = scene.repeat(20);

    for body_lines in 9..30 {
        check(&lay(&text, body_lines), body_lines);
    }
}
