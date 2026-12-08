use super::wrap::wrap;
use super::*;
use crate::parse;
use klappe_model::LineSlack;

/// Pages of `text` with `body_lines` rows each, English words.
fn lay(text: &str, body_lines: usize) -> Pagination {
    let mut options = PageOptions::new(PageSize::Letter, Words::ENGLISH);
    options.body_lines = body_lines;

    paginate(&parse(text).elements, &options)
}

/// `(row, x, text)` of every line of page `n` (from 1).
fn page(p: &Pagination, n: usize) -> Vec<(usize, usize, String)> {
    p.pages[n - 1]
        .lines
        .iter()
        .map(|l| (l.row, l.x, l.text.clone()))
        .collect()
}

fn row(row: usize, x: usize, text: &str) -> (usize, usize, String) {
    (row, x, text.to_string())
}

#[test]
fn wraps_at_spaces_and_cuts_long_words() {
    let text = "aaa bbb ccc";

    assert_eq!(wrap(text, 7), [0..7, 8..11]);
    assert_eq!(wrap(text, 20), vec![0..11]);
    assert_eq!(wrap("abcdefgh ij", 3), [0..3, 3..6, 6..8, 9..11]);
    assert!(wrap("", 10).is_empty());
}

#[test]
fn a_page_starts_without_blank_rows() {
    let p = lay("int. room - day\n\nShort action.\n", 10);

    // The two blank rows before the heading are dropped at the top; one blank row before
    // the action stays.
    assert_eq!(
        page(&p, 1),
        [row(0, 0, "INT. ROOM - DAY"), row(2, 0, "Short action.")]
    );
    assert_eq!(p.scenes[0].lines, 3);
}

#[test]
fn a_heading_never_stands_alone_at_the_page_end() {
    // 7 rows of action fill rows 0 to 6; the heading would take row 9 (two blanks, row 9
    // is the last), with nothing of its scene below.
    let text = "a\nb\nc\nd\ne\nf\ng\n\nINT. NEXT - DAY\n\nx\ny\nz\n";
    let p = lay(text, 10);

    assert_eq!(p.pages.len(), 2);
    assert!(page(&p, 1).iter().all(|(_, _, t)| t != "INT. NEXT - DAY"));
    assert_eq!(page(&p, 2)[0], row(0, 0, "INT. NEXT - DAY"));
    assert_eq!(p.scenes[0].page, 2);
    assert_eq!(p.scenes[0].row, 0);
}

#[test]
fn a_heading_stays_when_two_lines_follow_it() {
    // Space for the heading (rows 7-9 are 2 blanks and the heading at 9 is too late), so
    // with 4 rows of action ahead the heading sits at row 6 and its two lines follow.
    let text = "a\nb\nc\nd\n\nINT. NEXT - DAY\n\nx\ny\nz\n";
    let p = lay(text, 14);

    // rows: a-d 0-3, blanks 4-5, heading 6, blank 7, x 8, y 9, z 10
    assert_eq!(p.pages.len(), 1);
    assert_eq!(page(&p, 1)[4], row(6, 0, "INT. NEXT - DAY"));
}

#[test]
fn action_splits_between_sentences_and_keeps_two_rows() {
    // The first action takes rows 0-4; the second starts at row 6 and has room for 4 rows.
    // Cutting after the fourth sentence would leave one row for the next page, so the cut
    // is after the third.
    let text = "a\nb\nc\nd\ne\n\nOne.\nTwo.\nThree.\nFour.\nFive.\n";
    let p = lay(text, 10);

    let first: Vec<_> = page(&p, 1).into_iter().skip(5).collect();
    assert_eq!(
        first,
        [row(6, 0, "One."), row(7, 0, "Two."), row(8, 0, "Three.")]
    );
    assert_eq!(page(&p, 2), [row(0, 0, "Four."), row(1, 0, "Five.")]);
}

#[test]
fn dialogue_splits_with_more_and_contd() {
    let text = "a\nb\nc\nd\ne\n\nANNA\nD1.\nD2.\nD3.\nD4.\n";
    let p = lay(text, 10);

    let first: Vec<_> = page(&p, 1).into_iter().skip(5).collect();
    assert_eq!(
        first,
        [
            row(6, 22, "ANNA"),
            row(7, 10, "D1."),
            row(8, 10, "D2."),
            row(9, 22, "(MORE)")
        ]
    );
    assert_eq!(
        page(&p, 2),
        [
            row(0, 22, "ANNA (CONT'D)"),
            row(1, 10, "D3."),
            row(2, 10, "D4.")
        ]
    );
}

