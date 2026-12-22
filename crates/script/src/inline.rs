//! Marks inside a line of Fountain text: emphasis, notes and boneyards, so a surface can
//! show them without reading the rules again.

use crate::parse::{BONEYARD_CLOSE, BONEYARD_OPEN, ESCAPE, NOTE_CLOSE, NOTE_OPEN, STAR};

pub(crate) const UNDERLINE: char = '_';

/// What is left of a note that stood alone in brackets.
const EMPTY_BRACKETS: &str = "()";
/// Longest run of stars that means emphasis: `***bold italic***`.
const MAX_STARS: usize = 3;

/// What applies to a character.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub note: bool,
    pub boneyard: bool,
}

impl Marks {
    /// Only the emphasis (bold, italic, underline): what shows on a page. A note and a boneyard
    /// are not emphasis.
    pub fn emphasis_only(self) -> Marks {
        Marks {
            note: false,
            boneyard: false,
            ..self
        }
    }

    /// Whether the characters are bold, italic or underlined.
    pub fn has_emphasis(&self) -> bool {
        self.bold || self.italic || self.underline
    }
}

/// Characters `start..end` of the line share `marks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    pub start: usize,
    pub end: usize,
    pub marks: Marks,
}

fn starts(chars: &[char], at: usize, token: &str) -> bool {
    token
        .chars()
        .enumerate()
        .all(|(i, t)| chars.get(at + i) == Some(&t))
}

fn find(chars: &[char], from: usize, token: &str) -> Option<usize> {
    (from..chars.len()).find(|&i| starts(chars, i, token))
}

/// Length of the run of `c` at `at`.
fn run_of(chars: &[char], at: usize, c: char) -> usize {
    chars[at..].iter().take_while(|&&x| x == c).count()
}

/// Whether the same star run comes again later on the line.
fn closes_later(chars: &[char], from: usize, run: usize) -> bool {
    let mut at = from;

    while at < chars.len() {
        if chars[at] == ESCAPE {
            at += 2;
            continue;
        }
        if chars[at] != STAR {
            at += 1;
            continue;
        }
        let here = run_of(chars, at, STAR);
        if here == run {
            return true;
        }
        at += here;
    }

    false
}

/// Reads one line. `in_boneyard` says whether the line starts inside a `/* … */` that an
/// earlier line opened; the second value says whether the next line does.
///
/// Emphasis counts only when its closing mark is on the same line, so a lone `*` is text.
/// Example: `a *b* [[c]]` gives italic for `*b*` and note for `[[c]]`.
pub fn inline_runs(line: &str, in_boneyard: bool) -> (Vec<Run>, bool) {
    let scan = scan(line, in_boneyard);

    (runs(&scan.marks), scan.boneyard)
}

/// What `scan` found: the marks of each character, which characters open or close an
/// emphasis (a lone `*` or `_` does neither), and whether the next line is in a boneyard.
struct Scan {
    marks: Vec<Marks>,
    toggles: Vec<bool>,
    boneyard: bool,
}

