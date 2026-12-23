//! A note `[[…]]` disturbs nothing: every reading rule reads a line with notes as the line
//! without them. A note is put at every place of many lines, in words, marks and separators.

use std::collections::BTreeSet;

use klappe_model::{LineSlack, WordLists};
use klappe_script::{
    check, find_all, heading_place, heading_setting, heading_time, inline_notes, number_scenes,
    paginate, parse, parse_located, plain_text, replace_hits, use_words, Bare, Case,
    ContdAfterAction, Element, Hit, NumberMode, NumberRules, Over, PageOptions, PageSize, Query,
    Words, OMITTED_DE,
};

const NOTES: [&str; 5] = [
    "[[x]]",
    "[[REGIE]]",
    "[[a (b c]]",
    "[[€ 5 - TAG]]",
    "[[ANNA #1#]]",
];
const PLAIN: &str = "[[x]]";

const HEADINGS: [&str; 9] = [
    "INT. SAAL - TAG",
    "INT. SÄNGERSAAL – NACHT #12#",
    "EXT. _SAAL_ - *TAG*",
    "INT. *ALTER SAAL* - TAG",
    ".HOF - ABEND",
    "INNEN KÜCHE - TAG",
    "INT./EXT. WAGEN NORD - TAG #3A#",
    "TRAUM HOF - VORABEND",
    "INT. SAAL",
];
const CUES: [&str; 7] = [
    "ANNA",
    "ANNA (V.O.)",
    "@McCLANE (OFF) ^",
    "MÜLLER (V.O.) (FORTS.)",
    "@Ärztin",
    "JÖRG ^",
    "DER *ALTE* MANN",
];
const TRANSITIONS: [&str; 2] = ["CUT TO:", "> Überblendung"];
const LINES: [&str; 4] = [
    "Anna *sieht* den **Saal**.",
    "Ä _b_ \\* c (d) e.",
    "> ENDE <",
    "!INT. KEIN KOPF",
];
const SPEECH: [&str; 3] = ["(leise)", "(ruft *laut*)", "Ihr kommt **spät** an."];

/// The places of `line` a note can stand at; not behind a backslash, which escapes it.
fn places(line: &str) -> Vec<usize> {
    let mut out: Vec<usize> = line.char_indices().map(|(at, _)| at).collect();
    out.push(line.len());
    out.retain(|&at| !line[..at].ends_with('\\'));

    out
}

/// `note` at `at`, alone and with the blank an edge or a neighbouring blank takes away.
fn inserted(line: &str, at: usize, note: &str) -> Vec<String> {
    let (head, tail) = line.split_at(at);
    let mut out = vec![format!("{head}{note}{tail}")];
    if head.is_empty() || head.ends_with(' ') {
        out.push(format!("{head}{note} {tail}"));
    }
    if tail.is_empty() || tail.starts_with(' ') {
        out.push(format!("{head} {note}{tail}"));
    }

    out
}

/// Every way of the test to put notes into `line`.
fn variants(line: &str) -> Vec<String> {
    let mut out = Vec::new();

    for at in places(line) {
        for note in NOTES {
            out.extend(inserted(line, at, note));
        }
        out.extend(inserted(line, at, "[[a]][[b]]"));
        // A blank between two notes stays: only beside a blank or at an edge is it none.
        let edge = at == 0 || at == line.len();
        if edge || line[..at].ends_with(' ') || line[at..].starts_with(' ') {
            out.extend(inserted(line, at, "[[a]] [[b]]"));
        }
        for later in places(line).into_iter().filter(|&p| p > at) {
            let two = format!("{}{PLAIN}{}", &line[..later], &line[later..]);
            out.push(format!("{}{PLAIN}{}", &two[..at], &two[at..]));
        }
    }

    out
}

