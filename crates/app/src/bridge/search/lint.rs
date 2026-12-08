//! The format check in the window's screenplay editor (K-23): the findings of `script/` as
//! positions the text area counts in (UTF-16 units from the start of the text), and the fixes
//! as one stretch of text to put in place.
//!
//! ```text
//! "INT. SAAL - TAG\n\nanna\nHallo."  ─►  [{ from: 17, to: 21, kind: "lowercaseCharacter", … }]
//! ```

use super::Lines;
use crate::bridge::units::chars_before;
use crate::bridge::{q, qobject};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{lint_fix, lint_rows, FixReach, FormatChecks, Language, LintRow};
use serde_json::json;

/// `reach` of `fixLint` for every finding of the same problem; anything else is the one.
const REACH_SAME: &str = "same";

/// Where a row lies in the text area: from its first to just after its last character.
fn span(lines: &Lines, row: &LintRow) -> (usize, usize) {
    let text = &lines.rows[row.line];
    let col = |at: usize| chars_before(text, at);

    (
        lines.offset(row.line, col(row.start)),
        lines.offset(row.line, col(row.end)),
    )
}

/// The findings of `text` as `[{ from, to, line, kind, message, fixable }]`, `line` from 1.
pub(in crate::bridge) fn lint_json(
    language: Language,
    text: &str,
    checks: &FormatChecks,
) -> String {
    let lines = Lines::of(text);
    let rows: Vec<_> = lint_rows(language, text, checks)
        .iter()
        .map(|row| {
            let (from, to) = span(&lines, row);

            json!({
                "from": from,
                "to": to,
                "line": row.line + 1,
                "kind": row.kind,
                "message": row.message,
                "fixable": row.fixable,
            })
        })
        .collect();

    json!(rows).to_string()
}

/// The fix of finding `index` (all of its problem for `reach` `"same"`) as `{ from, to, text }`:
/// the stretch of the text to put `text` in; empty when the finding has no fix.
pub(in crate::bridge) fn fix_json(
    text: &str,
    checks: &FormatChecks,
    index: usize,
    reach: &str,
) -> String {
    let reach = match reach == REACH_SAME {
        true => FixReach::Same,
        false => FixReach::One,
    };
    let Some(splice) = lint_fix(text, checks, index, reach) else {
        return String::new();
    };
    let lines = Lines::of(text);

    json!({
        "from": lines.offset(splice.from, 0),
        "to": lines.line_end(splice.to - 1),
        "text": splice.lines.join("\n"),
    })
    .to_string()
}

impl qobject::Controller {
    /// The checks the open project runs; all of them without one.
    fn format_checks(&self) -> FormatChecks {
        self.rust()
            .session
            .as_ref()
            .map(|s| s.project().format_checks)
            .unwrap_or_default()
    }

    pub(in crate::bridge) fn script_lint(&self, text: &QString) -> QString {
        let language = self.rust().language;

        q(&lint_json(
            language,
            &text.to_string(),
            &self.format_checks(),
        ))
    }

    pub(in crate::bridge) fn fix_lint(
        &self,
        text: &QString,
        index: i32,
        reach: &QString,
    ) -> QString {
        let Ok(index) = usize::try_from(index) else {
            return QString::default();
        };

        q(&fix_json(
            &text.to_string(),
            &self.format_checks(),
            index,
            &reach.to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(json: &str) -> serde_json::Value {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn findings_are_text_positions_as_the_text_area_counts() {
        let text = "🎬 INT. SAAL - TAG\n\nanna\nHallo.\n\nANNA\nJa.\n";
        let v = parsed(&lint_json(Language::German, text, &FormatChecks::default()));

        // The clapper is two UTF-16 units: the first line has 18, the blank one 1, each plus a break.
        assert_eq!(v[0]["from"], 20);
        assert_eq!(v[0]["to"], 24);
        assert_eq!(v[0]["line"], 3);
        assert_eq!(v[0]["kind"], "lowercaseCharacter");
        assert_eq!(v[0]["message"], "Figur in Kleinschrift („anna“)");
        assert_eq!(v[0]["fixable"], true);
        assert_eq!(v.as_array().unwrap().len(), 1);
    }

    #[test]
    fn a_fix_is_the_stretch_to_replace() {
        let text = "INT. SAAL - TAG\n\nText. \n\nMehr. \n";
        let checks = FormatChecks::default();

        let one = parsed(&fix_json(text, &checks, 0, "one"));
        assert_eq!(one["from"], 17);
        assert_eq!(one["to"], 23);
        assert_eq!(one["text"], "Text.");

        let same = parsed(&fix_json(text, &checks, 0, "same"));
        assert_eq!(same["from"], 17);
        assert_eq!(same["to"], 31);
        assert_eq!(same["text"], "Text.\n\nMehr.");

        assert_eq!(fix_json("INT. SAAL\n\nText.\n", &checks, 0, "one"), "");
        assert_eq!(fix_json(text, &checks, 9, "one"), "");
    }
}
