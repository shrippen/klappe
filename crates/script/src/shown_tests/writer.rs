//! The fuzz of the projection, and the writer for more than one change, touching marks and
//! typed blanks.

use super::*;

#[test]
fn fuzz_a_line_without_change_reads_the_same() {
    let mut gen = Gen(1);
    let mut changed = 0;

    // `round_trip` checks that every line written differently only moved marks and notes.
    for _ in 0..SEEDS {
        changed += round_trip(&gen.text());
    }

    assert!(changed > 0, "no line was written differently");
}

const WORDS: [&str; 4] = ["Anna", "ÄÖÜ", "🎬", " "];

/// A word typed into a line shows as that word, and no other line changes.
#[test]
fn fuzz_an_edit_changes_only_its_line() {
    let mut gen = Gen(2);
    let mut moved = 0;

    for _ in 0..SEEDS {
        let source = gen.text();
        let lines: Vec<String> = source.split('\n').map(str::to_owned).collect();
        let shown = shown_lines(&source, &ALL);
        let at = gen.next(lines.len() as u64) as usize;
        let one = &shown[at];

        let mut chars: Vec<char> = one.text.chars().collect();
        let place = gen.next(chars.len() as u64 + 1) as usize;
        let word = WORDS[gen.next(WORDS.len() as u64) as usize];
        let mut marks = marks_of(&one.runs, chars.len());
        chars.splice(place..place, word.chars());
        marks.splice(place..place, vec![Marks::default(); word.chars().count()]);
        let text: String = chars.iter().collect();
        let change = LineEdit {
            removed: place..place,
            typed: word.to_owned(),
            runs: runs(&marks),
        };
        let new = edit_line(&lines[at], one.kind, one.shape, &ALL, &change);

        let splice = splice_lines(&source, at..at + 1, std::slice::from_ref(&new));
        let mut edited = lines.clone();
        edited.splice(splice.from..splice.to, splice.lines);
        assert_eq!(edited.len(), lines.len(), "{source:?}");
        for (i, line) in edited.iter().enumerate().filter(|(i, _)| *i != at) {
            assert_eq!(line, &lines[i], "line {i} of {source:?}");
        }

        let all_after = shown_lines(&edited.join("\n"), &ALL);
        let after = all_after[at].clone();
        if after.kind != one.kind || after.shape != one.shape {
            moved += 1;
            continue;
        }
        // The lines around it read as they did.
        let kinds = |l: &[ShownLine]| l.iter().map(|s| s.kind).collect::<Vec<_>>();
        assert_eq!(
            kinds(&all_after),
            kinds(&shown),
            "{:?} -> {new:?} in {source:?}",
            lines[at]
        );
        // The number, the notes and the forcing mark of the line stay.
        let texts = |l: &ShownLine| l.notes.iter().map(|n| n.text.clone()).collect::<Vec<_>>();
        assert_eq!(after.number, one.number, "{:?} -> {new:?}", lines[at]);
        assert_eq!(texts(&after), texts(one), "{:?} -> {new:?}", lines[at]);
        let hidden: String = lines[at].chars().take(one.cols[0]).collect();
        if !hidden.contains(['*', '_', '\\', '[']) {
            assert!(new.starts_with(&hidden), "{:?} -> {new:?}", lines[at]);
        }

        // Marks the user left alone and a word that splits them are the user's: `**` becomes
        // italic between two stars once something stands between them.
        // A line the lines around it decide reads differently by itself: the writer cannot know.
        let by_itself = shown_lines(&new, &ALL).remove(0).text;
        if one.text.contains(['*', '_', '\\', '[', '/']) || by_itself != after.text {
            continue;
        }
        assert_eq!(after.text, text, "{:?} -> {new:?} in {source:?}", lines[at]);
    }

    // A word makes a blank line action or a cue not capitals; most lines stay what they are.
    assert!(
        moved * 2 < SEEDS as usize,
        "{moved} lines changed their kind"
    );
}

// --- the writer for more than one change, touching marks and typed blanks ---

#[test]
fn two_changes_keep_the_escapes_and_the_notes() {
    let twice = |source: &str, first: (Range<usize>, &str), last: (Range<usize>, &str)| {
        let once = splice(source, first.0, first.1);

        splice(&once, last.0, last.1)
    };

    assert_eq!(
        twice("a \\*Stern\\* a", (0..1, "o"), (10..11, "o")),
        "o \\*Stern\\* o"
    );
    assert_eq!(
        twice("Anna sagt \\[[nein]] Anna", (3..4, "e"), (22..23, "e")),
        "Anne sagt \\[[nein]] Anne"
    );
    assert_eq!(
        twice("a Wort [[Regie]] Stern a", (0..1, "o"), (14..15, "o")),
        "o Wort [[Regie]] Stern o"
    );
}

#[test]
fn only_the_blocked_run_loses_its_emphasis() {
    let line = "Er sagt *nie* wieder _ja_ und *nein*";
    let shown = shown_one(line);
    let mut marks = marks_of(&shown.runs, shown.text.chars().count());
    marks[11].bold = true;
    let source = edit_line(
        line,
        shown.kind,
        shown.shape,
        &ALL,
        &format_only(&runs(&marks)),
    );
    let again = shown_one(&source);

    // The bold blank would touch the stars of `nie`: it stays plain, the rest keeps its marks.
    marks[11].bold = false;
    assert_eq!(again.text, shown.text);
    assert_eq!(marks_of(&again.runs, marks.len()), marks);
}

#[test]
fn a_typed_blank_before_a_closing_mark_stays() {
    for (line, typed_text) in [
        (">ENDE<", "ENDE "),
        ("INT.#1#", "INT. "),
        ("@ANNA^", "ANNA "),
    ] {
        let source = typed(line, typed_text);

        assert_eq!(
            shown_one(&source).text,
            typed_text,
            "{line:?} -> {source:?}"
        );
    }
}

/// A blank typed at any place of a line shows as that blank the next time.
#[test]
fn fuzz_a_typed_blank_is_not_lost() {
    let mut gen = Gen(3);
    let mut tried = 0;

    for _ in 0..SEEDS {
        let line = gen.line();
        let shown = shown_one(&line);
        if shown.shape != Shape::Shown {
            continue;
        }

        let chars: Vec<char> = shown.text.chars().collect();
        let marks = marks_of(&shown.runs, chars.len());
        for place in 0..=chars.len() {
            let near = |i: usize| chars.get(i).is_some_and(|c| "*_\\[]/".contains(*c));
            if place > 0 && near(place - 1) || near(place) {
                continue;
            }

            let mut text = chars.clone();
            text.insert(place, ' ');
            let mut new_marks = marks.clone();
            new_marks.insert(
                place,
                new_marks
                    .get(place.wrapping_sub(1))
                    .copied()
                    .unwrap_or_default(),
            );
            let text: String = text.iter().collect();
            let change = LineEdit {
                removed: place..place,
                typed: " ".to_owned(),
                runs: runs(&new_marks),
            };
            let new = edit_line(&line, shown.kind, shown.shape, &ALL, &change);

            let after = shown_one(&new);
            tried += 1;
            if after.kind != shown.kind || after.shape != Shape::Shown {
                continue;
            }
            assert_eq!(after.text, text, "{line:?} + blank at {place} -> {new:?}");
            assert_eq!(after.number, shown.number, "{line:?} -> {new:?}");
        }
    }

    assert!(tried > 1000, "{tried} edits");
}
