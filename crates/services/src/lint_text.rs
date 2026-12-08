//! The format check of the screenplay (K-23) worded for a surface: one line per finding, or
//! one row per finding for the window, and the fixes of the three problems with one answer.

use klappe_model::FormatChecks;
use klappe_script::{check_with, fix, fixable, Finding, Problem, Splice};

use crate::catalog::Language;

/// A finding as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintRow {
    /// The line, from 0.
    pub line: usize,
    /// The bytes of the line the finding is about.
    pub start: usize,
    pub end: usize,
    /// The problem's name, as in `lint.<kind>`.
    pub kind: &'static str,
    /// The problem worded: `Figur in Kleinschrift („anna“)`.
    pub message: String,
    /// `fix` puts it right.
    pub fixable: bool,
}

/// How far a fix reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixReach {
    /// The one finding.
    One,
    /// Every finding of the same problem.
    Same,
}

/// One line per problem of `text` that `checks` asks for, in text order:
/// `Zeile 12: Figur in Kleinschrift („anna“)`.
pub fn lint_lines(language: Language, text: &str, checks: &FormatChecks) -> Vec<String> {
    lint_rows(language, text, checks)
        .iter()
        .map(|row| {
            language
                .text("lint.line")
                .replace("{line}", &(row.line + 1).to_string())
                .replace("{problem}", &row.message)
        })
        .collect()
}

/// The problems of `text` that `checks` asks for, in text order.
pub fn lint_rows(language: Language, text: &str, checks: &FormatChecks) -> Vec<LintRow> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();

    check_with(&text, checks)
        .iter()
        .map(|finding| {
            let line = lines[finding.line];
            let quoted = line[finding.start..finding.end].trim();
            let kind = kind_of(finding.problem);

            LintRow {
                line: finding.line,
                start: finding.start,
                end: finding.end,
                kind,
                message: language
                    .text(&format!("lint.{kind}"))
                    .replace("{text}", quoted),
                fixable: fixable(finding.problem),
            }
        })
        .collect()
}

/// The new text of the lines that put right the finding at `index` of `lint_rows` (or all of
/// its problem), as one splice; `None` when it has no answer or `index` is past the last.
pub fn lint_fix(
    text: &str,
    checks: &FormatChecks,
    index: usize,
    reach: FixReach,
) -> Option<Splice> {
    let found = check_with(text, checks);
    let chosen = found.get(index)?;
    let picked: Vec<Finding> = match reach {
        FixReach::One => vec![*chosen],
        FixReach::Same => found
            .iter()
            .filter(|f| f.problem == chosen.problem)
            .copied()
            .collect(),
    };

    fix(text, &picked)
}

