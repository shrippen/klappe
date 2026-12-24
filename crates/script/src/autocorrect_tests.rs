use klappe_model::{AutoRule, Autocorrect, ScriptLanguage, Switch};

use crate::autocorrect;

const DE: ScriptLanguage = ScriptLanguage::De;
const EN: ScriptLanguage = ScriptLanguage::En;

/// Types `keys` one by one behind `before` and in front of `after`, correcting each as an
/// editor does; the text as it stands then.
fn type_with(
    before: &str,
    keys: &str,
    after: &str,
    rules: &Autocorrect,
    language: ScriptLanguage,
) -> String {
    let mut head = before.to_owned();

    for key in keys.chars() {
        head.push(key);
        let text = format!("{head}{after}");
        // Typed from where `before` ends.
        let found = autocorrect(&text, head.len(), key, before.len(), rules, language);
        if let Some(done) = found {
            head.truncate(done.from);
            head.push_str(&done.put);
        }
    }

    head + after
}

fn typed(before: &str, keys: &str, language: ScriptLanguage) -> String {
    type_with(before, keys, "", &Autocorrect::default(), language)
}

/// Lines before the typed one: at the very start of a text `Er ruft:` is a title page key.
const BODY: &str = "x\n\n";

/// Each row is typed on an empty line of a screenplay.
fn check(language: ScriptLanguage, rows: &[(&str, &str)]) {
    for (keys, want) in rows {
        let done = typed(BODY, keys, language);
        assert_eq!(done, format!("{BODY}{want}"), "{keys}");
    }
}

#[test]
fn german_quotes() {
    check(
        DE,
        &[
            ("Er ruft: \"Halt!\"", "Er ruft: „Halt!“"),
            ("(\"a\")", "(„a“)"),
            ("Er sagt 'ja' dazu.", "Er sagt ‚ja‘ dazu."),
            ("Er sagt \"Sie rief 'Nein'\".", "Er sagt „Sie rief ‚Nein‘“."),
            ("Wie geht's?", "Wie geht’s?"),
            ("Er ruft ‚Wie geht's?'", "Er ruft ‚Wie geht’s?‘"),
            ("\"Warte--\"", "„Warte–“"),
            ("Er sagt -\"", "Er sagt -„"),
            ("Ein 12\" Rohr", "Ein 12\" Rohr"),
            ("\"Nr. 12\"", "„Nr. 12“"),
            ("**\"fett\"**", "**„fett“**"),
        ],
    );
}

#[test]
fn english_quotes() {
    check(
        EN,
        &[
            ("He yells \"Stop!\"", "He yells “Stop!”"),
            ("a 'yes' or", "a ‘yes’ or"),
            ("it's Anna's", "it’s Anna’s"),
            ("\"Wait--\"", "“Wait—”"),
        ],
    );
}

#[test]
fn a_name_in_capitals_keeps_its_apostrophe() {
    check(DE, &[("O'NEILL", "O'NEILL")]);
}

#[test]
fn ellipsis_and_dash() {
    check(
        DE,
        &[
            ("Nein...", "Nein…"),
            ("...und", "…und"),
            ("Nein....", "Nein…."),
            ("Ja -- nein", "Ja – nein"),
            ("Ja--.", "Ja–."),
            ("Ja ---x", "Ja ---x"),
            ("<!-- x", "<!-- x"),
            ("-->", "-->"),
            ("===", "==="),
        ],
    );
    check(EN, &[("Yes -- no", "Yes — no")]);
}

#[test]
fn two_capitals_at_the_start_of_a_word() {
    check(
        DE,
        &[
            ("DIe Uhr", "Die Uhr"),
            ("ÜBer ", "Über "),
            ("Und DAnn.", "Und Dann."),
            ("zwei PKWs ", "zwei PKWs "),
            ("zwei CDs ", "zwei CDs "),
            ("5 MHz ", "5 MHz "),
            ("DIE Uhr", "DIE Uhr"),
            ("McCOY ", "McCOY "),
            ("GmbH ", "GmbH "),
            ("A4er ", "A4er "),
            ("# AKt ", "# AKt "),
        ],
    );
}

