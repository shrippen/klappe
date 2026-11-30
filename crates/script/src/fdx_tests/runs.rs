//! The emphasis of runs through FDX and Fountain: styles that meet, marks that stay text, and
//! the count of styles given up.

use super::*;

/// Every combination of emphasis a text run can have.
fn all_styles() -> Vec<&'static str> {
    vec![
        "",
        "Bold",
        "Italic",
        "Bold+Italic",
        "Underline",
        "Bold+Underline",
        "Italic+Underline",
        "Bold+Italic+Underline",
    ]
}

fn run(style: &str, text: &str) -> String {
    format!("<Text Style=\"{style}\">{text}</Text>")
}

/// What the screenplay says of a one-paragraph file after Fountain: reading, writing,
/// parsing and taking the marks off.
fn through_fountain(runs: &str) -> String {
    let script = read(&one_paragraph("Action", runs)).unwrap();
    let parsed = parse(&write(&script));

    match parsed.elements.as_slice() {
        [Element::Action(text)] => plain_text(text),
        other => panic!("{other:?}"),
    }
}

#[test]
fn neighbouring_runs_of_any_two_styles_keep_their_text() {
    for first in all_styles() {
        for second in all_styles() {
            let runs = format!("{}{}", run(first, "Nie"), run(second, "mals"));

            assert_eq!(through_fountain(&runs), "Niemals", "{first} + {second}");
        }
    }
}

#[test]
fn three_runs_of_any_styles_keep_their_text() {
    for first in all_styles() {
        for second in all_styles() {
            for third in all_styles() {
                let runs = format!("{}{}{}", run(first, "a"), run(second, "b"), run(third, "c"));

                assert_eq!(
                    through_fountain(&runs),
                    "abc",
                    "{first} + {second} + {third}"
                );
            }
        }
    }
}

#[test]
fn runs_that_meet_with_blanks_between_keep_both_styles() {
    let runs = format!("{}{}", run("Bold", "Nie "), run("Bold+Italic", " mals"));

    let script = read(&one_paragraph("Action", &runs)).unwrap();

    assert_eq!(
        script.elements,
        vec![Element::Action("**Nie**  ***mals***".to_owned())]
    );
}

#[test]
fn an_emphasis_ending_in_a_slash_or_backslash_keeps_its_closing_mark() {
    for end in ["/", "\\", "a/", "//"] {
        let runs = format!("{}{}", run("Bold", &format!("ab{end}")), run("", " x"));
        let script = read(&one_paragraph("Action", &runs)).unwrap();
        let text = write(&script);

        assert_eq!(through_fountain(&runs), format!("ab{end} x"));
        // A slash tail stands plain behind the closing mark; a backslash is escaped inside.
        let slashes = end.trim_start_matches(|c| c != '/');
        let inside = end.trim_end_matches('/').replace('\\', "\\\\");
        let expected = format!("**ab{inside}**{slashes} x");
        assert!(text.contains(&expected), "{text}");
    }
}

#[test]
fn a_run_that_gives_up_its_style_is_counted() {
    let runs = format!("{}{}", run("Bold", "Nie"), run("Bold+Italic", "mals"));

    let (_, loss) = read_fdx(&one_paragraph("Action", &runs)).unwrap();

    assert_eq!(loss.styles, 1);
}

#[test]
fn runs_that_keep_their_style_are_not_counted() {
    let runs = format!("{}{}", run("Bold", "Nie"), run("Italic", " mals"));

    let (script, loss) = read_fdx(&one_paragraph("Action", &runs)).unwrap();

    assert_eq!(loss.styles, 0);
    assert_eq!(
        script.elements,
        vec![Element::Action("**Nie** *mals*".to_owned())]
    );
}

#[test]
fn literal_backslashes_stay_text() {
    let cases = [
        (run("", "C:\\_tmp\\_x"), "C:\\_tmp\\_x"),
        (run("", "\\*a\\*"), "\\*a\\*"),
        (run("Bold", "a\\*"), "a\\*"),
        (run("", "a\\\\b \\[[x]]"), "a\\\\b \\[[x]]"),
        (run("Italic", "\\\\*x"), "\\\\*x"),
    ];

    for (runs, expected) in cases {
        assert_eq!(through_fountain(&runs), expected, "{runs}");
    }
}

#[test]
fn a_style_given_up_is_judged_again_against_the_run_before() {
    let runs = format!(
        "{}{}{}",
        run("Bold", "aa"),
        run("Italic", "bbb"),
        run("Bold", "cccc")
    );

    let (script, loss) = read_fdx(&one_paragraph("Action", &runs)).unwrap();

    assert_eq!(
        script.elements,
        vec![Element::Action("**aa**bbb**cccc**".to_owned())]
    );
    assert_eq!(loss.styles, 1);
}

