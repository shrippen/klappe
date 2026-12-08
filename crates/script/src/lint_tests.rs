//! The format check (K-23).

use klappe_model::FormatCheck;

use crate::{check, Finding};

use FormatCheck::*;

fn problems(text: &str) -> Vec<(usize, FormatCheck)> {
    check(text).iter().map(|f| (f.line, f.problem)).collect()
}

const NONE: Vec<(usize, FormatCheck)> = Vec::new();

#[test]
fn a_cue_in_lower_case_is_found() {
    let text = "INT. SAAL - TAG\n\nanna\nHallo.\n\nANNA\nJa.\n";

    assert_eq!(
        check(text),
        [Finding {
            line: 2,
            start: 0,
            end: 4,
            problem: LowercaseCharacter
        }]
    );
}

#[test]
fn a_cue_in_capitals_or_with_a_blank_below_is_no_finding() {
    assert_eq!(problems("INT. SAAL - TAG\n\nANNA\nHallo.\n"), NONE);
    assert_eq!(problems("INT. SAAL - TAG\n\nanna\n\nHallo.\n"), NONE);
}

#[test]
fn what_is_no_cue_in_capitals_is_left_alone() {
    let kept = [
        "int. saal\nEs ist kalt.",
        "cut to:\nINT. HOF - TAG",
        "anna geht!\nHallo.",
        "anna?\nHallo.",
        "!anna\nHallo.",
        "ein sehr langer Satz, der über dreißig Zeichen geht\nHallo.",
        "(leise)\nHallo.",
        "Anna zögert…\nDann geht sie.",
        "Anna sieht sich um,\ndann geht sie.",
        "Anna ruft „Hallo“\nNiemand antwortet.",
        "Anna will gehen –\naber die Tür klemmt.",
        "Auf dem Schild: Burghof\nAnna wartet.",
        "Anna (30) tritt ein\nund setzt sich.",
        "Stille\nDann ein Schuss.",
        "Anna sieht auf\nund lächelt.",
        "Plötzlich\nein Knall.",
    ];

    for body in kept {
        let text = format!("INT. SAAL - TAG\n\n{body}\n");
        assert!(
            !problems(&text).contains(&(2, LowercaseCharacter)),
            "{body:?}"
        );
    }
}

#[test]
fn a_cue_with_umlauts_has_byte_columns() {
    let text = "INT. SAAL - TAG\n\n  ärger (v.o.)\nSchluss\n\nÄRGER\nJa.\n";
    let found = check(text);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].problem, LowercaseCharacter);
    assert_eq!((found[0].start, found[0].end), (2, 15));
    assert_eq!(
        &"  ärger (v.o.)"[found[0].start..found[0].end],
        "ärger (v.o.)"
    );
}

#[test]
fn a_parenthetical_after_a_blank_line_is_found() {
    let text = "INT. SAAL - TAG\n\nANNA\nHallo.\n\n(leise)\nNoch einmal.\n";

    assert_eq!(problems(text), [(5, OrphanParenthetical)]);
}

#[test]
fn a_parenthetical_under_a_cue_or_dialogue_is_no_finding() {
    let text = "INT. SAAL - TAG\n\nANNA\n(leise)\nHallo.\n(laut)\nWas?\n";

    assert_eq!(problems(text), NONE);
}

#[test]
fn the_second_blank_line_is_found() {
    let text = "INT. SAAL - TAG\n\nEs ist kalt.\n\n\n\nEnde.\n";

    assert_eq!(problems(text), [(4, DoubleBlank), (5, DoubleBlank)]);
}

#[test]
fn one_blank_line_and_the_last_break_are_no_finding() {
    assert_eq!(
        problems("INT. SAAL - TAG\n\nEs ist kalt.\n\nEnde.\n\n"),
        NONE
    );
}

#[test]
fn blank_lines_before_the_first_element_and_on_the_title_page_are_free() {
    let text = "\n\n\nTitle: Nacht\nAuthor: A\n\n\n\nINT. SAAL - TAG\n\nText.\n";

    assert_eq!(problems(text), NONE);
}

#[test]
fn blanks_at_the_end_of_a_line_are_found() {
    let text = "INT. SAAL - TAG\n\nEs ist kalt. \nNoch\t\n";

    assert_eq!(problems(text), [(2, EdgeSpace), (3, EdgeSpace)]);
    let found = check(text);
    assert_eq!((found[0].start, found[0].end), (12, 13));
}

