//! "Go to" in the window's screenplay editor (K-48): what the input asks for, as the bar's
//! line and where to put the cursor.
//!
//! ```text
//! "42 min"  ─►  { found: true, text: "Minute 42 · Scene 38", line: 812, page: 43 }
//! "99"      ─►  { found: false, text: "No scene 99", … }
//! ```

use crate::bridge::{q, qobject};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::Goto;
use serde_json::json;

/// `goto` as `{ found, text, line, page }`: `line` from 0, `page` from 1 (0 without one);
/// `text` is empty for nothing typed.
pub(in crate::bridge) fn goto_json(goto: &Goto) -> String {
    match goto {
        Goto::Idle => json!({ "found": false, "text": "", "line": 0, "page": 0 }),
        Goto::Refused(why) => json!({ "found": false, "text": why, "line": 0, "page": 0 }),
        Goto::Found(spot) => json!({
            "found": true,
            "text": spot.text,
            "line": spot.line,
            "page": spot.page,
        }),
    }
    .to_string()
}

impl qobject::Controller {
    pub(in crate::bridge) fn script_goto(mut self: Pin<&mut Self>, input: &QString) -> QString {
        // The place is looked up in the layout of the text as it stands.
        self.as_mut().paginate_script();
        let language = self.rust().language;
        let Some(s) = self.as_mut().session() else {
            return q(&goto_json(&Goto::Idle));
        };

        q(&goto_json(&s.goto(&input.to_string(), language)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_services::Spot;

    #[test]
    fn the_answer_is_found_or_a_reason() {
        let found = Goto::Found(Spot {
            line: 12,
            page: 3,
            text: "Page 3".into(),
        });
        let v: serde_json::Value = serde_json::from_str(&goto_json(&found)).unwrap();
        assert_eq!(v["found"], true);
        assert_eq!(v["line"], 12);
        assert_eq!(v["page"], 3);
        assert_eq!(v["text"], "Page 3");

        let v: serde_json::Value =
            serde_json::from_str(&goto_json(&Goto::Refused("No scene 9".into()))).unwrap();
        assert_eq!(v["found"], false);
        assert_eq!(v["text"], "No scene 9");

        let v: serde_json::Value = serde_json::from_str(&goto_json(&Goto::Idle)).unwrap();
        assert_eq!(v["text"], "");
    }
}