#[test]
fn double_spaces_between_words() {
    check(
        DE,
        &[
            ("ein  Wort", "ein Wort"),
            ("ein   Wort", "ein Wort"),
            ("Ende.  ", "Ende.  "),
            ("  ", "  "),
            ("  x", "  x"),
        ],
    );

    let rules = Autocorrect::default();
    // Between two words the second space is not typed at all.
    assert_eq!(type_with("ein ", " ", "Wort", &rules, DE), "ein Wort");
    // In front of a space it stays: a word is being put in between.
    assert_eq!(
        type_with("ein", " neues", " Wort", &rules, DE),
        "ein neues Wort"
    );
    // Spaces that stood there stay while the line goes on behind them.
    assert_eq!(type_with("a  ", "x", " b", &rules, DE), "a  x b");
}

#[test]
fn speech_is_corrected_and_cues_headings_and_the_title_page_are_not() {
    let speech = "INT. SAAL - TAG\n\nANNA\n";
    assert_eq!(
        typed(speech, "DIe \"Uhr\"", DE),
        format!("{speech}Die „Uhr“")
    );

    for before in [
        "INT. SAAL ",
        ".KELLER ",
        "@McCOY ",
        "Title: Nacht\nCredit: ",
        "x\n\n[[ Frage: ",
        "x\n\n/* alt: ",
    ] {
        let keys = "-- DIe \"a\"  b... ";
        assert_eq!(
            typed(before, keys, DE),
            format!("{before}{keys}"),
            "{before}"
        );
    }

    // A cue with its speech below, edited in place.
    let rules = Autocorrect::default();
    let after = "\nJa.\n";
    assert_eq!(
        type_with("x\n\nDR. ", "'", after, &rules, DE),
        "x\n\nDR. '\nJa.\n"
    );

    // Behind a closed note the rules apply again.
    assert_eq!(typed("a [[x]] ", "\"b\"", DE), "a [[x]] „b“");
}

#[test]
fn fountain_marks_stay() {
    check(
        DE,
        &[
            ("> ENDE <", "> ENDE <"),
            ("~Lalala", "~Lalala"),
            ("# Akt I", "# Akt I"),
            ("= kurz", "= kurz"),
        ],
    );
}

#[test]
fn enter_ends_the_word() {
    assert_eq!(typed("", "Ja DIe\n", DE), "Ja Die\n");
    assert_eq!(typed("", "Ja --\n", DE), "Ja –\n");
}

#[test]
fn every_rule_can_be_switched_off() {
    let cases = [
        (AutoRule::Quotes, "\"a\" it's"),
        (AutoRule::Ellipsis, "a..."),
        (AutoRule::Dash, "a -- b"),
        (AutoRule::Capitals, "DIe "),
        (AutoRule::Spaces, "a  b"),
    ];

    for (rule, keys) in cases {
        let off = Autocorrect::default().with(rule, Switch::Off);

        assert_eq!(type_with("", keys, "", &off, DE), keys, "{}", rule.name());
        assert_ne!(typed("", keys, DE), keys, "{}", rule.name());
    }
}

#[test]
fn nothing_for_a_place_that_is_none() {
    let rules = Autocorrect::default();

    assert_eq!(autocorrect("ab", 9, 'b', 0, &rules, DE), None);
    assert_eq!(autocorrect("ab", 0, 'b', 0, &rules, DE), None);
    assert_eq!(autocorrect("ab", 2, 'x', 0, &rules, DE), None);
}

