//! The projection of the editor (D-36): a round trip of every line of real and generated
//! screenplays, and the single cases of the rules.

use std::ops::Range;

use crate::shown::{edit, Untouched};
use crate::{
    edit_line, shown_lines, splice_lines, text_kinds, Hidden, Hide, LineEdit, Marks, Run, Shape,
    ShownLine, ShownNote, TextKind,
};

/// What the window hides when it is done.
const ALL: [Hide; 5] = [
    Hide::Emphasis,
    Hide::Forcing,
    Hide::Number,
    Hide::Notes,
    Hide::TitlePage,
];

const EXAMPLE: &str = include_str!("../../../testdata/beispiel.klappe/drehbuch.fountain");

/// Every sort of line the projection knows, canonical as the editor writes it.
const CANON: &str = "Title: Nachtwache\nAuthor: Anna\n\n.INT. KÜCHE - TAG #12A#\n\n\
Anna *tritt* ein, **laut** und ***sehr laut***, _still_ [[Licht?]] und _**beides**_.\n\n\
@mcClane\n(leise)\nIhr kommt *spät* [[Pause]].\n\n\
ANNA ^\nEin Wort.\n\n\
>ENDE<\n\n>ÜBERBLENDUNG:\n\n~Ein Lied\n\n!#Kein Abschnitt\n\n\
# Akt 1\n= Sie kommt an.\n===\n[[Eine Notiz]]\n\n\
Und \\*kein Stern\\*, \\_kein\\_ Strich und 1 * 2 und a_b.\n\n\
/* aus\nkommentiert *x* \\* */\nDanach.\n\nCUT TO:\n\nINT. SAAL - NACHT\n";

fn marks_of(runs: &[Run], len: usize) -> Vec<Marks> {
    let mut marks = vec![Marks::default(); len];
    for run in runs {
        marks[run.start..run.end].fill(run.marks);
    }

    marks
}

fn runs(marks: &[Marks]) -> Vec<Run> {
    crate::inline::runs(marks)
}

fn mark(bold: bool, italic: bool, underline: bool) -> Marks {
    Marks {
        bold,
        italic,
        underline,
        note: false,
        boneyard: false,
    }
}

fn run(start: usize, end: usize, marks: Marks) -> Run {
    Run { start, end, marks }
}

/// Only the emphasis changes to `runs`.
fn format_only(runs: &[Run]) -> LineEdit {
    LineEdit {
        removed: 0..0,
        typed: String::new(),
        runs: runs.to_vec(),
    }
}

/// The change from `old` to `new` as the editor would hand it over: the characters the two
/// share at the start and at the end stay. The emphasis is that of `runs`.
fn diff(old: &str, new: &str, runs: &[Run]) -> LineEdit {
    let (old, new): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();

    LineEdit {
        removed: head..old.len() - tail,
        typed: new[head..new.len() - tail].iter().collect(),
        runs: runs.to_vec(),
    }
}

/// A line shown and written again with the same text, as the writer does it: without the
/// early return for a line that is not touched.
fn same_again(line: &str, kind: TextKind, shown: &ShownLine) -> String {
    edit(
        line,
        kind,
        shown.shape,
        &ALL,
        &format_only(&shown.runs),
        Untouched::Rewrite,
    )
}

/// The line after `removed` of its shown text is replaced by `typed` (the rest stays plain).
fn splice(source: &str, removed: Range<usize>, typed: &str) -> String {
    let shown = shown_one(source);
    let change = LineEdit {
        removed,
        typed: typed.to_owned(),
        runs: Vec::new(),
    };

    edit_line(source, shown.kind, shown.shape, &ALL, &change)
}

fn shown_one(line: &str) -> ShownLine {
    shown_lines(line, &ALL).remove(0)
}

/// Edits the line `source` (one line) to the text `text` without emphasis.
fn typed(source: &str, text: &str) -> String {
    let shown = shown_one(source);

    edit_line(
        source,
        shown.kind,
        shown.shape,
        &ALL,
        &diff(&shown.text, text, &[]),
    )
}

