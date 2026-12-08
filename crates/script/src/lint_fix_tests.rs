//! What the format check (K-23) puts right, and the checks that can be switched off.

use std::time::{Duration, Instant};

use klappe_model::{FormatChecks, Switch};

use crate::{check, check_with, fix, fixable, Problem, Splice};

/// `text` after the splice of `fix` for the findings at `chosen` (indices into `check`).
fn mended(text: &str, chosen: &[usize]) -> String {
    let found = check(text);
    let picked: Vec<_> = chosen.iter().map(|&i| found[i]).collect();
    let Splice { from, to, lines } = fix(text, &picked).expect("a fix");

    let mut all: Vec<String> = text.split('\n').map(str::to_owned).collect();
    all.splice(from..to, lines);

    all.join("\n")
}

const HEAD: &str = "INT. SAAL - TAG\n\n";

#[test]
fn a_cue_in_lower_case_gets_capitals() {
    let text = format!("{HEAD}ilva brandes\nWarte.\n\nILVA BRANDES\nJa.\n");

    assert_eq!(
        mended(&text, &[0]),
        format!("{HEAD}ILVA BRANDES\nWarte.\n\nILVA BRANDES\nJa.\n")
    );
}

#[test]
fn an_indented_cue_keeps_its_indent_and_its_extension() {
    let text = format!("{HEAD}  anna (off)\nHallo.\n\nANNA\nJa.\n");

    assert_eq!(
        mended(&text, &[0]),
        format!("{HEAD}  ANNA (OFF)\nHallo.\n\nANNA\nJa.\n")
    );
}

#[test]
fn a_second_blank_line_goes() {
    let text = format!("{HEAD}Text.\n\n\nEnde.\n");

    assert_eq!(mended(&text, &[0]), format!("{HEAD}Text.\n\nEnde.\n"));
}

#[test]
fn a_row_of_blank_lines_is_one_blank_line_when_all_go() {
    let text = format!("{HEAD}Text.\n\n\n\n\nEnde.\n");

    assert_eq!(check(&text).len(), 3);
    assert_eq!(mended(&text, &[0, 1, 2]), format!("{HEAD}Text.\n\nEnde.\n"));
}

#[test]
fn blanks_at_the_edge_go() {
    let text = format!("{HEAD}Text. \t\n\n  ANNA\nJa.\n");

    assert_eq!(
        mended(&text, &[0, 1]),
        format!("{HEAD}Text.\n\nANNA\nJa.\n")
    );
}

#[test]
fn leading_and_trailing_blanks_of_one_line_both_go() {
    let text = format!("{HEAD}Text.\n\n  ANNA  \nJa.\n");

    assert_eq!(check(&text).len(), 2);
    assert_eq!(
        mended(&text, &[0, 1]),
        format!("{HEAD}Text.\n\nANNA\nJa.\n")
    );
}

#[test]
fn the_same_problem_far_apart_is_one_splice() {
    let text = format!("{HEAD}a \n\nmitte.\n\nb \n");
    let found = check(&text);
    assert_eq!(found.len(), 2);

    let all = mended(&text, &[0, 1]);

    assert_eq!(all, format!("{HEAD}a\n\nmitte.\n\nb\n"));
}

#[test]
fn only_three_problems_have_an_answer() {
    assert!(fixable(Problem::LowercaseCharacter));
    assert!(fixable(Problem::DoubleBlank));
    assert!(fixable(Problem::EdgeSpace));
    assert!(!fixable(Problem::OrphanParenthetical));
    assert!(!fixable(Problem::HeadingWithoutTime));

    let text = "INT. SAAL\n\n(leise)\nHallo.\n";
    let found = check(text);
    assert_eq!(found.len(), 2);
    assert_eq!(fix(text, &found), None);
}

#[test]
fn a_fixed_text_has_no_finding_of_that_problem_left() {
    let text = format!("{HEAD}ilva\nWarte.\n\n\n\nILVA\nJa. \n");
    let all: Vec<_> = (0..check(&text).len()).collect();

    assert!(check(&mended(&text, &all)).is_empty());
}

const OFF: FormatChecks = FormatChecks {
    lowercase_character: false,
    orphan_parenthetical: false,
    double_blank: false,
    edge_space: false,
    heading_without_time: false,
};

/// One text with one example of each problem.
const EACH: &str = "INT. SAAL\n\nText. \n\n\n(leise)\n\nanna\nHallo.\n\nANNA\nJa.\n";

#[test]
fn each_check_can_be_switched_off_on_its_own() {
    use Problem::*;

    let all: Vec<Problem> = check(EACH).iter().map(|f| f.problem).collect();
    for p in [
        LowercaseCharacter,
        OrphanParenthetical,
        DoubleBlank,
        EdgeSpace,
        HeadingWithoutTime,
    ] {
        assert!(all.contains(&p), "{p:?} in the example");
    }

    let cases = [
        (LowercaseCharacter, "lowercase_character"),
        (OrphanParenthetical, "orphan_parenthetical"),
        (DoubleBlank, "double_blank"),
        (EdgeSpace, "edge_space"),
        (HeadingWithoutTime, "heading_without_time"),
    ];
    for (problem, key) in cases {
        let only = OFF.with(key, Switch::On).unwrap();
        let found: Vec<Problem> = check_with(EACH, &only).iter().map(|f| f.problem).collect();

        assert!(
            !found.is_empty() && found.iter().all(|p| *p == problem),
            "{key}"
        );
    }

    assert!(check_with(EACH, &OFF).is_empty());
    assert_eq!(check_with(EACH, &FormatChecks::default()), check(EACH));
}

/// The `n`th letter, from `a`.
fn letter(n: usize) -> char {
    char::from(b'a' + u8::try_from(n).unwrap())
}

/// A book of 3000 blocks with 400 cues, half of the cue lines typed in lower case. The names
/// are turned into keys once per pass (K-23), so the time grows with the text, not with
/// lines times names. The bound has room for a slow machine.
#[test]
fn a_long_book_is_checked_in_good_time() {
    const BLOCKS: usize = 3000;
    const NAMES: usize = 400;
    const BOUND: Duration = Duration::from_secs(20);

    let mut text = String::from(HEAD);
    for i in 0..BLOCKS {
        let n = (i / 2) % NAMES;
        let name = format!("Figur {}{}", letter(n / 20), letter(n % 20));
        let cue = if i % 2 == 0 {
            name.to_uppercase()
        } else {
            name.to_lowercase()
        };
        text.push_str(&format!("{cue}\nText {i}.\n\n"));
    }

    let start = Instant::now();
    let found = check(&text);
    let took = start.elapsed();

    assert!(found.len() > BLOCKS / 4, "{} findings", found.len());
    assert!(took < BOUND, "took {took:?}");
}