fn kind_of(problem: Problem) -> &'static str {
    match problem {
        Problem::LowercaseCharacter => "lowercaseCharacter",
        Problem::OrphanParenthetical => "orphanParenthetical",
        Problem::DoubleBlank => "doubleBlank",
        Problem::EdgeSpace => "edgeSpace",
        Problem::HeadingWithoutTime => "headingWithoutTime",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use klappe_model::Switch;

    fn de(text: &str) -> Vec<String> {
        lint_lines(Language::German, text, &FormatChecks::default())
    }

    #[test]
    fn a_lower_case_cue_is_worded_in_german() {
        assert_eq!(
            de("INT. SAAL - TAG\n\nanna\nHallo.\n\nANNA\nJa.\n"),
            ["Zeile 3: Figur in Kleinschrift („anna“)"]
        );
    }

    #[test]
    fn a_parenthetical_without_a_cue_is_worded_in_german() {
        assert_eq!(
            de("INT. SAAL - TAG\n\n(leise)\nHallo.\n"),
            ["Zeile 3: Klammer ohne Figur („(leise)“)"]
        );
    }

    #[test]
    fn a_double_blank_is_worded_in_german() {
        assert_eq!(
            de("INT. SAAL - TAG\n\nText.\n\n\nEnde.\n"),
            ["Zeile 5: Mehrere Leerzeilen hintereinander"]
        );
    }

    #[test]
    fn an_edge_space_is_worded_in_german() {
        assert_eq!(
            de("INT. SAAL - TAG\n\nText. \n"),
            ["Zeile 3: Leerzeichen am Rand der Zeile"]
        );
    }

    #[test]
    fn a_heading_without_time_is_worded_in_german() {
        assert_eq!(
            de("INT. SAAL\n\nText.\n"),
            ["Zeile 1: Szenenkopf ohne Tageszeit („INT. SAAL“)"]
        );
    }

    #[test]
    fn english_has_its_own_words() {
        assert_eq!(
            lint_lines(
                Language::English,
                "INT. SAAL - TAG\n\nanna\nHallo.\n\nANNA\nJa.\n",
                &FormatChecks::default()
            ),
            ["Line 3: Character in lower case (“anna”)"]
        );
    }

    #[test]
    fn umlauts_in_the_quoted_text_stay_whole() {
        assert_eq!(
            de("INT. SAAL - TAG\n\n  ärger (v.o.)\nSchluss.\n\nÄRGER\nJa.\n"),
            ["Zeile 3: Figur in Kleinschrift („ärger (v.o.)“)"]
        );
    }

    const EACH: &str = "INT. SAAL\n\nText. \n\n\n(leise)\n\nanna\nHallo.\n\nANNA\nJa.\n";

    #[test]
    fn a_switched_off_check_is_missing() {
        let on = FormatChecks::default();
        let off = on.with("double_blank", Switch::Off).unwrap();

        let all = lint_lines(Language::German, EACH, &on);
        let less = lint_lines(Language::German, EACH, &off);

        assert_eq!(all.len(), less.len() + 1);
        assert!(all.iter().any(|l| l.contains("Mehrere Leerzeilen")));
        assert!(!less.iter().any(|l| l.contains("Mehrere Leerzeilen")));
    }

    #[test]
    fn a_row_has_its_place_kind_and_whether_it_can_be_fixed() {
        let rows = lint_rows(Language::German, EACH, &FormatChecks::default());
        let kinds: Vec<_> = rows.iter().map(|r| (r.line, r.kind, r.fixable)).collect();

        assert_eq!(
            kinds,
            [
                (0, "headingWithoutTime", false),
                (2, "edgeSpace", true),
                (4, "doubleBlank", true),
                (5, "orphanParenthetical", false),
                (7, "lowercaseCharacter", true),
            ]
        );
        assert_eq!(rows[4].message, "Figur in Kleinschrift („anna“)");
    }

    #[test]
    fn one_fix_changes_one_finding_and_same_all_of_its_problem() {
        let on = FormatChecks::default();
        let text = "INT. SAAL - TAG\n\na \n\nb \n\nilva\nJa.\n\nILVA\nOk.\n";

        let rows = lint_rows(Language::German, text, &on);
        assert_eq!(rows.len(), 3);

        let one = lint_fix(text, &on, 0, FixReach::One).unwrap();
        assert_eq!((one.from, one.to), (2, 3));
        assert_eq!(one.lines, ["a"]);

        let same = lint_fix(text, &on, 0, FixReach::Same).unwrap();
        assert_eq!((same.from, same.to), (2, 5));
        assert_eq!(same.lines, ["a", "", "b"]);

        let rest = lint_fix(text, &on, 2, FixReach::Same).unwrap();
        assert_eq!(rest.lines, ["ILVA"]);
        assert!(lint_fix(text, &on, 3, FixReach::One).is_none());
    }

    #[test]
    fn a_problem_without_an_answer_has_no_fix() {
        let on = FormatChecks::default();

        assert!(lint_fix("INT. SAAL\n\nText.\n", &on, 0, FixReach::One).is_none());
    }
}