/// Every line of `source` shown and written again; the count is the lines written in another
/// way. Every line and its neighbours must read as the kind they were.
fn round_trip(source: &str) -> usize {
    let lines: Vec<&str> = source.split('\n').collect();
    let kinds = text_kinds(source);
    let mut changed = 0;

    for (at, shown) in shown_lines(source, &ALL).iter().enumerate() {
        let again = same_again(lines[at], shown.kind, shown);
        if again == lines[at] {
            continue;
        }

        // A line that is not canonical comes back as another way to write what it said.
        changed += 1;
        let mut edited = lines.clone();
        edited[at] = &again;
        let said = format!("{:?} -> {again:?} in {source:?}", lines[at]);
        assert_eq!(text_kinds(&edited.join("\n")), kinds, "{said}");
        let after = shown_lines(&edited.join("\n"), &ALL).remove(at);
        assert_eq!(after.text, shown.text, "{said}");
        assert_eq!(after.runs, shown.runs, "{said}");
        assert_eq!(after.notes, shown.notes, "{said}");
        assert_eq!(after.number, shown.number, "{said}");

        // Only emphasis and notes are written another way (marks around nothing, marks that
        // touch, a note inside a stretch), and what comes back is canonical.
        assert!(has_marks(lines[at]), "{said}");
        assert!(moves_only_marks(lines[at], &again), "{said}");
        assert_eq!(same_again(&again, after.kind, &after), again, "{said}");
    }

    changed
}

#[test]
fn every_line_of_the_example_comes_back() {
    assert_eq!(round_trip(EXAMPLE), 0);
}

#[test]
fn a_canonical_screenplay_comes_back_unchanged() {
    assert_eq!(round_trip(CANON), 0);
}

#[test]
fn a_line_is_one_line_and_a_title_page_is_hidden() {
    let shown = shown_lines(CANON, &ALL);

    assert_eq!(shown.len(), CANON.split('\n').count());
    assert_eq!(shown[0].hidden, Hidden::TitlePage);
    assert_eq!(shown[3].hidden, Hidden::No);
    assert_eq!(shown[2].kind, TextKind::Blank);
    assert_eq!(shown[2].text, "");
}

#[test]
fn the_shown_text_has_no_marks() {
    let shown = shown_lines(CANON, &ALL);

    assert_eq!(shown[3].text, "INT. KÜCHE - TAG");
    assert_eq!(shown[3].number.as_deref(), Some("12A"));
    assert_eq!(
        shown[5].text,
        "Anna tritt ein, laut und sehr laut, still  und beides."
    );
    assert_eq!(shown[7].text, "mcClane");
    assert_eq!(shown[9].text, "Ihr kommt spät .");
    assert_eq!(shown[11].text, "ANNA");
    assert_eq!(shown[14].text, "ENDE");
    assert_eq!(shown[16].text, "ÜBERBLENDUNG:");
    assert_eq!(shown[18].text, "Ein Lied");
    assert_eq!(shown[20].text, "#Kein Abschnitt");
    assert_eq!(
        shown[27].text,
        "Und *kein Stern*, _kein_ Strich und 1 * 2 und a_b."
    );
}

#[test]
fn sections_notes_and_boneyards_show_their_marks() {
    let shown = shown_lines(CANON, &ALL);

    for at in [22, 23, 24, 25, 29, 30] {
        assert_eq!(shown[at].shape, Shape::Typed, "{}", shown[at].text);
    }
    assert_eq!(shown[22].text, "# Akt 1");
    assert_eq!(shown[25].text, "[[Eine Notiz]]");
    assert_eq!(shown[30].text, "kommentiert *x* \\* */");
}

#[test]
fn emphasis_is_set_and_removed() {
    let line = "Anna schaut nach oben.";
    let shown = shown_one(line);
    let italic = [
        run(0, 5, mark(false, false, false)),
        run(5, 11, mark(false, true, false)),
        run(11, 22, mark(false, false, false)),
    ];
    let set = edit_line(line, shown.kind, shown.shape, &ALL, &format_only(&italic));
    assert_eq!(set, "Anna *schaut* nach oben.");

    let all = [
        run(0, 5, mark(false, false, false)),
        run(5, 11, mark(true, true, true)),
        run(11, 22, mark(false, false, false)),
    ];
    let more = edit_line(&set, shown.kind, shown.shape, &ALL, &format_only(&all));
    assert_eq!(more, "Anna _***schaut***_ nach oben.");

    let again = shown_one(&more);
    assert_eq!(again.runs, all);

    let plain = edit_line(&more, shown.kind, shown.shape, &ALL, &format_only(&[]));
    assert_eq!(plain, line);
}

