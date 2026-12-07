//! The format check of the screenplay (K-23) worded for a surface: one line per finding.

use klappe_script::{check, Problem};

use crate::catalog::Language;

/// One line per problem of `text`, in text order: `Zeile 12: Figur in Kleinschrift („anna“)`.
pub fn lint_lines(language: Language, text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();

    check(&text)
        .iter()
        .map(|finding| {
            let line = lines[finding.line];
            let quoted = line[finding.start..finding.end].trim();
            let problem = language
                .text(problem_key(finding.problem))
                .replace("{text}", quoted);

            language
                .text("lint.line")
                .replace("{line}", &(finding.line + 1).to_string())
                .replace("{problem}", &problem)
        })
        .collect()
}

fn problem_key(problem: Problem) -> &'static str {
    match problem {
        Problem::LowercaseCharacter => "lint.lowercaseCharacter",
        Problem::OrphanParenthetical => "lint.orphanParenthetical",
        Problem::DoubleBlank => "lint.doubleBlank",
        Problem::EdgeSpace => "lint.edgeSpace",
        Problem::HeadingWithoutTime => "lint.headingWithoutTime",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn de(text: &str) -> Vec<String> {
        lint_lines(Language::German, text)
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
                "INT. SAAL - TAG\n\nanna\nHallo.\n\nANNA\nJa.\n"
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
}