/// What the rules read of the elements: no note in names, the text of a line as a reader
/// sees it. A line of notes only is nothing.
fn read(text: &str) -> Vec<String> {
    parse(text)
        .elements
        .iter()
        .filter_map(|e| {
            let said = |kind: &str, t: &str| Some(format!("{kind} {}", plain_text(t)));

            match e {
                Element::SceneHeading { text, number } => {
                    Some(format!("heading {} {number:?}", &**text))
                }
                Element::Character {
                    name,
                    extension,
                    dual,
                } => {
                    let extension = extension.as_ref().map(|e| (**e).to_owned());
                    Some(format!("cue {} {extension:?} {dual}", &**name))
                }
                Element::Action(t) if plain_text(t).is_empty() => None,
                Element::Action(t) => said("action", t),
                Element::Parenthetical(t) => said("paren", t),
                Element::Dialogue(t) if plain_text(t).is_empty() => None,
                Element::Dialogue(t) => said("dialogue", t),
                Element::Transition(t) => said("transition", t),
                Element::Centered(t) => said("centered", t),
                Element::Lyrics(t) => said("lyrics", t),
                Element::Note(_) => None,
                other => Some(format!("{other:?}")),
            }
        })
        .collect()
}

fn printed(text: &str) -> Vec<String> {
    let mut options = PageOptions::new(PageSize::A4, Words::GERMAN);
    options.contd_after_action = ContdAfterAction::On;
    options.line_slack = LineSlack::On;

    paginate(&parse(text).elements, &options)
        .pages
        .iter()
        .flat_map(|p| &p.lines)
        .map(|l| format!("{} {} {:?} {:?} {:?}", l.row, l.x, l.kind, l.text, l.runs))
        .collect()
}

fn findings(text: &str) -> Vec<String> {
    check(text)
        .iter()
        .map(|f| format!("{} {:?}", f.line, f.problem))
        .collect()
}

/// The requirements a text with notes does not meet, against the one without.
fn wrong(line: &str, doc: &dyn Fn(&str) -> String, failed: &mut BTreeSet<String>) {
    let base = doc(line);
    let (base_read, base_printed, base_found) = (read(&base), printed(&base), findings(&base));
    let mut count = 0;

    for variant in variants(line) {
        let text = doc(&variant);
        let mut report = |what: &str, got: &str| {
            count += 1;
            if count <= 2 {
                failed.insert(format!("{what}: {variant:?} -> {got}"));
            }
        };

        let got = read(&text);
        if got != base_read {
            report("read", &format!("{got:?}"));
        }
        let got = printed(&text);
        if got != base_printed {
            let diff = got.iter().find(|l| !base_printed.contains(l));
            report("page", &format!("{diff:?}"));
        }
        if findings(&text) != base_found {
            report("check", &format!("{:?}", findings(&text)));
        }
        if plain_text(&variant) != plain_text(line) {
            report("plain", &plain_text(&variant));
        }
    }
}

fn own_words() {
    let lists = WordLists {
        prefixes: vec!["TRAUM".into()],
        ..WordLists::default()
    };
    use_words(&lists, None);
}

fn assert_none(failed: &BTreeSet<String>) {
    let shown: Vec<&String> = failed.iter().take(40).collect();
    assert!(
        failed.is_empty(),
        "{} failures, e.g. {shown:#?}",
        failed.len()
    );
}

#[test]
fn a_heading_with_notes_is_the_heading() {
    own_words();
    let mut failed = BTreeSet::new();
    let doc = |h: &str| format!("Vorher.\n\n{h}\n\nAnna geht.\n");

    for line in HEADINGS {
        wrong(line, &doc, &mut failed);
        for variant in variants(line) {
            let same = heading_place(&variant) == heading_place(line)
                && heading_time(&variant) == heading_time(line)
                && heading_setting(&variant) == heading_setting(line);
            if !same {
                failed.insert(format!("parts of {line:?}: {variant:?}"));
                break;
            }
        }
    }

    assert_none(&failed);
}

#[test]
fn a_cue_with_notes_is_the_cue() {
    let mut failed = BTreeSet::new();
    let doc =
        |c: &str| format!("INT. A - TAG\n\nANNA\nHallo.\n\nEr geht.\n\n{c}\n(leise)\nNochmal.\n");

    for line in CUES {
        wrong(line, &doc, &mut failed);
    }

    assert_none(&failed);
}