#[test]
fn a_typed_mark_becomes_emphasis() {
    let shown = shown_one(&typed("Anna schaut.", "Anna *schaut*."));

    assert_eq!(shown.text, "Anna schaut.");
    assert_eq!(shown.runs[1].marks, mark(false, true, false));
}

#[test]
fn a_typed_heading_is_a_heading() {
    let line = "Es ist spät.";
    let source = format!("\n{}\n", typed(line, "INT. SAAL - TAG"));

    assert_eq!(text_kinds(&source)[1], TextKind::Heading);
}

#[test]
fn the_number_stays_at_the_heading() {
    let source = ".INT. KÜCHE - TAG #12A#";

    assert_eq!(
        typed(source, "INT. KÜCHE 2 - TAG"),
        ".INT. KÜCHE 2 - TAG #12A#"
    );
    // One blank leads up to the number; more are text.
    assert_eq!(
        typed("INT. SAAL - TAG  #3#  ", "INT. HOF"),
        "INT. HOF #3#  "
    );
}

#[test]
fn a_note_stays_where_it_was() {
    let source = "Hallo [[Regie]] Welt";
    let shown = shown_one(source);
    assert_eq!(shown.text, "Hallo  Welt");
    assert_eq!(shown.notes[0].at, 6);

    assert_eq!(
        typed(source, "Gut: Hallo  Welt"),
        "Gut: Hallo [[Regie]] Welt"
    );
    assert_eq!(typed(source, "Hallo  Welt!"), "Hallo [[Regie]] Welt!");
    assert_eq!(typed(source, "Hallo  du Welt"), "Hallo [[Regie]] du Welt");
    // The note of a text that was deleted goes behind what was typed in its place.
    assert_eq!(typed(source, "Hallo!"), "Hallo![[Regie]]");
}

#[test]
fn a_forced_cue_stays_forced() {
    assert_eq!(typed("@mcClane", "mcClane Jr"), "@mcClane Jr");
    assert_eq!(typed("@ mcClane ^", " mcClane Jr"), "@ mcClane Jr ^");
}

#[test]
fn a_forced_element_without_text_is_cleared() {
    assert_eq!(typed(".INT. KÜCHE #1#", ""), "");
    assert_eq!(typed(">ENDE<", ""), "");
}

#[test]
fn an_untouched_backslash_stays() {
    let line = "Ein \\*Stern\\* hier";

    assert_eq!(typed(line, "Ein *Stern* hier!"), "Ein \\*Stern\\* hier!");
    // Typed in front of it, it is emphasis.
    let source = splice(line, 4..4, "*x* ");
    assert_eq!(source, "Ein *x* \\*Stern\\* hier");
    assert_eq!(shown_one(&source).runs[1].marks, mark(false, true, false));
}

#[test]
fn a_slash_before_emphasis_does_not_open_a_boneyard() {
    let line = "Und/oder schaut";
    let shown = shown_one(line);
    let italic = [
        run(0, 4, mark(false, false, false)),
        run(4, 15, mark(false, true, false)),
    ];
    let source = edit_line(line, shown.kind, shown.shape, &ALL, &format_only(&italic));

    assert!(!source.contains("/*"), "{source}");
    assert_eq!(shown_one(&source).text, shown.text);
}

#[test]
fn touching_marks_do_not_become_stars() {
    let line = "ab";
    let shown = shown_one(line);
    let runs = [
        run(0, 1, mark(false, true, false)),
        run(1, 2, mark(true, true, false)),
    ];
    let source = edit_line(line, shown.kind, shown.shape, &ALL, &format_only(&runs));

    assert_eq!(shown_one(&source).text, "ab");
}

#[test]
fn columns_hold_umlauts_and_emoji() {
    let line = ".EXT. ÄÖ 🎬 *Ü* #1#";
    let shown = shown_one(line);

    assert_eq!(shown.text, "EXT. ÄÖ 🎬 Ü");
    let chars: Vec<char> = line.chars().collect();
    assert_eq!(shown.cols.len(), shown.text.chars().count() + 1);
    for (i, ch) in shown.text.chars().enumerate() {
        assert_eq!(chars[shown.cols[i]], ch, "column {i}");
    }
    assert_eq!(chars[shown.cols[shown.text.chars().count()] - 1], '*');
    assert_eq!(shown.cols[0], 1);
}

