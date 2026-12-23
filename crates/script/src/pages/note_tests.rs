//! Notes `[[…]]` are not printed: a page with them is the page without them.

use super::*;
use crate::parse;

/// `(row, x, text)` of every printed line.
fn rows(text: &str) -> Vec<(usize, usize, String)> {
    let options = PageOptions::new(PageSize::A4, Words::GERMAN);

    paginate(&parse(text).elements, &options)
        .pages
        .iter()
        .flat_map(|p| &p.lines)
        .map(|l| (l.row, l.x, l.text.clone()))
        .collect()
}

#[test]
fn a_page_with_notes_is_the_page_without_them() {
    let cases = [
        ("Anna geht [[x]] dann.", "Anna geht dann."),
        ("[[x]] Anna geht.", "Anna geht."),
        ("Anna geht. [[x]]", "Anna geht."),
        ("INT. SAAL [[x]] - TAG", "INT. SAAL - TAG"),
        ("INT. SAAL - TAG [[x]]", "INT. SAAL - TAG"),
        ("ANNA\nHallo [[x]] du.", "ANNA\nHallo du."),
        ("ANNA\n(leise [[x]])\nHallo.", "ANNA\n(leise)\nHallo."),
        ("ANNA\n([[x]])\nHallo.", "ANNA\nHallo."),
        ("ANNA ([[x]])\nHallo.", "ANNA\nHallo."),
        ("ANNA (V.O. [[X]])\nHallo.", "ANNA (V.O.)\nHallo."),
        ("ANNA\n(*[[x]]*)\nHallo.", "ANNA\nHallo."),
        ("ANNA (V.O.) ([[x]])\nHallo.", "ANNA (V.O.)\nHallo."),
        ("ANNA ([[x]]) (V.O.)\nHallo.", "ANNA (V.O.)\nHallo."),
        ("ANNA (*[[x]]* V.O.)\nHallo.", "ANNA (V.O.)\nHallo."),
        ("ANNA\n(ist *[[x]]* da)\nHallo.", "ANNA\n(ist da)\nHallo."),
        ("() [[x]]", "()"),
        (
            "ANNA\n(ist *[[x]] da* jetzt)\nHallo.",
            "ANNA\n(ist *da* jetzt)\nHallo.",
        ),
        ("Er ist *[[x]] da* jetzt.", "Er ist *da* jetzt."),
        ("Anna [[x]][[y]] geht.", "Anna geht."),
        ("Anna [[x]] [[y]] geht.", "Anna geht."),
        ("[[Lesezeichen: hier]] Anna.", "Anna."),
        ("Eins.\n[[x]] [[y]]\nZwei.", "Eins.\nZwei."),
        ("[[x]] [[y]]\nZwei.", "Zwei."),
        ("Eins.\n\n[[x]] [[y]]\n\nZwei.", "Eins.\n\nZwei."),
        ("ANNA\nHallo.\n[[x]]\nDu.", "ANNA\nHallo.\nDu."),
        ("Eins.\n\n[[Lesezeichen: hier]]\n\nZwei.", "Eins.\n\nZwei."),
    ];

    for (with, without) in cases {
        assert_eq!(rows(with), rows(without), "{with:?}");
    }
}

/// What the editor shows as text stays: an escaped or unclosed `[[`, and a note over two
/// lines, which the editor does not take for one.
#[test]
fn what_is_no_note_in_the_editor_is_printed() {
    for (text, printed) in [
        (r"Anna \[\[x]] geht.", vec!["Anna [[x]] geht."]),
        ("Anna [[x geht.", vec!["Anna [[x geht."]),
        ("Anna [[x\ny]] geht.", vec!["Anna [[x", "y]] geht."]),
    ] {
        let got: Vec<String> = rows(text).into_iter().map(|r| r.2).collect();
        assert_eq!(got, printed, "{text:?}");
    }
}

/// `rows` compares the words; a double blank shows only in them.
#[test]
fn a_note_in_a_marked_bracket_leaves_one_blank() {
    let got: Vec<String> = rows("ANNA\n(ist *[[x]] da* jetzt)\nHallo.")
        .into_iter()
        .map(|r| r.2)
        .collect();

    assert_eq!(got, ["ANNA", "(ist da jetzt)", "Hallo."]);
}