#[test]
fn blanks_at_the_start_count_only_outside_action_dialogue_and_centered() {
    let text =
        "  INT. SAAL - TAG\n\n   Es ist kalt.\n\nANNA\n   Hallo.\n\n> Ende <\n\n  > Schluss <\n";

    assert_eq!(problems(text), [(0, EdgeSpace)]);
    assert_eq!((check(text)[0].start, check(text)[0].end), (0, 2));
}

#[test]
fn a_heading_without_a_time_is_found() {
    let text = "INT. SAAL\n\nText.\n\nEXT. HOF - \n\nText.\n";

    assert_eq!(
        problems(text),
        [
            (0, HeadingWithoutTime),
            (4, HeadingWithoutTime),
            (4, EdgeSpace)
        ]
    );
}

#[test]
fn a_heading_with_a_time_or_forced_is_no_finding() {
    let kept = [
        "INT. SAAL - TAG",
        "INT. SAAL – NIGHT #3#",
        "INNEN. SAAL - ABEND",
        ".IM ZUG",
    ];

    for head in kept {
        assert_eq!(problems(&format!("{head}\n\nText.\n")), NONE, "{head}");
    }
}

#[test]
fn notes_and_boneyard_are_never_found() {
    let text = "INT. SAAL - TAG\n\n[[anna \nhallo \n]]\n\n/* anna\nHallo. \n\n\n(leise)\n*/\n\nEs ist kalt.\n";

    assert_eq!(problems(text), NONE);
}

#[test]
fn a_note_line_is_no_cue_or_parenthetical() {
    let text = "INT. SAAL - TAG\n\n[[anna]]\nHallo.\n\nText [[(leise)]]\n";

    assert_eq!(problems(text), NONE);
}

#[test]
fn the_title_page_is_never_found() {
    let text = "Title: Nacht \nAuthor:  A  \n   Draft date: heute\n\nINT. SAAL - TAG\n\nText.\n";

    assert_eq!(problems(text), NONE);
}

#[test]
fn crlf_lines_count_as_one_break() {
    let text = "INT. SAAL - TAG\r\n\r\nanna\r\nHallo.\r\n\r\nANNA\r\nJa.\r\n";

    assert_eq!(problems(text), [(2, LowercaseCharacter)]);
}

#[test]
fn the_example_script_has_no_finding() {
    let text = include_str!("../../../testdata/beispiel.klappe/drehbuch.fountain");

    assert_eq!(problems(text), NONE);
}

#[test]
fn findings_come_in_text_order() {
    let text = "INT. SAAL\n\nanna \nHallo.\n\n\n(leise)\n";
    let found = check(text);

    let mut sorted = found.clone();
    sorted.sort_by_key(|f| (f.line, f.start));
    assert_eq!(found, sorted);
    assert!(found.len() >= 4);
}

/// Any cut of a text with notes, boneyards, a title page and umlauts is read without a panic.
#[test]
fn every_prefix_of_a_text_is_read() {
    let text = "\nTitle: Nacht \n\n\n/* ä\n\n*/ ärger \n[[ö\nx]]\n\n  int. ÄÖ\r\nanna (v.o.)\n(\n\n\n.IM ZUG #1#\n";

    for (at, _) in text.char_indices() {
        let _ = check(&text[..at]);
    }
}

#[test]
fn a_name_with_an_extension_or_an_abbreviation_is_a_cue() {
    let known = "\nANNA\nJa.\n\nDR. MÜLLER\nJa.\n\nJEAN-LUC\nJa.\n\nO'BRIEN\nJa.\n\nO’BRIEN\nJa.\n";
    for cue in [
        "anna (off)",
        "dr. müller",
        "jean-luc",
        "o'brien (v.o.)",
        "o’brien",
    ] {
        let text = format!("INT. SAAL - TAG\n\n{cue}\nHallo.\n{known}");
        assert_eq!(problems(&text), [(2, LowercaseCharacter)], "{cue}");
    }
}

#[test]
fn a_cue_matches_its_name_however_the_capitals_are_written() {
    let cases = [
        ("großmutter", "GROßMUTTER"),
        ("großmutter", "GROSSMUTTER"),
        ("mcgregor", "@McGREGOR"),
        ("o’brien", "O'BRIEN"),
        ("o'brien", "O’BRIEN"),
    ];

    for (typed, cue) in cases {
        let text = format!("INT. SAAL - TAG\n\n{typed}\nHallo.\n\n{cue}\nJa.\n");
        assert_eq!(
            problems(&text),
            [(2, LowercaseCharacter)],
            "{typed} / {cue}"
        );
    }
}