#[test]
fn a_typed_line_is_a_blank_or_typed_text() {
    assert_eq!(typed("  ", "x"), "x");
    assert_eq!(typed("# Akt", "# Akt 2"), "# Akt 2");
}

#[test]
fn a_line_is_deleted_and_inserted() {
    let source = "a\nb\nc\nd";
    let apply = |range: std::ops::Range<usize>, new: &[&str]| {
        let new: Vec<String> = new.iter().map(|s| s.to_string()).collect();
        let splice = splice_lines(source, range, &new);
        let mut lines: Vec<&str> = source.split('\n').collect();
        lines.splice(
            splice.from..splice.to,
            splice.lines.iter().map(String::as_str),
        );

        (splice.from..splice.to, lines.join("\n"))
    };

    assert_eq!(apply(1..2, &[]), (1..2, "a\nc\nd".to_owned()));
    assert_eq!(
        apply(2..2, &["x", "y"]),
        (2..2, "a\nb\nx\ny\nc\nd".to_owned())
    );
    assert_eq!(apply(1..3, &["b", "z"]), (2..3, "a\nb\nz\nd".to_owned()));
    // Nothing that stays is part of the splice.
    assert_eq!(
        apply(0..4, &["a", "b", "c", "d"]),
        (4..4, source.to_owned())
    );
    assert_eq!(apply(3..9, &["D"]), (3..4, "a\nb\nc\nD".to_owned()));
}

// --- fuzz ---

const LCG_MUL: u64 = 6_364_136_223_846_793_005;
const LCG_ADD: u64 = 1_442_695_040_888_963_407;
const SEEDS: u64 = 4000;
const PARTS: [&str; 24] = [
    "Anna", "geht", "ÄÖÜ", "🎬", "ANNA", "INT.", "KÜCHE", " ", " ", "*", "**", "_", "\\*", "\\",
    "#1#", "[[n]]", ".", "!", "@", "^", "/", "(V.O.)", ">", "<",
];
const LINE_PARTS: u64 = 7;

struct Gen(u64);

impl Gen {
    fn next(&mut self, below: u64) -> u64 {
        self.0 = self.0.wrapping_mul(LCG_MUL).wrapping_add(LCG_ADD);

        (self.0 >> 33) % below
    }

    fn line(&mut self) -> String {
        if self.next(5) == 0 {
            return String::new();
        }
        let count = 1 + self.next(LINE_PARTS);

        (0..count)
            .map(|_| PARTS[self.next(PARTS.len() as u64) as usize])
            .collect()
    }