#[test]
fn a_line_with_notes_is_the_line() {
    let mut failed = BTreeSet::new();

    for line in TRANSITIONS.iter().chain(&LINES) {
        let doc = |l: &str| format!("INT. A - TAG\n\n{l}\n\nAnna geht.\n");
        wrong(line, &doc, &mut failed);
    }
    for line in SPEECH {
        let doc = |l: &str| format!("INT. A - TAG\n\nANNA\n{l}\nJa.\n\nAnna geht.\n");
        wrong(line, &doc, &mut failed);
    }

    assert_none(&failed);
}

/// Lines of notes only are none: between the lines of a block and around a cue or heading.
#[test]
fn a_line_of_notes_only_is_no_line() {
    let base = "INT. A - TAG\n\nANNA\nHallo.\nDu.\n\nEins.\nZwei.\n\nINT. B - TAG\n\nDrei.\n";
    let lines: Vec<&str> = base.split('\n').collect();
    let mut failed = BTreeSet::new();

    for at in 0..lines.len() {
        for note in ["[[x]]", "[[a]] [[b]]", "([[x]])"] {
            let mut with = lines.clone();
            with.insert(at, note);
            let text = with.join("\n");
            if read(&text) != read(base) {
                failed.insert(format!("read, line {at} {note}: {:?}", read(&text)));
            }
            if printed(&text) != printed(base) {
                failed.insert(format!("page, line {at} {note}"));
            }
        }
    }

    assert_none(&failed);
}

/// A part of a heading a note leaves empty goes, with one separator.
#[test]
fn an_emptied_part_of_a_heading_goes() {
    let cases = [
        ("INT. [[ORT?]] - TAG", "", Some("TAG")),
        ("INT. [[ORT?]] - TAG #3#", "", Some("TAG")),
        ("INT. SAAL - [[x]] - TAG", "SAAL", Some("TAG")),
        ("INT. SAAL - [[x]]", "SAAL", None),
        ("INT. SAAL – [[TAG oder NACHT?]] #12#", "SAAL", None),
        ("INT. SAAL - TAG - [[x]]", "SAAL", Some("TAG")),
        ("INT. [[x]] - [[y]]", "", None),
        (".[[x]] - TAG", "", Some("TAG")),
        ("INT. SAAL [[x]] NORD - TAG", "SAAL NORD", Some("TAG")),
    ];

    for (heading, place, time) in cases {
        let doc = format!("{heading}\n\nAnna.\n");
        let Some(Element::SceneHeading { text, .. }) = parse(&doc).elements.first().cloned() else {
            panic!("{heading} is no heading");
        };

        assert_eq!(heading_place(&text), place, "place of {heading}");
        assert_eq!(heading_time(&text).as_deref(), time, "time of {heading}");
    }
}

/// Replacing what is found changes the words only; every note stays, in its order.
#[test]
fn replacing_keeps_every_note() {
    let line = "Herr Anna Berg geht.";
    let mut failed = BTreeSet::new();
    let query = Query {
        find: "Anna Berg",
        case: Case::Ignore,
        speaker: None,
        kind: None,
    };

    for variant in variants(line) {
        let lines = vec![variant.clone()];
        let hits = find_all(&lines, &parse_located(&variant), &query);
        let got = replace_hits(&lines, &hits, "Karl").map(|s| s.lines.join("\n"));
        let got = got.unwrap_or_default();
        if plain_text(&got) != "Herr Karl geht." || inline_notes(&got) != inline_notes(&variant) {
            failed.insert(format!("{variant:?} -> {got:?}"));
        }
    }

    assert_none(&failed);
}

/// The hits of `find` in `text` and `text` with every one replaced by `with`.
fn swapped(text: &str, find: &str, with: &str) -> (Vec<Hit>, String) {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let query = Query {
        find,
        case: Case::Ignore,
        speaker: None,
        kind: None,
    };
    let hits = find_all(&lines, &parse_located(text), &query);
    if let Some(splice) = replace_hits(&lines, &hits, with) {
        lines.splice(splice.from..splice.to, splice.lines);
    }

    (hits, lines.join("\n"))
}