/// A cue has no speech yet while it is typed: another quote or dash would make it another figure.
#[test]
fn a_line_in_capitals_after_a_blank_line_stays() {
    check(
        DE,
        &[
            ("DR. \"NO\"", "DR. \"NO\""),
            ("MANN -- ALT", "MANN -- ALT"),
            ("ANNA 'DIE KATZE'", "ANNA 'DIE KATZE'"),
        ],
    );

    // Within a speech capitals are a shout.
    let speech = "x\n\nANNA\n";
    assert_eq!(typed(speech, "\"NEIN\"", DE), format!("{speech}„NEIN“"));
}

#[test]
fn a_shortened_word_takes_an_apostrophe() {
    check(
        DE,
        &[
            ("Hast du 'ne Zigarette?", "Hast du ’ne Zigarette?"),
            ("So 'n Quatsch", "So ’n Quatsch"),
            ("Mit 'nem, 'ner und 'nen.", "Mit ’nem, ’ner und ’nen."),
            ("Und 's geht 'Rein\n", "Und ’s geht ’Rein\n"),
            ("Er sagt 'rein' dazu.", "Er sagt ‚rein‘ dazu."),
            ("Er sagt 'neu' dazu.", "Er sagt ‚neu‘ dazu."),
        ],
    );
    check(
        EN,
        &[
            (
                "Get 'em. 'Cause it's '90s now",
                "Get ’em. ’Cause it’s ’90s now",
            ),
            ("rock 'n' roll", "rock ’n’ roll"),
            ("a 'round' one", "a ‘round’ one"),
        ],
    );
}

#[test]
fn abbreviations_keep_their_capitals() {
    check(
        DE,
        &[
            ("ein VWler ", "ein VWler "),
            ("die DJane ", "die DJane "),
            ("er OKed ", "er OKed "),
        ],
    );
}

#[test]
fn feet_and_inches_stay_straight() {
    check(
        DE,
        &[
            ("er ist 6'2\" groß", "er ist 6'2\" groß"),
            ("\"Nimm das 12\" Rohr\"", "„Nimm das 12\" Rohr“"),
            ("\"Er ist 6'2\" groß\"", "„Er ist 6'2\" groß“"),
            ("\"Nr. 12\" und \"a\"", "„Nr. 12“ und „a“"),
        ],
    );
}

#[test]
fn a_quote_right_behind_a_colon_opens() {
    check(
        DE,
        &[
            ("Er sagt:\"Halt\"", "Er sagt:„Halt“"),
            ("Er sagt:'ja'", "Er sagt:‚ja‘"),
            ("\"Folgendes:\"", "„Folgendes:“"),
        ],
    );
}

/// A note is read within one line only.
#[test]
fn a_note_left_open_ends_with_its_line() {
    let before = "x\n\nEin [[ offen\n\n";

    assert_eq!(typed(before, "a...", DE), format!("{before}a…"));
}

/// Notes disturb no reading rule: the line reads as without them.
#[test]
fn a_note_does_not_change_what_a_line_is() {
    for (before, keys, after, want) in [
        ("x\n\n[[Frage]] DR. ", "\"NO\"", "", "\"NO\""),
        ("x\n\n[[Frage]]\nDR. ", "\"NO\"", "", "\"NO\""),
        ("x\n\n[[x]] INT. Saal ", "\"a\"", "\ny", "\"a\""),
        // A synopsis keeps its capitals, its quotes are the language's.
        ("x\n\n[[x]] = ", "DIe \"a\"", "", "DIe „a“"),
    ] {
        let done = type_with(before, keys, after, &Autocorrect::default(), DE);
        assert_eq!(done, format!("{before}{want}{after}"), "{before}");
    }
}