    fn text(&mut self) -> String {
        let lines = 1 + self.next(8);

        (0..lines)
            .map(|_| self.line())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// --- what a line does not hide stays in the text ---

#[test]
fn what_is_not_hidden_stays_in_the_text() {
    let line = ".INT. KÜCHE *x* \\* [[n]] #12#";
    let only = |hide: &[Hide]| shown_lines(line, hide).remove(0);

    assert_eq!(only(&[Hide::Emphasis]).text, ".INT. KÜCHE x * [[n]] #12#");
    assert_eq!(only(&[Hide::Forcing]).text, "INT. KÜCHE *x* \\* [[n]] #12#");
    assert_eq!(only(&[Hide::Number]).text, ".INT. KÜCHE *x* \\* [[n]]");
    assert_eq!(only(&[Hide::Notes]).text, ".INT. KÜCHE *x* \\*  #12#");
    assert_eq!(only(&[]).text, line);
    assert_eq!(only(&[Hide::Notes]).notes.len(), 1);
    assert!(only(&[Hide::Emphasis]).notes.is_empty());
    assert_eq!(only(&[Hide::Emphasis]).runs.len(), 3);
    assert_eq!(only(&[Hide::Number]).number.as_deref(), Some("12"));
}

#[test]
fn the_title_page_hides_only_when_asked() {
    let text = "Title: X\n\nAnna.";

    assert_eq!(shown_lines(text, &[])[0].hidden, Hidden::No);
    assert_eq!(
        shown_lines(text, &[Hide::TitlePage])[0].hidden,
        Hidden::TitlePage
    );
}

#[test]
fn every_choice_of_what_to_hide_comes_back() {
    let all = [Hide::Emphasis, Hide::Forcing, Hide::Number, Hide::Notes];

    for set in 0..1 << all.len() {
        let hide: Vec<Hide> = (0..all.len())
            .filter(|i| set >> i & 1 == 1)
            .map(|i| all[i])
            .collect();
        let lines: Vec<&str> = CANON.split('\n').collect();

        for (line, shown) in lines.iter().zip(shown_lines(CANON, &hide)) {
            let again = edit(
                line,
                shown.kind,
                shown.shape,
                &hide,
                &format_only(&shown.runs),
                Untouched::Rewrite,
            );
            assert_eq!(&again, line, "{hide:?}");
        }
    }
}

// --- a written line reads as the kind it was ---

/// The line `source` with `text` typed in, then the whole text read again: the kinds, and the
/// shown text of the line.
fn kinds_after(source: &str, below: &str, text: &str) -> (Vec<TextKind>, String) {
    let shown = shown_one(source);
    let new = edit_line(
        source,
        shown.kind,
        shown.shape,
        &ALL,
        &diff(&shown.text, text, &[]),
    );
    let all = format!("{new}{below}");
    let read = shown_lines(&all, &ALL);

    (read.iter().map(|s| s.kind).collect(), read[0].text.clone())
}

#[test]
fn a_line_stays_what_it_was_when_its_marks_go() {
    use TextKind::*;
    let cases = [
        ("*!* ist wichtig.", "! ist wichtig.", "", vec![Action]),
        ("*#1* Hit", "#1 Hit", "", vec![Action]),
        ("*>* Hallo", "> Hallo", "", vec![Action]),
        ("*INT.* KÜCHE", "INT. KÜCHE", "", vec![Action]),
        ("__>Text", ">Text!", "", vec![Action]),
        ("__!INT.", "!INT.", "\nhallo", vec![Character, Dialogue]),
    ];

    for (source, text, below, kinds) in cases {
        let (read, shown) = kinds_after(source, below, text);

        assert_eq!(read, kinds, "{source:?}");
        assert_eq!(shown, text, "{source:?}");
    }
}

#[test]
fn a_typed_start_may_change_the_kind() {
    let (read, _) = kinds_after("Es ist spät.", "", "INT. SAAL - TAG");

    assert_eq!(read, [TextKind::Heading]);
}

#[test]
fn a_long_line_with_two_far_changes_is_quick() {
    let word = "Anna geht *langsam* über den Hof. ";
    let line = word.repeat(12000 / word.len());
    let shown = shown_one(&line);
    let len = shown.text.chars().count();

    let start = std::time::Instant::now();
    let once = splice(&line, 0..4, "Eva");
    let new = splice(&once, len - 13..len - 9, "Eve");

    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
    let text = shown_one(&new).text;
    assert!(text.starts_with("Eva geht"), "{text}");
    assert!(text.contains("Eve"), "{text}");
}

mod edit;
mod source;
mod writer;

use edit::{has_marks, moves_only_marks};

#[test]
fn the_marks_around_an_emphasis_are_the_ones_the_writer_writes() {
    let marks = |bold, italic, underline| Marks {
        bold,
        italic,
        underline,
        note: false,
        boneyard: false,
    };
    let around = |m: Marks| crate::marks_around(m);
    let pair = |both: &str| (both.to_owned(), both.chars().rev().collect::<String>());

    assert_eq!(
        around(marks(false, false, false)),
        (String::new(), String::new())
    );
    assert_eq!(around(marks(true, false, false)), pair("**"));
    assert_eq!(around(marks(false, true, false)), pair("*"));
    assert_eq!(around(marks(false, false, true)), pair("_"));
    assert_eq!(around(marks(true, true, false)), pair("***"));
    assert_eq!(
        around(marks(true, false, true)),
        ("_**".to_owned(), "**_".to_owned())
    );
    assert_eq!(
        around(marks(true, true, true)),
        ("_***".to_owned(), "***_".to_owned())
    );

    // A note and a boneyard are no emphasis.
    let typed = Marks {
        note: true,
        boneyard: true,
        ..marks(false, false, false)
    };
    assert_eq!(around(typed), (String::new(), String::new()));
}