#[test]
fn the_words_follow_the_project() {
    let text = "a\nb\nc\nd\ne\n\nANNA\nD1.\nD2.\nD3.\nD4.\n";
    let mut options = PageOptions::new(PageSize::A4, Words::GERMAN);
    options.body_lines = 10;
    let p = paginate(&parse(text).elements, &options);

    assert_eq!(page(&p, 1)[8], row(9, 22, "(WEITER)"));
    assert_eq!(page(&p, 2)[0], row(0, 22, "ANNA (FORTS.)"));
}

#[test]
fn a_dialogue_of_two_rows_is_not_cut() {
    // The name and one row fit, the second row would not: the dialogue moves as a whole.
    let text = "a\nb\nc\nd\ne\nf\ng\n\nANNA\nOne.\nTwo.\n";
    let p = lay(text, 10);

    assert_eq!(p.pages.len(), 2);
    assert_eq!(page(&p, 2)[0], row(0, 22, "ANNA"));
}

#[test]
fn a_dialogue_breaks_before_a_parenthetical() {
    let text = "a\nb\nc\nd\n\nANNA\nOne.\nTwo.\n(softly)\nThree.\nFour.\n";
    let p = lay(text, 10);

    // rows: a-d 0-3, blank 4, name 5, One 6, Two 7, then (MORE) at 8; "(softly)" and
    // what follows is on page 2 under the name with (CONT'D).
    assert_eq!(page(&p, 1).last(), Some(&row(8, 22, "(MORE)")));
    assert_eq!(page(&p, 2)[0], row(0, 22, "ANNA (CONT'D)"));
    assert_eq!(page(&p, 2)[1], row(1, 16, "(softly)"));
}

#[test]
fn dual_dialogue_stands_side_by_side() {
    let text = "ANNA\nLeft one two.\n\nBEN ^\nRight.\n";
    let p = lay(text, 10);

    assert_eq!(
        page(&p, 1),
        [
            row(0, 6, "ANNA"),
            row(0, 37, "BEN"),
            row(1, 0, "Left one two."),
            row(1, 31, "Right."),
        ]
    );
}

#[test]
fn a_forced_page_break_starts_a_page() {
    let p = lay("First.\n\n===\n\nSecond.\n", 10);

    assert_eq!(p.pages.len(), 2);
    assert_eq!(page(&p, 2), [row(0, 0, "Second.")]);
}

#[test]
fn contd_after_action_is_optional() {
    let text = "ANNA\nHi.\n\nShe waits.\n\nANNA\nAgain.\n";
    let off = lay(text, 20);
    let mut options = PageOptions::new(PageSize::A4, Words::ENGLISH);
    options.body_lines = 20;
    options.contd_after_action = ContdAfterAction::On;
    let on = paginate(&parse(text).elements, &options);

    let cues = |p: &Pagination| -> Vec<String> {
        page(p, 1)
            .into_iter()
            .filter(|(_, x, _)| *x == 22)
            .map(|(_, _, t)| t)
            .collect()
    };
    assert_eq!(cues(&off), ["ANNA", "ANNA"]);
    assert_eq!(cues(&on), ["ANNA", "ANNA (CONT'D)"]);
}

#[test]
fn a_cue_that_says_contd_gets_no_second_one() {
    let text = "ANNA\nHi.\n\nShe waits.\n\nANNA (V.O.) (CONT'D)\nAgain.\n";
    let mut options = PageOptions::new(PageSize::A4, Words::ENGLISH);
    options.body_lines = 20;
    options.contd_after_action = ContdAfterAction::On;
    let on = paginate(&parse(text).elements, &options);

    let cues: Vec<String> = page(&on, 1)
        .into_iter()
        .filter(|(_, x, _)| *x == 22)
        .map(|(_, _, t)| t)
        .collect();
    assert_eq!(cues, ["ANNA", "ANNA (V.O.) (CONT'D)"]);
}

#[test]
fn a_cue_with_contd_in_any_spelling_or_place_gets_no_second_one() {
    let cases = [
        ("ANNA (cont'd)", "CONT'D"),
        ("ANNA (WEITER)", "FORTS."),
        ("ANNA (weiter)", "CONT'D"),
        ("ANNA (forts.)", "FORTS."),
        ("ANNA (CONT'D) (V.O.)", "CONT'D"),
        ("ANNA (V.O.) (cont'd) (O.S.)", "FORTS."),
        ("ANNA (CONT\u{2019}D)", "CONT'D"),
    ];

    for (cue, contd) in cases {
        assert_eq!(block::with_contd(cue, contd), cue, "{cue}");
    }
    assert_eq!(
        block::with_contd("ANNA (V.O.)", "CONT'D"),
        "ANNA (V.O.) (CONT'D)"
    );
}

