//! What the format check (K-23) can put right by itself: the three problems with one answer.
//! A cue in lower case becomes capitals, a second blank line goes, blanks at the edge go. A
//! parenthetical without a cue or a heading without a time needs a person to say which.

use std::collections::BTreeMap;

use crate::text::unify_newlines;
use klappe_model::FormatCheck;

use crate::{Bare, Finding, Splice};

/// The problem has one answer, which `fix` applies.
pub fn fixable(problem: FormatCheck) -> bool {
    matches!(
        problem,
        FormatCheck::LowercaseCharacter | FormatCheck::DoubleBlank | FormatCheck::EdgeSpace
    )
}

/// The lines of `text` that put right the fixable ones of `findings` (found in this `text`),
/// as the new text of the lines `from..to`; `None` when none of them can be put right. One
/// splice, so a caller puts it in as one step.
pub fn fix(text: &str, findings: &[Finding]) -> Option<Splice> {
    let text = unify_newlines(text);
    let lines: Vec<&str> = text.split('\n').collect();

    let mut by_line: BTreeMap<usize, Vec<&Finding>> = BTreeMap::new();
    for finding in findings.iter().filter(|f| fixable(f.problem)) {
        if finding.line < lines.len() {
            by_line.entry(finding.line).or_default().push(finding);
        }
    }
    let first = *by_line.keys().next()?;
    let last = *by_line.keys().next_back()?;

    // A removed blank line leaves the line above in the splice, so the splice is never empty.
    let removed = by_line[&first]
        .iter()
        .any(|f| f.problem == FormatCheck::DoubleBlank);
    let from = if removed { first - 1 } else { first };
    let mut out = Vec::with_capacity(last + 1 - from);

    for (at, line) in lines.iter().enumerate().take(last + 1).skip(from) {
        let Some(found) = by_line.get(&at) else {
            out.push((*line).to_owned());
            continue;
        };
        if found.iter().any(|f| f.problem == FormatCheck::DoubleBlank) {
            continue;
        }
        out.push(mended(line, found));
    }

    Some(Splice {
        from,
        to: last + 1,
        lines: out,
    })
}

/// `line` with each finding put right, the last one in the line first so the earlier byte
/// positions hold.
fn mended(line: &str, found: &[&Finding]) -> String {
    let mut sorted = found.to_vec();
    sorted.sort_by_key(|f| std::cmp::Reverse(f.start));

    let mut row = line.to_owned();
    for finding in sorted {
        let span = finding.start..finding.end;
        let new = match finding.problem {
            FormatCheck::LowercaseCharacter => {
                Bare::of(&row[span.clone()]).map_text(str::to_uppercase)
            }
            _ => String::new(),
        };
        row.replace_range(span, &new);
    }

    row
}
