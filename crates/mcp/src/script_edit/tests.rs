use std::path::Path;

use klappe_services::Session;
use serde_json::{json, Value};

use crate::tools::answer;

const BOOK: &str = "INT. SAAL - TAG\n\nSie kommt an.\n\nEXT. HOF - NACHT\n";

fn open() -> Session {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let mut s = Session::open(&dir).expect("the example opens");
    s.set_script_text(BOOK);

    s
}

/// Asks `edit_script` and makes the change as the window's editor would: (text, is error).
fn edit(s: &mut Session, first: Value, last: Value, text: &str) -> (String, bool) {
    let args = json!({ "first_line": first, "last_line": last, "text": text });
    let call = json!({ "name": "edit_script", "arguments": args }).to_string();
    let asked = answer(Some(s), &call);
    if let Some(edit) = asked.script() {
        let units: Vec<u16> = s.script_text().encode_utf16().collect();
        let mut now: Vec<u16> = units[..edit.from].to_vec();
        now.extend(edit.put.encode_utf16());
        now.extend(&units[edit.to..]);
        s.set_script_text(&String::from_utf16_lossy(&now));
    }
    let reply: Value =
        serde_json::from_str(&asked.reply(Some(s.script_text()))).unwrap_or_default();

    let text = reply["content"][0]["text"].as_str().unwrap_or_default();
    (text.to_owned(), reply["isError"] == true)
}

#[test]
fn lines_are_replaced() {
    let mut s = open();

    let (text, failed) = edit(&mut s, json!(3), json!(3), "Sie geht.\n\nSie bleibt.");

    assert!(!failed, "{text}");
    assert_eq!(
        s.script_text(),
        "INT. SAAL - TAG\n\nSie geht.\n\nSie bleibt.\n\nEXT. HOF - NACHT\n"
    );
}

#[test]
fn lines_are_inserted_before_a_line() {
    let mut s = open();

    let (text, failed) = edit(&mut s, json!("5"), json!("4"), "Es regnet.\n");

    assert!(!failed, "{text}");
    assert_eq!(
        s.script_text(),
        "INT. SAAL - TAG\n\nSie kommt an.\n\nEs regnet.\nEXT. HOF - NACHT\n"
    );
}

#[test]
fn an_empty_text_removes_the_lines() {
    let mut s = open();

    let (text, failed) = edit(&mut s, json!(3), json!(4), "");
    assert!(!failed, "{text}");
    assert_eq!(s.script_text(), "INT. SAAL - TAG\n\nEXT. HOF - NACHT\n");

    // The last line goes with the break before it.
    let (text, failed) = edit(&mut s, json!(3), json!(4), "");
    assert!(!failed, "{text}");
    assert_eq!(s.script_text(), "INT. SAAL - TAG\n");
}

/// The editor counts in UTF-16: a letter beyond the basic plane before the change counts two.
#[test]
fn positions_are_those_of_the_editor() {
    let mut s = open();
    s.set_script_text("Ä 🎬\nalt\n");

    let (text, failed) = edit(&mut s, json!(2), json!(2), "neu");

    assert!(!failed, "{text}");
    assert_eq!(s.script_text(), "Ä 🎬\nneu\n");
}

#[test]
fn lines_out_of_range_are_refused() {
    let mut s = open();

    for (first, last) in [(0, 0), (7, 7), (3, 1), (2, 9)] {
        let (text, failed) = edit(&mut s, json!(first), json!(last), "x");
        assert!(failed, "{first}..{last}: {text}");
        assert!(text.contains("lines 1 to 6"), "{text}");
    }
    let (text, failed) = edit(&mut s, json!("drei"), json!(3), "x");
    assert!(failed);
    assert!(text.contains("first_line"), "{text}");

    assert_eq!(s.script_text(), BOOK);
}

/// A window whose editor did not take the change, or no window, is an error.
#[test]
fn a_change_the_window_did_not_make_is_an_error() {
    let mut s = open();
    let args = json!({ "first_line": 3, "last_line": 3, "text": "Sie geht." });
    let call = json!({ "name": "edit_script", "arguments": args }).to_string();

    for now in [Some(BOOK), None] {
        let reply: Value =
            serde_json::from_str(&answer(Some(&mut s), &call).reply(now)).unwrap_or_default();
        assert_eq!(reply["isError"], true, "{reply}");
    }
}