#[test]
fn runs_meeting_at_a_backslash_keep_it_text() {
    let cases = [
        (
            format!("{}{}", run("Underline", "C:\\"), run("", "_tmp_")),
            "C:\\_tmp_",
        ),
        (
            format!("{}{}", run("Bold", "a\\"), run("", "_b_")),
            "a\\_b_",
        ),
        (
            format!(
                "{}{}{}{}",
                run("", "a\\"),
                run("Bold", "*x"),
                run("", " "),
                run("Italic", "y")
            ),
            "a\\*x y",
        ),
    ];

    for (runs, expected) in cases {
        assert_eq!(through_fountain(&runs), expected, "{runs}");
    }
}

#[test]
fn brackets_over_runs_do_not_open_a_note() {
    let runs = format!(
        "{}{}{}",
        run("", "a["),
        run("Bold", "["),
        run("Italic", "[bbbb]] c")
    );

    assert_eq!(through_fountain(&runs), "a[[[bbbb]] c");
}

#[test]
fn blanks_that_lose_their_style_are_counted() {
    let runs = format!("{}{}{}", run("", "a"), run("Underline", " "), run("", "b"));

    let (_, loss) = read_fdx(&one_paragraph("Action", &runs)).unwrap();

    assert_eq!(loss.styles, 1);
}

/// Small deterministic generator, so the sequences are the same on every run.
fn next_random(state: &mut u64) -> usize {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);

    (*state >> 33) as usize
}

/// A random paragraph of runs: their style, their text.
fn random_runs(state: &mut u64) -> Vec<(Style, String)> {
    const PIECES: [&str; 8] = ["\\", "*", "_", "[", "]", "/", "a", " "];
    let styles = all_styles();
    let mut runs: Vec<(Style, String)> = Vec::new();

    for _ in 0..=next_random(state) % 4 {
        let style = Style::parse(styles[next_random(state) % styles.len()]);
        let text: String = (0..=next_random(state) % 4)
            .map(|_| PIECES[next_random(state) % PIECES.len()])
            .collect();

        match runs.last_mut() {
            Some((last, joined)) if *last == style => joined.push_str(&text),
            _ => runs.push((style, text)),
        }
    }

    runs
}

/// The Fountain line of `runs` read back: each visible character with its style.
fn read_back(runs: &[(Style, String)]) -> (Vec<(char, Style)>, usize) {
    let xml: String = runs
        .iter()
        .map(|(style, text)| run(&style.attr().unwrap_or_default(), text))
        .collect();
    let (script, loss) = read_fdx(&one_paragraph("Action", &xml)).unwrap();
    let parsed = parse(&write(&script));
    let [Element::Action(line)] = parsed.elements.as_slice() else {
        panic!("{xml}: {:?}", parsed.elements);
    };
    let seen = visible_runs(line)
        .iter()
        .flat_map(|(m, t)| {
            assert!(!m.note && !m.boneyard, "{xml} -> {line}");
            let style = Style {
                bold: m.bold,
                italic: m.italic,
                underline: m.underline,
            };
            t.chars().map(move |c| (c, style))
        })
        .collect();

    (seen, loss.styles)
}

/// The characters whose style is checked: not the blanks at the edge of a run (they stand
/// outside its marks), and none at all in a run of blanks.
fn checked(runs: &[(Style, String)]) -> Vec<(char, Option<Style>)> {
    let mut out = Vec::new();

    for (style, text) in runs {
        let lead = text.chars().count() - text.trim_start().chars().count();
        let end = text.trim_end().chars().count();
        let blank = text.trim().is_empty();

        for (i, c) in text.chars().enumerate() {
            let outer = c.is_whitespace() && (i < lead || i >= end || blank);
            out.push((c, if outer { None } else { Some(*style) }));
        }
    }

    out
}

#[test]
fn random_runs_keep_their_text_and_count_lost_style() {
    let mut state = 7;

    for _ in 0..20_000 {
        let runs = random_runs(&mut state);
        let all: String = runs.iter().map(|(_, t)| t.as_str()).collect();
        if all.trim().is_empty() {
            continue;
        }

        let (seen, lost) = read_back(&runs);
        let wanted = checked(&runs);
        let text: String = seen.iter().map(|(c, _)| *c).collect();
        assert_eq!(text, all.trim(), "{runs:?}");

        // The paragraph's outer blanks are not kept; skip them on the wanted side.
        let skipped = all.len() - all.trim_start().len();
        let wanted = &wanted[skipped..skipped + seen.len()];
        let same = seen
            .iter()
            .zip(wanted)
            .all(|((_, s), (_, w))| w.is_none_or(|w| *s == w));
        let blank_run_lost = runs
            .iter()
            .any(|(s, t)| *s != Style::default() && t.trim().is_empty());
        assert!(same || lost > 0, "{runs:?} -> {seen:?}");
        assert!(!blank_run_lost || lost > 0, "{runs:?}");
    }
}
