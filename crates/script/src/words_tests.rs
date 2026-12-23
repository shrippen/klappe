//! The project's own words (K-24): how they are read, written and offered. Each test sets its
//! own words; they hold per thread.

use klappe_model::{Daylight, ScriptLanguage, WordList, WordLists};

use crate::{
    heading_place, heading_setting, heading_time, is_built_in_word, parse, parse_located, read_fdx,
    suggest, text_kinds, use_words, write, write_fdx, Context, Element, Stage, TextKind,
    Vocabulary,
};

fn words() -> WordLists {
    let mut lists = WordLists::default();
    for (list, word) in [
        (WordList::Prefixes, "TRAUM"),
        (WordList::Times, "VORABEND"),
        (WordList::Extensions, "FUNK"),
        (WordList::Transitions, "REISSSCHWENK."),
    ] {
        lists.add(list, word.to_owned(), Daylight::Day);
    }

    lists
}

fn german() {
    use_words(&words(), Some(ScriptLanguage::De));
}

fn heading(text: &str) -> Element {
    Element::SceneHeading {
        text: text.into(),
        number: None,
    }
}

fn offered(book: &str, line: &str, ctx: Context) -> Vec<String> {
    let vocab = Vocabulary::from_located(&parse_located(book));

    suggest(&vocab, line, 99, ctx)
        .map(|s| s.options)
        .unwrap_or_default()
}

#[test]
fn an_own_prefix_reads_as_a_heading() {
    german();
    let text = "TRAUM HOF - VORABEND\n\nTRAUM. TURM\n\nTraum und Wirklichkeit.\n";

    let elements = parse(text).elements;

    assert_eq!(elements[0], heading("TRAUM HOF - VORABEND"));
    assert_eq!(elements[1], heading("TRAUM. TURM"));
    assert!(matches!(elements[2], Element::Action(_)));
    assert_eq!(heading_place("TRAUM HOF - VORABEND"), "HOF");
    assert_eq!(
        heading_time("TRAUM HOF - VORABEND").as_deref(),
        Some("VORABEND")
    );
    assert_eq!(heading_setting("TRAUM HOF"), None);
}

#[test]
fn without_the_word_the_line_is_no_heading() {
    use_words(&WordLists::default(), None);

    let elements = parse("TRAUM HOF\n\nx\n").elements;

    assert!(matches!(elements[0], Element::Action(_)));
}

#[test]
fn the_kinds_of_the_same_text_follow_the_words() {
    let text = "\nTRAUM HOF\n\n";
    use_words(&WordLists::default(), None);
    assert_eq!(text_kinds(text)[1], TextKind::Action);

    german();

    assert_eq!(text_kinds(text)[1], TextKind::Heading);
}

#[test]
fn an_own_prefix_is_forced_when_written() {
    german();
    let script = parse("TRAUM HOF - TAG\n\nStille.\n");

    let text = write(&script);

    assert!(text.starts_with(".TRAUM HOF - TAG\n"), "{text}");
    assert_eq!(parse(&text).elements, script.elements);
    // As another program reads it: forced, so still a heading.
    use_words(&WordLists::default(), None);
    assert_eq!(parse(&text).elements, script.elements);
}

#[test]
fn own_words_survive_final_draft() {
    german();
    let script = parse(
        "TRAUM HOF - VORABEND\n\nANNA (FUNK)\nJa.\n\n>REISSSCHWENK.\n\nINT. SAAL - TAG\n\nx\n",
    );

    let (xml, _) = write_fdx(&script);
    let (back, _) = read_fdx(&xml).unwrap();

    assert_eq!(back.elements, script.elements);
    assert_eq!(parse(&write(&back)).elements, script.elements);
}

#[test]
fn own_words_are_offered_after_the_books_own() {
    german();
    let book = "EXT. HOF - NACHT\n\nANNA (V.O.)\nJa.\n";

    assert_eq!(offered(book, ".TR", Context::Heading), [".TRAUM "]);
    assert_eq!(offered(book, "TR", Context::Heading), [".TRAUM "]);
    assert_eq!(
        offered(book, "INT. X - VOR", Context::Heading),
        ["VORABEND"]
    );
    assert_eq!(offered(book, "ANNA (FU", Context::Cue), ["(FUNK)"]);
    let prefixes = offered(book, "", Context::Heading);
    assert_eq!(prefixes.first().map(String::as_str), Some("EXT. "));
    assert_eq!(prefixes.last().map(String::as_str), Some(".TRAUM "));
    let extensions = offered(book, "ANNA (", Context::Cue);
    assert_eq!(extensions.first().map(String::as_str), Some("(V.O.)"));
}

#[test]
fn a_transition_line_offers_the_transitions() {
    german();
    let book = "x\n\n>ABBLENDE.\n\ny\n";

    let all = offered(book, "", Context::Transition);

    assert_eq!(all.first().map(String::as_str), Some(">ABBLENDE."));
    assert!(all.contains(&">SCHNITT AUF:".to_owned()));
    assert!(all.contains(&">REISSSCHWENK.".to_owned()));
    assert!(!all.contains(&"CUT TO:".to_owned()));
    assert_eq!(offered(book, ">sch", Context::Line).len(), 2);
    assert_eq!(offered(book, "REIS", Context::Line), [">REISSSCHWENK."]);
    assert!(offered(book, "Schnitt", Context::Line).is_empty());
    assert!(offered(book, ">SCHNITT AUF:", Context::Line).is_empty());
    let stage = suggest(&Vocabulary::default(), "SCHN", 0, Context::Line).map(|s| s.stage);
    assert_eq!(stage, Some(Stage::Transition));
}

#[test]
fn english_transitions_end_in_to_without_the_mark() {
    use_words(&WordLists::default(), Some(ScriptLanguage::En));

    assert_eq!(offered("", "CUT ", Context::Line), ["CUT TO:"]);
    assert_eq!(offered("", ">CUT", Context::Line), [">CUT TO:"]);
    assert_eq!(offered("", "FADE O", Context::Line), [">FADE OUT."]);
}

// Review #668: a known figure in capitals is no start of a transition.
#[test]
fn a_figure_name_offers_no_transition() {
    german();
    let book = "INT. SAAL - TAG\n\nHART\nJa.\n\nx\n";

    assert!(offered(book, "HART", Context::Line).is_empty());
    assert_eq!(
        offered(book, ">HART", Context::Line),
        [">HARTER SCHNITT AUF:"]
    );
}

#[test]
fn only_a_transition_with_the_mark_is_preselected() {
    german();
    let marked = |line: &str| {
        let found = suggest(&Vocabulary::default(), line, 0, Context::Line);
        found.and_then(|s| s.preselected(line))
    };

    assert_eq!(marked(">SCH"), Some(0));
    assert_eq!(marked("SCHN"), None);
    // Other choices are marked: a heading being forced.
    assert_eq!(marked("."), Some(0));
}

#[test]
fn built_in_words_are_known() {
    assert!(is_built_in_word(WordList::Prefixes, "INT"));
    assert!(is_built_in_word(WordList::Prefixes, "Innen"));
    assert!(is_built_in_word(WordList::Extensions, "v.o."));
    assert!(is_built_in_word(WordList::Transitions, "CUT TO:"));
    assert!(!is_built_in_word(WordList::Prefixes, "TRAUM"));
}