/// A match over a note that overlaps an ordinary one on another line is none.
#[test]
fn matches_over_two_lines_do_not_overlap() {
    let cases = [
        ("Ja [[x]]\nja ja.", "Ja [[x]]\nnein."),
        ("Na, ja [[x]] ja\nja.", "Na, ja [[x]] nein."),
        (
            "Ja [[lauter]] ja\nja [[leise]] ja.",
            "Ja [[lauter]] nein [[leise]] ja.",
        ),
    ];

    for (speech, wanted) in cases {
        let (_, got) = swapped(&format!("ANNA\n{speech}"), "ja ja", "nein");

        assert_eq!(got, format!("ANNA\n{wanted}"), "{speech:?}");
    }
}

/// A note anywhere in a match over two lines counts, one around the match does not.
#[test]
fn a_note_in_the_second_line_is_read_over() {
    let cases = [
        ("Anna\nB[[x]]erg.", "Karl[[x]].", Over::Note),
        ("Anna\n[[x]]Berg.", "Karl[[x]].", Over::Note),
        ("Anna\nBerg[[x]].", "Karl[[x]].", Over::Text),
        ("[[x]] Anna\nBerg.", "[[x]] Karl.", Over::Text),
    ];

    for head in ["ANNA\n", ""] {
        for (body, wanted, over) in cases {
            let (hits, got) = swapped(&format!("{head}{body}"), "anna berg", "Karl");

            assert_eq!(got, format!("{head}{wanted}"), "{body:?}");
            assert_eq!(hits.len(), 1, "{body:?}");
            assert_eq!(hits[0].over, over, "{body:?}");
        }
    }
}

/// `text` with every choice of its blanks turned into the line break `end`.
fn broken(text: &str, end: &str) -> Vec<String> {
    let words: Vec<&str> = text.split(' ').collect();
    let joined = |choice: usize| {
        let mut out = words[0].to_owned();
        for (n, word) in words.iter().skip(1).enumerate() {
            out.push_str(if choice & (1 << n) == 0 { " " } else { end });
            out.push_str(word);
        }

        out
    };

    (0..1 << (words.len() - 1)).map(joined).collect()
}

/// `text` with no, one and two notes at every place, never inside a CRLF.
fn noted(text: &str) -> Vec<String> {
    let mut at = places(text);
    at.retain(|&p| !(text[..p].ends_with('\r') && text[p..].starts_with('\n')));
    let put = |text: &str, p: usize| format!("{}{PLAIN}{}", &text[..p], &text[p..]);

    let mut out = vec![text.to_owned()];
    for (n, &first) in at.iter().enumerate() {
        let one = put(text, first);
        out.extend(
            at[n + 1..]
                .iter()
                .map(|&later| put(&put(text, later), first)),
        );
        out.push(one);
    }

    out
}

/// A search text that overlaps itself, with notes and line breaks everywhere: the hits are
/// sorted and apart, replacing them loses no note, and notes hide no match.
#[test]
fn hits_are_apart_wherever_notes_and_breaks_stand() {
    let cases = [
        ("Ja ja ja ja.", "ja ja"),
        ("Nein, nein, nein, nein.", "nein, nein"),
        ("Anna Berg.", "anna berg"),
    ];
    let mut failed = BTreeSet::new();

    for (line, find) in cases {
        let broken = ["\n", "\r\n"].iter().flat_map(|end| broken(line, end));
        for bare in broken {
            for (variant, head) in noted(&bare)
                .iter()
                .flat_map(|v| ["ANNA\n", ""].map(|head| (v, head)))
            {
                let text = format!("{head}{variant}");
                let (hits, got) = swapped(&text, find, "so");
                let found = !swapped(&format!("{head}{bare}"), find, "so").0.is_empty();
                let apart = hits
                    .windows(2)
                    .all(|h| (h[0].end_line, h[0].end) <= (h[1].line, h[1].start));
                if !apart || (found && hits.is_empty()) || inline_notes(&got) != inline_notes(&text)
                {
                    failed.insert(format!("{text:?} -> {got:?} {hits:?}"));
                }
            }
        }
    }

    assert_none(&failed);
}