/// `I` alone is no name in capitals: speech and action take the apostrophe.
#[test]
fn a_lone_i_takes_an_apostrophe() {
    for (before, lead) in [
        ("x\n\nANNA\n", ""),
        ("x\n\n", ""),
        ("x\n\n", "\""),
        ("x\n\n", "[[x]] "),
    ] {
        for word in ["I'm", "I'll", "I'd", "I've"] {
            let done = typed(before, &format!("{lead}{word}"), EN);
            let want = word.replace('\'', "’");
            assert!(done.ends_with(&want), "{before:?} {word}: {done:?}");
        }
    }

    // A name that may be a cue stays; in a speech it is text.
    let speech = "x\n\nANNA\n";
    assert_eq!(typed(speech, "O'NEILL", EN), format!("{speech}O’NEILL"));
    assert_eq!(typed(BODY, "O'NEILL", EN), format!("{BODY}O'NEILL"));
}

/// Only two digits are a year; a quotation may start with a number or a shortened word.
#[test]
fn a_quotation_may_start_like_a_shortened_word() {
    check(
        DE,
        &[
            ("Er sagt '3 Tage' dazu.", "Er sagt ‚3 Tage‘ dazu."),
            ("Er rief 'Raus!' und ging.", "Er rief ‚Raus!‘ und ging."),
            ("Er rief 'Raus hier.' laut.", "Er rief ‚Raus hier.‘ laut."),
            ("Die '90s und '68 halt.", "Die ’90s und ’68 halt."),
            ("Mach 'ne Pause, geh 'raus!", "Mach ’ne Pause, geh ’raus!"),
        ],
    );
    check(EN, &[("He said '3 days' then.", "He said ‘3 days’ then.")]);
}

#[test]
fn vat_keeps_its_capitals() {
    check(DE, &[("Die USt und das UStG.", "Die USt und das UStG.")]);
}

/// A note is none of the line: not before a quote, and its quotes do not count.
#[test]
fn quotes_are_read_without_notes() {
    check(
        DE,
        &[
            ("Ja [[n]]\"Hallo\"", "Ja [[n]]„Hallo“"),
            ("Er [[n]] \"Hallo\"", "Er [[n]] „Hallo“"),
            ("Er ruft [[sagt \"ja]]: \"a\"", "Er ruft [[sagt \"ja]]: „a“"),
            ("Ein 12[[\"]]\" Rohr", "Ein 12[[\"]]\" Rohr"),
        ],
    );
    check(DE, &[("[[n]]\"Hallo\"", "[[n]]„Hallo“")]);
}

/// Capitals and quotes in one line of speech or action.
#[test]
fn mixed_lines() {
    check(
        DE,
        &[
            ("Er ruft \"NEIN\" -- laut.", "Er ruft „NEIN“ – laut."),
            ("Dann geht ANNA 'ran.", "Dann geht ANNA ’ran."),
        ],
    );
}

/// A line behind a blank one may be a cue until a small letter shows it is action: then what
/// was typed on it is corrected as well.
#[test]
fn a_line_that_turns_out_to_be_action_is_corrected_from_its_start() {
    check(
        DE,
        &[
            ("ANNA \"die Katze\" kommt.", "ANNA „die Katze“ kommt."),
            ("\"Halt\", ruft er.", "„Halt“, ruft er."),
            ("ANNA -- jung -- kommt.", "ANNA – jung – kommt."),
            ("ANNA... geht.", "ANNA… geht."),
            ("'90s Musik", "’90s Musik"),
        ],
    );
    check(EN, &[("A \"friend\" enters.", "A “friend” enters.")]);

    // Cues stay, also one that starts with a quote.
    check(
        DE,
        &[
            ("DR. \"NO\"", "DR. \"NO\""),
            ("\"DER LANGE\" TONI", "\"DER LANGE\" TONI"),
            ("\"NEIN -- ICH\"", "\"NEIN -- ICH\""),
        ],
    );
    check(EN, &[("O'NEILL", "O'NEILL")]);
}