fn scan(line: &str, in_boneyard: bool) -> Scan {
    let chars: Vec<char> = line.chars().collect();
    let mut marks = vec![Marks::default(); chars.len()];
    let mut toggles = vec![false; chars.len()];
    let mut now = Marks::default();
    let mut boneyard = in_boneyard;
    let mut at = 0;

    while at < chars.len() {
        if boneyard {
            let end =
                find(&chars, at, BONEYARD_CLOSE).map_or(chars.len(), |i| i + BONEYARD_CLOSE.len());
            marks[at..end].iter_mut().for_each(|m| m.boneyard = true);
            boneyard = end == chars.len() && !starts(&chars, end.saturating_sub(2), BONEYARD_CLOSE);
            at = end;
            continue;
        }

        let c = chars[at];
        if starts(&chars, at, BONEYARD_OPEN) {
            boneyard = true;
            marks[at..at + 2].iter_mut().for_each(|m| m.boneyard = true);
            at += 2;
            continue;
        }
        if starts(&chars, at, NOTE_OPEN) {
            if let Some(end) = find(&chars, at + 2, NOTE_CLOSE) {
                let end = end + NOTE_CLOSE.len();
                marks[at..end].iter_mut().for_each(|m| m.note = true);
                at = end;
                continue;
            }
        }
        if c == ESCAPE {
            // An escaped character is text inside the emphasis it stands in.
            paint(&mut marks, at, 2, now, now);
            at += 2;
            continue;
        }

        let before = now;
        let step = match c {
            STAR => toggle_stars(&chars, at, &mut now),
            UNDERLINE => toggle_underline(&chars, at, &mut now),
            _ => 1,
        };
        // The marks of an emphasis count to it, the opening and the closing one.
        paint(&mut marks, at, step, before, now);
        // A mark that changed the emphasis is a mark; any other is text.
        if now != before {
            toggles[at..at + step].iter_mut().for_each(|t| *t = true);
        }
        at += step;
    }

    Scan {
        marks,
        toggles,
        boneyard,
    }
}

/// Gives `len` characters from `at` the emphasis that holds before or after them.
fn paint(marks: &mut [Marks], at: usize, len: usize, before: Marks, now: Marks) {
    for m in marks.iter_mut().skip(at).take(len) {
        m.bold = before.bold || now.bold;
        m.italic = before.italic || now.italic;
        m.underline = before.underline || now.underline;
    }
}

/// Handles a run of stars at `at`; returns how many characters it took.
fn toggle_stars(chars: &[char], at: usize, now: &mut Marks) -> usize {
    let run = run_of(chars, at, STAR);
    if run > MAX_STARS {
        return run;
    }

    let open = match run {
        1 => now.italic,
        2 => now.bold,
        _ => now.bold && now.italic,
    };
    if !open && !closes_later(chars, at + run, run) {
        return run;
    }

    match run {
        1 => now.italic = !now.italic,
        2 => now.bold = !now.bold,
        _ => {
            now.bold = !open;
            now.italic = !open;
        }
    }

    run
}

fn toggle_underline(chars: &[char], at: usize, now: &mut Marks) -> usize {
    let closes = chars[at + 1..].contains(&UNDERLINE);
    if now.underline || closes {
        now.underline = !now.underline;
    }

    1
}