/// The ranges of the text of `bare` whose replacement does not leave the notes `a` and `b`.
fn losing(bare: &Bare) -> Vec<String> {
    let len = bare.text().len();
    let ranges = (0..=len).flat_map(|from| (from..=len).map(move |to| from..to));

    ranges
        .map(|range| (range.clone(), bare.splice(range, "X")))
        .filter(|(_, got)| inline_notes(got) != ["a", "b"])
        .map(|(range, got)| format!("{range:?} -> {got:?}"))
        .collect()
}

/// Whatever part of a line is replaced, two notes with a blank between them both stay, also
/// where that blank is part of the text: `SAAL[[a]] [[b]]#7#`.
#[test]
fn a_splice_keeps_every_note() {
    let mut failed = BTreeSet::new();

    for line in ["INT. SAAL - TAG#7#", "Anna (V.O.) *geht*"] {
        let pairs = places(line)
            .into_iter()
            .flat_map(|at| inserted(line, at, "[[a]] [[b]]"));
        for variant in pairs {
            for bare in [Bare::of(&variant), Bare::heading(&variant)] {
                failed.extend(losing(&bare).iter().map(|l| format!("{variant:?} {l}")));
            }
        }
    }

    assert_none(&failed);
}

/// A new number changes no note of its heading, and numbering again changes nothing.
#[test]
fn numbering_keeps_every_note() {
    let rules = NumberRules {
        mode: NumberMode::Automatic,
        first: 1,
        omitted: OMITTED_DE,
        locked: &[],
        holders: &[],
    };
    let mut failed = BTreeSet::new();

    for line in ["INT. HOF - TAG#7#", "INT. HOF - TAG #7#", "INT. HOF - TAG"] {
        let pairs = places(line)
            .into_iter()
            .flat_map(|at| inserted(line, at, "[[a]] [[b]]"));
        for variant in variants(line).into_iter().chain(pairs) {
            let got = number_scenes(&variant, &rules);
            let again = number_scenes(&got, &rules);
            if inline_notes(&got) != inline_notes(&variant) || again != got {
                failed.insert(format!("{variant:?} -> {got:?} -> {again:?}"));
            }
        }
    }

    assert_none(&failed);
}

/// Automatic numbering drops a struck heading, never what someone noted on it.
#[test]
fn a_struck_heading_leaves_its_notes() {
    let rules = NumberRules {
        mode: NumberMode::Automatic,
        first: 1,
        omitted: OMITTED_DE,
        locked: &[],
        holders: &[],
    };
    let cases = [
        (".ENTFÄLLT #2# [[Grund: Ort fehlt]]", "[[Grund: Ort fehlt]]"),
        (".ENTFÄLLT [[warum]] #12#", "[[warum]]"),
        ("[[a]] .OMITTED [[b (c]] #2#", "[[a]] [[b (c]]"),
    ];

    for (struck, note) in cases {
        for end in ["\n", "\r\n"] {
            let book =
                |middle: &str| ["INT. SAAL - TAG", "", middle, "", "INT. HOF - TAG", ""].join(end);
            let wanted = book(note)
                .replace("SAAL - TAG", "SAAL - TAG #1#")
                .replace("HOF - TAG", "HOF - TAG #2#");

            assert_eq!(number_scenes(&book(struck), &rules), wanted, "{struck}");
        }
    }
}

/// Note lines without a blank line between them are read in one pass: ten times the lines
/// take about ten times as long, not a hundred times.
#[test]
fn a_block_of_note_lines_reads_in_one_pass() {
    // The best of several runs: load on the machine only ever adds time.
    let best = |lines: usize| {
        let text = "[[x]] [[y]]\n".repeat(lines);
        let runs = (0..5).map(|_| {
            let start = std::time::Instant::now();
            assert!(!parse(&text).elements.is_empty());
            start.elapsed()
        });

        runs.min().expect("runs")
    };

    let (short, long) = (best(200), best(2000));

    assert!(
        long < short * 40,
        "200 lines {short:?}, 2000 lines {long:?}"
    );
}
