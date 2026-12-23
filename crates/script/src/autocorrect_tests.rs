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
        if let Some(done) = autocorrect(&text, head.len(), key, rules, language) {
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

    assert_eq!(autocorrect("ab", 9, 'b', &rules, DE), None);
    assert_eq!(autocorrect("ab", 0, 'b', &rules, DE), None);
    assert_eq!(autocorrect("ab", 2, 'x', &rules, DE), None);
}
