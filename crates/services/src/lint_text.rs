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