/// The text of `text` without what a reader does not say: notes, the marks of emphasis
/// (`*`, `_`) and the backslash of `\*`; lines are joined by a space. Example:
/// `Hallo [[Regie]] *laut*` gives `Hallo laut`.
/// Boneyards are gone before (the parser cuts them); a `/*` here is text, as in `Und/* oder`.
pub fn plain_text(text: &str) -> String {
    let mut out = String::new();

    for line in text.lines() {
        for (marks, part) in visible_runs(line) {
            if !marks.note {
                out.push_str(&part);
            }
        }
        out.push(' ');
    }

    // Left-out parts leave double spaces.
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Which characters `(ch, is_note)` of a line a reader gets: the one rule for leaving notes
/// out. A note goes with the blanks between it and the next one; a double blank left behind
/// loses one (`a [[x]] b` gives `a b`), and so does a blank left at an edge of the line.
pub(crate) fn outside_notes(chars: &[(char, bool)]) -> Vec<bool> {
    let mut keep = vec![true; chars.len()];
    // The last character that stays, so far.
    let mut before = None;
    let mut at = 0;

    while at < chars.len() {
        if !chars[at].1 {
            if keep[at] {
                before = Some(at);
            }
            at += 1;
            continue;
        }

        let end = notes_end(chars, at);
        keep[at..end].iter_mut().for_each(|k| *k = false);
        at = end;

        if before.is_some_and(|b: usize| chars[b].0 != ' ') {
            continue;
        }
        match (chars.get(end), before) {
            (Some((' ', _)), _) => keep[end] = false,
            (None, Some(b)) => keep[b] = false,
            _ => {}
        }
    }

    keep
}

/// Where the notes from `at` on end: neighbouring ones, and those only blanks apart, are one.
fn notes_end(chars: &[(char, bool)], at: usize) -> usize {
    let mut end = at;

    loop {
        end += chars[end..].iter().take_while(|c| c.1).count();
        let blanks = chars[end..]
            .iter()
            .take_while(|c| !c.1 && c.0.is_whitespace())
            .count();
        if blanks == 0 || !chars.get(end + blanks).is_some_and(|c| c.1) {
            return end;
        }
        end += blanks;
    }
}

/// `chars` of a line without its notes; `None` if the line holds notes and nothing else,
/// bracketed or not (`([[x]])`, `*[[x]]*`): it is not printed at all. The blanks go by the
/// text a reader sees, so the marks of emphasis stay where they are.
fn drop_notes(chars: Vec<Seen>) -> Option<Vec<Seen>> {
    if chars.iter().all(|c| !c.marks.note) {
        return Some(chars);
    }

    let read: Vec<(char, bool)> = chars
        .iter()
        .filter(|c| !c.is_mark)
        .map(|c| (c.ch, c.marks.note))
        .collect();
    let mut kept = outside_notes(&read).into_iter();
    let left: Vec<Seen> = chars
        .into_iter()
        .filter(|c| c.is_mark || kept.next().unwrap_or(true))
        .collect();
    let said: String = left
        .iter()
        .filter(|c| !c.is_mark && !c.ch.is_whitespace())
        .map(|c| c.ch)
        .collect();

    (!said.is_empty() && said != EMPTY_BRACKETS).then_some(left)
}

/// The name of a cue with its extension, without their notes: `ANNA (V.O. [[x]])` gives
/// `ANNA (V.O.)`, `ANNA ([[x]])` gives `ANNA`.
pub(crate) fn cue_text(name: &str, extension: Option<&str>) -> String {
    let name = strip_notes(name);
    let extension = extension.map(strip_notes).filter(|e| !e.is_empty());

    match extension {
        Some(extension) => format!("{name} ({extension})"),
        None => name,
    }
}

/// The characters of a line as they print: `seen_chars` without the notes (`drop_notes`).
pub(crate) fn printed_chars(line: &str) -> Option<Vec<Seen>> {
    drop_notes(seen_chars(line))
}

/// `text` as typed, marks of emphasis and all, without its notes; a line of notes only is
/// gone. Example: `Nacht [[alt]]` gives `Nacht`. For printed text that is not set in runs.
pub fn strip_notes(text: &str) -> String {
    let lines: Vec<String> = text
        .split('\n')
        .filter_map(|line| drop_notes(all_chars(line)))
        .map(|chars| chars.iter().map(|c| c.ch).collect())
        .collect();

    lines.join("\n")
}

/// `text` without the blanks and notes at its ends; still a slice of it. Example:
/// `SAAL [[x]]` gives `SAAL`.
pub(crate) fn without_end_notes(text: &str) -> &str {
    let mut left = text.trim();

    loop {
        let cut = match left.strip_suffix(NOTE_CLOSE) {
            Some(head) => head.rfind(NOTE_OPEN).map(|at| &left[..at]),
            None => left
                .strip_prefix(NOTE_OPEN)
                .and_then(|tail| tail.split_once(NOTE_CLOSE))
                .map(|(_, tail)| tail),
        };
        let Some(cut) = cut else {
            return left;
        };
        left = cut.trim();
    }
}

/// The notes of a line, without their brackets, in order. Example: `a [[b]] c [[d]]` gives
/// `b` and `d`; `[[b]][[d]]`, which has no text between, gives the same two.
pub fn inline_notes(line: &str) -> Vec<String> {
    let split = format!("{NOTE_CLOSE}{NOTE_OPEN}");
    let mut notes = Vec::new();

    // Neighbouring notes are one run, so the brackets between them are cut here.
    for (_, part) in visible_runs(line).iter().filter(|(marks, _)| marks.note) {
        let inner = part
            .trim_start_matches(NOTE_OPEN)
            .trim_end_matches(NOTE_CLOSE);

        notes.extend(inner.split(&split).map(str::to_owned));
    }

    notes
}

/// The runs of a line with the text a reader sees: the marks that open or close an emphasis
/// are gone, and so is the backslash of `\*`, `\_`, `\[` and `\\`; a `*` or `_` that opens
/// nothing is text. Notes come with their marks, for the caller to leave out.
pub(crate) fn visible_runs(line: &str) -> Vec<(Marks, String)> {
    let chars: Vec<char> = line.chars().collect();
    let scan = scan(line, false);
    let escapes = escape_marks(&chars);

    runs(&scan.marks)
        .iter()
        .map(|run| {
            let mut part = String::new();
            for i in run.start..run.end {
                if !scan.toggles[i] && !escapes[i] {
                    part.push(chars[i]);
                }
            }

            (run.marks, part)
        })
        .collect()
}

/// A character a reader sees: where it stands in the line (a byte) and what applies to it.
pub(crate) struct Seen {
    pub ch: char,
    pub at: usize,
    pub marks: Marks,
    /// A backslash stood before it in the line: `\*` is the text `*`.
    pub escaped: bool,
    pub is_mark: bool,
}

/// The characters of a line as a reader sees them, like `visible_runs` but one by one. A note
/// (and a `/*` that the parser left) stays as typed, marks and backslashes included.
pub(crate) fn seen_chars(line: &str) -> Vec<Seen> {
    let mut all = all_chars(line);
    all.retain(|seen| !seen.is_mark);

    all
}

/// Every character of a line with what the reader makes of it; `is_mark` tells the ones that
/// only open or close an emphasis or protect a character (`*`, `_`, `\`), which the reader
/// does not say.
pub(crate) fn all_chars(line: &str) -> Vec<Seen> {
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let scan = scan(line, false);
    let plain: Vec<char> = chars.iter().map(|(_, c)| *c).collect();
    let escapes = escape_marks(&plain);

    chars
        .iter()
        .enumerate()
        .map(|(i, &(at, ch))| {
            let marks = scan.marks[i];
            let typed = marks.note || marks.boneyard;

            Seen {
                ch,
                at,
                marks,
                escaped: i > 0 && escapes[i - 1],
                is_mark: !typed && (scan.toggles[i] || escapes[i]),
            }
        })
        .collect()
}

/// Which characters are a backslash that protects what follows (a mark, a bracket or another
/// backslash). The protected character is text, so `\\*` is a backslash and
/// then a mark.
fn escape_marks(chars: &[char]) -> Vec<bool> {
    let mut escapes = vec![false; chars.len()];
    let mut i = 0;

    while i < chars.len() {
        let protects = chars[i] == ESCAPE
            && chars
                .get(i + 1)
                .is_some_and(|c| is_mark(*c) || *c == ESCAPE || *c == NOTE_BRACKET);
        escapes[i] = protects;
        i += if protects { 2 } else { 1 };
    }

    escapes
}

/// The character a note opens with.
pub(crate) const NOTE_BRACKET: char = '[';

fn is_mark(c: char) -> bool {
    c == STAR || c == UNDERLINE
}

/// Joins neighbours with the same marks; plain text gets runs too, so they cover the line.
pub(crate) fn runs(marks: &[Marks]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();

    for (i, m) in marks.iter().enumerate() {
        match out.last_mut() {
            Some(last) if last.marks == *m => last.end = i + 1,
            _ => out.push(Run {
                start: i,
                end: i + 1,
                marks: *m,
            }),
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_come_out_without_brackets() {
        assert_eq!(inline_notes("a [[b]] *c* [[d]]"), ["b", "d"]);
        assert_eq!(inline_notes("[[b]][[d]]"), ["b", "d"]);
        assert!(inline_notes("keine *Notiz*").is_empty());
    }

    fn marked(line: &str) -> Vec<(String, Marks)> {
        let chars: Vec<char> = line.chars().collect();
        let (runs, _) = inline_runs(line, false);

        runs.iter()
            .map(|r| (chars[r.start..r.end].iter().collect(), r.marks))
            .collect()
    }

    fn only(f: impl Fn(&mut Marks)) -> Marks {
        let mut m = Marks::default();
        f(&mut m);
        m
    }

    #[test]
    fn emphasis_covers_its_marks() {
        let got = marked("a *b* **c** ***d*** _e_");

        let italic = only(|m| m.italic = true);
        let bold = only(|m| m.bold = true);
        let both = only(|m| {
            m.bold = true;
            m.italic = true;
        });
        let under = only(|m| m.underline = true);
        let plain = Marks::default();
        assert_eq!(
            got,
            [
                ("a ".to_owned(), plain),
                ("*b*".to_owned(), italic),
                (" ".to_owned(), plain),
                ("**c**".to_owned(), bold),
                (" ".to_owned(), plain),
                ("***d***".to_owned(), both),
                (" ".to_owned(), plain),
                ("_e_".to_owned(), under),
            ]
        );
    }

    #[test]
    fn a_lone_mark_is_text() {
        for line in ["2 * 3", "a_b", "**auf", "x \\*y\\* z"] {
            assert_eq!(
                marked(line),
                [(line.to_owned(), Marks::default())],
                "{line}"
            );
        }
    }

    #[test]
    fn notes_mark_their_brackets() {
        let got = marked("Hallo [[prüfen]] Welt");

        assert_eq!(got.len(), 3);
        assert_eq!(got[1], ("[[prüfen]]".to_owned(), only(|m| m.note = true)));
        assert_eq!(marked("[[offen")[0].1, Marks::default());
    }

    #[test]
    fn a_boneyard_can_run_over_lines() {
        let (first, open) = inline_runs("a /* b", false);
        assert!(open);
        assert_eq!(first[1].marks, only(|m| m.boneyard = true));

        let (middle, open) = inline_runs("noch drin", true);
        assert!(open);
        assert_eq!(middle.len(), 1);
        assert!(middle[0].marks.boneyard);

        let (last, open) = inline_runs("ende */ danach", true);
        assert!(!open);
        assert_eq!(last.len(), 2);
        assert!(last[0].marks.boneyard && !last[1].marks.boneyard);

        let (whole, open) = inline_runs("x /* y */ z", false);
        assert!(!open);
        assert_eq!(whole.len(), 3);
    }

    #[test]
    fn plain_text_drops_notes_and_marks() {
        assert_eq!(
            plain_text("Hallo [[Notiz an Regie]] *laut* _jetzt_.\nNoch **mehr**."),
            "Hallo laut jetzt. Noch mehr."
        );
        assert_eq!(plain_text("Zwei \\* drei"), "Zwei * drei");
        assert_eq!(
            plain_text("Hallo  *laut* Und/* oder."),
            "Hallo laut Und/* oder."
        );
        assert_eq!(plain_text("[[Nur eine Notiz]]"), "");
    }

    #[test]
    fn runs_cover_the_whole_line() {
        let (runs, _) = inline_runs("ä *b* ü", false);

        assert_eq!(runs.first().map(|r| r.start), Some(0));
        assert_eq!(runs.last().map(|r| r.end), Some(7));
        assert!(inline_runs("", false).0.is_empty());
    }

    #[test]
    fn emphasis_is_bold_italic_underline_only() {
        let all = Marks {
            bold: true,
            italic: true,
            underline: true,
            note: true,
            boneyard: true,
        };
        let shown = all.emphasis_only();

        assert!(shown.bold && shown.italic && shown.underline);
        assert!(!shown.note && !shown.boneyard);
        assert!(shown.has_emphasis());
        assert!(!Marks::default().has_emphasis());
        assert!(!only(|m| m.note = true).has_emphasis());
        assert!(!only(|m| m.boneyard = true).has_emphasis());
        assert!(only(|m| m.underline = true).has_emphasis());
    }
}