/// What was not typed key by key stays, and what closes it stays straight like it.
#[test]
fn a_pair_opened_straight_stays_straight() {
    for (before, keys) in [
        ("x\n\nANNA \"", "die\" kommt."),
        ("x\n\nANNA '", "die' kommt."),
        ("x\n\nANNA -- ", "jung -- kommt."),
        ("x\n\n\"NEIN -- ICH", " doch\""),
    ] {
        let want = format!("{before}{keys}");
        assert_eq!(typed(before, keys, DE), want, "{before}");
    }

    // A new pair behind it is corrected.
    for (before, keys, want) in [
        ("x\n\nANNA \"", "die\" und \"das\"", "die\" und „das“"),
        ("x\n\nANNA -- ", "a -- b -- c -- d", "a -- b – c – d"),
    ] {
        let want = format!("{before}{want}");
        assert_eq!(typed(before, keys, DE), want, "{before}");
    }
}

/// Small letters in brackets are a cue's extension, no proof of action.
#[test]
fn a_cue_with_a_small_extension_stays() {
    check(
        DE,
        &[
            ("DR. \"NO\" (leise)", "DR. \"NO\" (leise)"),
            ("MANN -- ALT (off)", "MANN -- ALT (off)"),
            (
                "DR. \"NO\" (V.O.) (leise \"x\"",
                "DR. \"NO\" (V.O.) (leise \"x\"",
            ),
            ("(leise) er geht \"raus\".", "(leise) er geht „raus“."),
            ("ANNA (30) \"lacht\" laut.", "ANNA (30) „lacht“ laut."),
            ("MANN -- ALT (off) geht.", "MANN – ALT (off) geht."),
        ],
    );
}

/// Outside a line that may be a cue every apostrophe is one, capitals or not.
#[test]
fn an_apostrophe_behind_capitals_is_one() {
    assert_eq!(
        typed(BODY, "ANNA'S phone rings. It's Ben.", EN),
        format!("{BODY}ANNA’S phone rings. It’s Ben.")
    );

    let speech = "x\n\nANNA\n";
    for (language, keys, want) in [
        (EN, "I'M HERE. IT'S ME.", "I’M HERE. IT’S ME."),
        (EN, "DON'T! I'm not armed.", "DON’T! I’m not armed."),
        (EN, "Y'all ain't", "Y’all ain’t"),
        (
            DE,
            "DAS GEHT'S NICHT! Wie geht's?",
            "DAS GEHT’S NICHT! Wie geht’s?",
        ),
    ] {
        let done = typed(speech, keys, language);
        assert_eq!(done, format!("{speech}{want}"), "{keys}");
    }
}

/// An inch mark is given back only where it was typed: pasted quotes stay.
#[test]
fn pasted_quotes_around_a_number_stay() {
    let before = "x\n\nZimmer „12“ und Haus";

    assert_eq!(typed(before, "\"", DE), format!("{before}“"));
}

#[test]
fn words_with_one_capital_in_front_keep_it() {
    check(
        DE,
        &[
            (
                "Die UBahn, SBahn, EMails, TShirt, IPhone und IPad.",
                "Die UBahn, SBahn, EMails, TShirt, IPhone und IPad.",
            ),
            ("Der UBahnhof und EMma.", "Der UBahnhof und Emma."),
        ],
    );
}

#[test]
fn a_decade_takes_an_apostrophe() {
    check(
        DE,
        &[
            ("Die '90er waren toll.", "Die ’90er waren toll."),
            (
                "In den '90ern und '20er-Jahren.",
                "In den ’90ern und ’20er-Jahren.",
            ),
            ("Die '90er-Jahre.", "Die ’90er-Jahre."),
            ("Er sagt '3 Tage' dazu.", "Er sagt ‚3 Tage‘ dazu."),
        ],
    );
}

/// `ß` has no capital of its own in a cue: the parser reads `GROßVATER` as a name.
#[test]
fn a_sharp_s_is_no_proof_of_action() {
    check(
        DE,
        &[
            ("GROßVATER \"OPA\"", "GROßVATER \"OPA\""),
            ("STRAUß -- ALT", "STRAUß -- ALT"),
            ("Großvater \"lacht\".", "Großvater „lacht“."),
        ],
    );
}