#[test]
fn transition_and_centered_are_set_in_their_places() {
    let p = lay(">THE END<\n\nCUT TO:\n", 10);

    // 7 characters centred in 60 columns (53 free, 26 to the left), a 7-character transition at the right edge.
    assert_eq!(page(&p, 1), [row(0, 26, "THE END"), row(2, 53, "CUT TO:")]);
}

#[test]
fn a_scene_is_measured_in_eighths_of_a_page() {
    // A heading (1 row) and an action of 18 rows after a blank: 20 rows of 55, 20/55 of a
    // page is 2.9 eighths, rounded up to 3.
    let lines = (0..18)
        .map(|i| format!("l{i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let text = format!("INT. A - DAY\n\n{lines}\n");
    let p = lay(&text, PageSize::Letter.body_lines());

    assert_eq!(p.scenes[0].lines, 20);
    assert_eq!(p.scenes[0].eighths, 3);
    assert_eq!(length_text(3), "3/8");
}

#[test]
fn a_tiny_scene_is_an_eighth_and_a_full_page_is_eight() {
    let p = lay("INT. A - DAY\n", 55);
    assert_eq!(p.scenes[0].eighths, 1);

    let lines = (0..53)
        .map(|i| format!("l{i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let p = lay(&format!("INT. A - DAY\n\n{lines}\n"), 55);
    assert_eq!(p.scenes[0].lines, 55);
    assert_eq!(p.scenes[0].eighths, 8);
    assert_eq!(p.eighths(), 8);
    assert_eq!(length_text(8), "1");
    assert_eq!(length_text(19), "2 3/8");
    assert!((p.minutes() - 1.0).abs() < f64::EPSILON);
}

#[test]
fn the_paper_decides_the_rows_of_a_page() {
    assert_eq!(PageSize::Letter.body_lines(), 55);
    assert_eq!(PageSize::A4.body_lines(), 59);
}

#[test]
fn lines_point_back_to_their_element_and_offset() {
    let p = lay("One. Two.\nThree.\n", 10);
    let lines = &p.pages[0].lines;

    assert_eq!(
        lines
            .iter()
            .map(|l| (l.element, l.offset))
            .collect::<Vec<_>>(),
        [(0, 0), (0, 10)]
    );
}

#[test]
fn a_scene_number_is_carried_on_its_heading_line() {
    let p = lay("INT. A - DAY #12#\n\nText.\n", 10);

    assert_eq!(p.pages[0].lines[0].number.as_deref(), Some("12"));
}

/// The demo and example screenplays lay out without panics, within the page.
#[test]
fn the_example_screenplays_lay_out() {
    let texts = [
        include_str!("../../../../testdata/beispiel.klappe/drehbuch.fountain"),
        include_str!("../../../../demo/beispiel-de.klappe/drehbuch.fountain"),
        include_str!("../../../../demo/beispiel-en.klappe/drehbuch.fountain"),
    ];

    for text in texts {
        for size in [PageSize::A4, PageSize::Letter] {
            let p = paginate(
                &parse(text).elements,
                &PageOptions::new(size, Words::GERMAN),
            );

            assert!(!p.pages.is_empty());
            assert!(!p.scenes.is_empty());
            for page in &p.pages {
                assert!(page.lines.iter().all(|l| l.row < size.body_lines()));
            }
        }
    }
}

/// A block taller than a page with no cut place is cut at rows, not lost or looped on.
#[test]
fn a_block_taller_than_a_page_is_cut_at_rows() {
    let words = (0..12)
        .map(|i| format!("w{i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let p = lay(&format!("ANNA\nx\n\nBEN ^\n{words}\n"), 5);

    assert!(p.pages.len() >= 3);
    let total: usize = p
        .pages
        .iter()
        .flat_map(|pg| &pg.lines)
        .filter(|l| !l.added)
        .count();
    assert_eq!(total, 1 + 1 + 1 + 12);
}

#[test]
fn more_and_the_repeated_name_are_marked_as_added() {
    let p = lay("a\nb\nc\nd\ne\n\nANNA\nD1.\nD2.\nD3.\nD4.\n", 10);
    let added = |n: usize| -> Vec<String> {
        p.pages[n]
            .lines
            .iter()
            .filter(|l| l.added)
            .map(|l| l.text.clone())
            .collect()
    };

    assert_eq!(added(0), ["(MORE)"]);
    assert_eq!(added(1), ["ANNA (CONT'D)"]);
}

#[test]
fn a_sentence_does_not_end_at_an_abbreviation() {
    use super::block::sentence_starts;

    let text = "Dr. Meyer sah Hr. Roth, z. B. Mrs. Lee. Dann ging er. Nr. 5 blieb.";
    let starts: Vec<&str> = sentence_starts(text).iter().map(|&i| &text[i..]).collect();

    assert_eq!(starts, ["Dann ging er. Nr. 5 blieb.", "Nr. 5 blieb."]);
}

/// A4 page, 52 rows of action, then a heading with `next` after it: the heading would
/// stand at row 54 with the block unable to start below it.
fn heading_before(next: &str) -> Pagination {
    let filler: Vec<String> = (0..52).map(|i| format!("Filler {i}.")).collect();
    let text = format!("{}\n\nINT. NEXT - DAY\n\n{next}\n", filler.join("\n"));

    lay(&text, PageSize::A4.body_lines())
}

fn heading_is_on_page(p: &Pagination, n: usize) -> bool {
    p.pages[n - 1]
        .lines
        .iter()
        .any(|l| l.text == "INT. NEXT - DAY")
}

#[test]
fn a_heading_moves_on_when_one_long_sentence_cannot_follow_it() {
    let sentence = ["word"; 5].join("\n");
    let p = heading_before(&sentence);

    assert!(!heading_is_on_page(&p, 1));
    assert!(heading_is_on_page(&p, 2));
}

#[test]
fn a_heading_moves_on_when_a_one_sentence_dialogue_cannot_follow_it() {
    let p = heading_before("ANNA\nOne\ntwo\nthree\nfour");

    assert!(!heading_is_on_page(&p, 1));
    assert!(heading_is_on_page(&p, 2));
}

#[test]
fn a_heading_moves_on_when_a_dual_dialogue_cannot_follow_it() {
    let p = heading_before("ANNA\nOne\ntwo\nthree\nfour\n\nBEN ^\nFive");

    assert!(!heading_is_on_page(&p, 1));
    assert!(heading_is_on_page(&p, 2));
}

#[test]
fn a_hard_line_break_is_not_a_sentence_start() {
    use super::block::sentence_starts;

    let text = "no stop here\nstill the same one. A new one\nstarts here";
    let starts: Vec<&str> = sentence_starts(text).iter().map(|&i| &text[i..]).collect();

    assert_eq!(starts, ["A new one\nstarts here"]);
}

#[test]
fn a_number_before_a_full_stop_still_ends_the_sentence() {
    use super::block::sentence_starts;

    let text = "It was number 7. Then it left.";

    assert_eq!(sentence_starts(text), [17]);
}

/// Whether a heading is the last thing on a page that another page follows; at the very end
/// of the script it may be.
fn heading_ends_a_page(p: &Pagination) -> bool {
    let followed = p.pages.len().saturating_sub(1);

    p.pages.iter().take(followed).any(|page| {
        let last = page.lines.iter().map(|l| l.row).max();
        page.lines
            .iter()
            .any(|l| Some(l.row) == last && l.kind == PageKind::Heading)
    })
}

#[test]
fn a_heading_starts_the_block_taller_than_a_page_under_it() {
    let items: Vec<String> = (0..70).map(|i| format!("item {i}")).collect();
    let p = heading_before(&items.join("\n"));

    assert!(heading_is_on_page(&p, 1));
    assert!(!heading_ends_a_page(&p));
    assert!(p.pages[0].lines.iter().any(|l| l.text == "item 0"));
}

#[test]
fn a_heading_before_an_empty_scene_does_not_end_a_page() {
    let p = heading_before("INT. EMPTY - DAY\n\nText after it.");

    assert!(!heading_ends_a_page(&p));
    assert!(!heading_is_on_page(&p, 1));
}

/// Every kind of block after a heading, with the heading at every row near the page end:
/// the heading is never the last thing on a page.
#[test]
fn a_heading_is_never_last_on_a_page() {
    let tall: Vec<String> = (0..70).map(|i| format!("item {i}")).collect();
    let nexts = [
        "One sentence\nover\nfour\nrows".to_string(),
        "A. B. C. D. E.\nF.".to_string(),
        "ANNA\nOne\ntwo\nthree\nfour".to_string(),
        "ANNA\nOne.\nTwo.\nThree.".to_string(),
        "ANNA\nOne\ntwo\nthree\nfour\n\nBEN ^\nFive".to_string(),
        "ANNA\n(softly)\nOne".to_string(),
        "INT. EMPTY - DAY".to_string(),
        "INT. EMPTY - DAY\n\nText after it.".to_string(),
        "CUT TO:".to_string(),
        ">CENTRED<".to_string(),
        "~Sing the\n~song".to_string(),
        "Short.".to_string(),
        tall.join("\n"),
    ];

    for next in &nexts {
        for filler in 30..59 {
            let rows: Vec<String> = (0..filler).map(|i| format!("Filler {i}.")).collect();
            let text = format!("{}\n\nINT. NEXT - DAY\n\n{next}\n", rows.join("\n"));
            let p = lay(&text, PageSize::A4.body_lines());

            assert!(!heading_ends_a_page(&p), "{filler} rows, then {next:?}");
        }
    }
}

#[test]
fn a_date_and_a_quoted_abbreviation_do_not_end_a_sentence() {
    use super::block::sentence_starts;

    let text =
        "Er rief „Dr. Meyer kam. Dann ging er am 3. Mai heim. Am 12. Mai nicht. (Mr. Lee) blieb.";
    let starts: Vec<&str> = sentence_starts(text).iter().map(|&i| &text[i..]).collect();

    assert_eq!(
        starts,
        [
            "Dann ging er am 3. Mai heim. Am 12. Mai nicht. (Mr. Lee) blieb.",
            "Am 12. Mai nicht. (Mr. Lee) blieb.",
            "(Mr. Lee) blieb."
        ]
    );
}

#[test]
fn emphasis_prints_without_its_marks() {
    let p = lay("Sie ist **sehr** *müde* und _allein_ \\* fertig.\n", 10);

    assert_eq!(
        page(&p, 1),
        [row(0, 0, "Sie ist sehr müde und allein * fertig.")]
    );
}

#[test]
fn a_row_breaks_after_the_characters_a_reader_sees() {
    // 55 columns of text and `**bb**`: 61 typed characters, 57 seen, so one row.
    let text = format!("{}**bb**\n", "aaaa ".repeat(11));
    let p = lay(&text, 10);

    assert_eq!(p.pages[0].lines.len(), 1);
    assert_eq!(
        p.pages[0].lines[0].text,
        format!("{}bb", "aaaa ".repeat(11))
    );
}

/// `(start, end, bold, italic, underline)` of the runs of the first line.
fn marked(p: &Pagination, row: usize) -> Vec<(usize, usize, bool, bool, bool)> {
    p.pages[0].lines[row]
        .runs
        .iter()
        .map(|r| {
            (
                r.start,
                r.end,
                r.marks.bold,
                r.marks.italic,
                r.marks.underline,
            )
        })
        .collect()
}

#[test]
fn a_line_carries_its_runs() {
    let p = lay("Sie ist **sehr** *müde* und _allein_.\n", 10);

    // `Sie ist sehr müde und allein.`
    assert_eq!(
        marked(&p, 0),
        [
            (0, 8, false, false, false),
            (8, 12, true, false, false),
            (12, 13, false, false, false),
            (13, 17, false, true, false),
            (17, 22, false, false, false),
            (22, 28, false, false, true),
            (28, 29, false, false, false),
        ]
    );
}

#[test]
fn an_emphasis_goes_on_in_the_next_row() {
    // 55 columns, then `bold` fits the row, `words here` does not.
    let text = format!("{}***bold words here*** end\n", "aaaa ".repeat(11));
    let p = lay(&text, 10);
    let lines = &p.pages[0].lines;

    assert_eq!(lines[0].text, format!("{}bold", "aaaa ".repeat(11)));
    assert_eq!(lines[1].text, "words here end");
    assert!(lines[0]
        .runs
        .last()
        .is_some_and(|r| r.marks.bold && r.marks.italic));
    assert_eq!(marked(&p, 1)[0], (0, 10, true, true, false));
    assert_eq!(marked(&p, 1)[1], (10, 14, false, false, false));
}

#[test]
fn a_cut_page_keeps_the_text_unmarked() {
    // A block that a page cuts between sentences prints without marks on both pages.
    let text = "a\nb\nc\n\n**Eins zwei.** Drei vier. *Fuenf sechs.* Sieben.\nAchtes Wort.\n";
    let p = lay(text, 8);
    let all: Vec<&str> = p
        .pages
        .iter()
        .flat_map(|p| &p.lines)
        .map(|l| l.text.as_str())
        .collect();

    assert!(all.iter().all(|t| !t.contains('*')), "{all:?}");
}

/// The texts of the lines of page 1 of `text`, with the line slack on or off.
fn rows_with(text: &str, slack: LineSlack) -> Vec<String> {
    let mut options = PageOptions::new(PageSize::Letter, Words::ENGLISH);
    options.line_slack = slack;
    let pages = paginate(&parse(text).elements, &options);

    pages.pages[0]
        .lines
        .iter()
        .map(|l| l.text.clone())
        .collect()
}

/// `ANNA` and the rows of a dialogue of `text`.
fn said(text: &str, slack: LineSlack) -> Vec<String> {
    rows_with(&format!("ANNA\n{text}\n"), slack)[1..].to_vec()
}

#[test]
fn a_last_word_stays_on_the_row_above_with_slack() {
    let head = "a".repeat(33);
    let text = format!("{head} bb");

    assert_eq!(said(&text, LineSlack::Off), [head.clone(), "bb".into()]);
    assert_eq!(said(&text, LineSlack::On), [format!("{head} bb")]);
}

#[test]
fn a_word_over_the_slack_still_wraps() {
    let head = "a".repeat(33);
    let text = format!("{head} bbbb");

    assert_eq!(said(&text, LineSlack::On), [head, "bbbb".into()]);
}

#[test]
fn two_last_words_are_left_alone() {
    let head = "a".repeat(33);
    let text = format!("{head} bb cc");

    assert_eq!(said(&text, LineSlack::On), [head, "bb cc".into()]);
}

#[test]
fn a_forced_break_keeps_its_words() {
    let head = "a".repeat(33);
    let text = format!("{head} bb\n{head} cc");

    // The first line ends at a break of the author: no paragraph end, no pulling.
    assert_eq!(
        said(&text, LineSlack::On),
        [head.clone(), "bb".into(), format!("{head} cc")]
    );
}

#[test]
fn full_width_elements_get_no_slack() {
    let head = "a".repeat(58);
    let action = format!("{head} bb\n");
    let heading = format!("INT. {} BB - DAY\n", "A".repeat(49));

    for text in [action, heading] {
        assert_eq!(
            rows_with(&text, LineSlack::On),
            rows_with(&text, LineSlack::Off)
        );
        assert_eq!(rows_with(&text, LineSlack::On).len(), 2, "{text}");
    }
}

/// No row of any element runs past the text area, so the scene number and the revision mark
/// on the right stay clear.
#[test]
fn no_row_runs_over_the_text_edge_with_slack() {
    let words = "ab cde fghij klmnopq r stuvwxyz ".repeat(12);
    let text = format!(
        "INT. {words}- DAY\n\n{words}\n\nANNA\n({words})\n{words}\n\n> {words}\n\n> {words}<\n"
    );
    let mut options = PageOptions::new(PageSize::A4, Words::ENGLISH);
    options.line_slack = LineSlack::On;

    for page in paginate(&parse(&text).elements, &options).pages {
        for line in page.lines {
            let end = line.x + line.text.chars().count();
            assert!(end <= TEXT_COLUMNS, "{end}: {}", line.text);
        }
    }
}

#[test]
fn a_transition_gets_no_slack() {
    let head = "A".repeat(58);
    let text = format!("Text.\n\n> {head} BB\n");

    assert_eq!(
        rows_with(&text, LineSlack::On),
        rows_with(&text, LineSlack::Off)
    );
    assert_eq!(rows_with(&text, LineSlack::On).len(), 3);
}

#[test]
fn centred_text_gets_no_slack() {
    let head = "a".repeat(58);
    let text = format!("Text.\n\n> {head} bb <\n");

    assert_eq!(
        rows_with(&text, LineSlack::On),
        rows_with(&text, LineSlack::Off)
    );
    assert_eq!(rows_with(&text, LineSlack::On).len(), 3);
}

#[test]
fn a_dual_dialogue_gets_no_slack() {
    let head = "a".repeat(27);
    let text = format!("ANNA\n{head} bb\n\nBOB ^\n{head} bb\n");
    let on = rows_with(&text, LineSlack::On);

    assert_eq!(on, rows_with(&text, LineSlack::Off));
    assert!(on.contains(&"bb".to_string()), "{on:?}");
}
