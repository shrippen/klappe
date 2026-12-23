//! What a typed character corrects in the screenplay (K-25). Of the text that was not typed
//! key by key, only the word and the characters directly before the key change, nothing else;
//! an undone correction does not come back with the next key. A line typed from its start
//! that only now turns out to be no cue is corrected as a whole.
//!
//! ```text
//! typed  before       after
//!  "     Er ruft: ▌   Er ruft: „▌
//!  .     Nein..▌      Nein…▌
//!  ␠     Ja --▌       Ja – ▌
//!  ␠     DIe▌         Die ▌
//!  w     ein  ▌       ein w▌
//! ```
//!
//! Title page, scene headings, cues, notes and boneyard stay as typed.

use klappe_model::{AutoRule, Autocorrect, ScriptLanguage};

use crate::parse::{heading_prefix, FORCE_CHARACTER, FORCE_HEADING};
use crate::text::in_capitals;
use crate::{text_kinds, Bare, TextKind};

/// What to put in place of the text from byte `from` to behind the typed character; `put`
/// holds that character, changed or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    pub from: usize,
    pub put: String,
}

const ELLIPSIS: &str = "…";

/// How words with two capitals start that are no slip of the shift key, in lower case:
/// `VWler`, `DJane`, `OKed`, `MHz`.
const KEPT_STARTS: [&str; 10] = [
    "vw", "dj", "ok", "tv", "pc", "cd", "mhz", "ghz", "thz", "ust",
];

/// The plural ending of an abbreviation (`CDs`), no slip either.
const PLURAL: &str = "s";

/// Shortened words that start with an apostrophe (`'ne`), in lower case.
const SHORT_DE: [&str; 13] = [
    "ne", "n", "nen", "nem", "ner", "s", "rein", "raus", "rum", "runter", "rauf", "rüber", "ran",
];
const SHORT_EN: [&str; 8] = ["em", "cause", "til", "tis", "twas", "n", "bout", "round"];

/// The one of `SHORT_EN` with an apostrophe behind it too: `rock 'n' roll`.
const SHORT_AND: &str = "n";

/// Words spelled with two capitals, also with an ending: `EMails`.
const KEPT_WORDS: [&str; 6] = ["UBahn", "SBahn", "EMail", "TShirt", "IPhone", "IPad"];

/// How many digits a shortened year has: `'68`, `'90s`.
const YEAR_DIGITS: usize = 2;

/// What may follow them: `'90s`, `'90er`, `'90ern`.
const DECADE_ENDS: [&str; 4] = ["", PLURAL, "er", "ern"];

/// What may stand between a word and the quote that closes its quotation: `'Raus!'`.
const SENTENCE_ENDS: [char; 5] = ['.', '!', '?', ',', '…'];

/// The quotes of a language.
struct Quotes {
    open: char,
    close: char,
    open_single: char,
    close_single: char,
}

const APOSTROPHE: char = '’';

fn quotes_of(language: ScriptLanguage) -> Quotes {
    match language {
        ScriptLanguage::De => Quotes {
            open: '„',
            close: '“',
            open_single: '‚',
            close_single: '‘',
        },
        ScriptLanguage::En => Quotes {
            open: '“',
            close: '”',
            open_single: '‘',
            close_single: APOSTROPHE,
        },
    }
}

/// The correction for `typed`, which ends at byte `end` of `text` (the text with it); `None`
/// when it stays as typed. A line break stands for Enter. From byte `typed_from` on `text` was
/// typed key by key: only then is a line that turns out to be no cue corrected from its start.
pub fn autocorrect(
    text: &str,
    end: usize,
    typed: char,
    typed_from: usize,
    rules: &Autocorrect,
    language: ScriptLanguage,
) -> Option<Correction> {
    let at = end.checked_sub(typed.len_utf8())?;
    if !text.get(at..end)?.starts_with(typed) {
        return None;
    }

    let start = text[..at].rfind('\n').map_or(0, |n| n + 1);
    let line = &text[start..at];
    let rest = text[end..].split('\n').next().unwrap_or_default();

    let keys = Keys {
        rest,
        rules,
        quotes: quotes_of(language),
        language,
    };
    // The key that shows a line which could have become a cue to be action.
    let turns_action = may_be_cue(&format!("{line}{rest}"))
        && !may_be_cue(&format!("{line}{typed}{rest}"))
        && follows_blank(text, start);
    let head = match turns_action {
        false => keys.press(line, typed, typed_from.saturating_sub(start)),
        true if typed_from <= start => keys.replay(line, typed),
        true => return None,
    };

    let before = &text[start..end];
    if head == before {
        return None;
    }
    // Asked only now: most keys change nothing.
    if is_left_alone(text, start, at) {
        return None;
    }

    let same: usize = before
        .chars()
        .zip(head.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();

    Some(Correction {
        from: start + same,
        put: head[same..].to_owned(),
    })
}

/// What holds for every key of one line.
struct Keys<'a> {
    /// The line behind the cursor.
    rest: &'a str,
    rules: &'a Autocorrect,
    quotes: Quotes,
    language: ScriptLanguage,
}

impl Keys<'_> {
    /// `line` with `typed` behind it, both corrected for what that key ends. From byte `mine`
    /// on the line was typed.
    fn press(&self, line: &str, typed: char, mine: usize) -> String {
        let mut head = line.to_owned();
        if self.rules.is_on(AutoRule::Spaces) {
            collapse_spaces(&mut head, typed, self.rest);
        }
        if self.rules.is_on(AutoRule::Dash) {
            shorten_dash(&mut head, typed, self.language);
        }
        if self.rules.is_on(AutoRule::Capitals)
            && !typed.is_alphanumeric()
            && is_prose(Bare::of(line).text())
        {
            fix_capitals(&mut head);
        }
        if self.rules.is_on(AutoRule::Quotes) {
            fix_quotes(&mut head, typed, &self.quotes, self.language, mine);
        }

        if self.rules.is_on(AutoRule::Ellipsis) && completes_ellipsis(&head, typed) {
            head.truncate(head.len() - 2);
            head.push_str(ELLIPSIS);
            return head;
        }
        let out = self.key(&mut head, typed, mine);
        head.push_str(&out);

        head
    }

    /// `line` and `typed` as if every key of them had gone into action.
    fn replay(&self, line: &str, typed: char) -> String {
        let mut head = String::new();

        for key in line.chars().chain([typed]) {
            // What went into a note or boneyard stays.
            if in_note(&head, head.len()) || head.rfind("/*") > head.rfind("*/") {
                head.push(key);
                continue;
            }
            head = self.press(&head, key, 0);
        }

        head
    }

    /// The typed character as it goes behind `head`; empty when it is dropped.
    fn key(&self, head: &mut String, typed: char, mine: usize) -> String {
        let quoting = self.rules.is_on(AutoRule::Quotes);

        match typed {
            // A second space between two words.
            ' ' if self.rules.is_on(AutoRule::Spaces)
                && head.ends_with(' ')
                && !head.trim().is_empty()
                && self.rest.starts_with(|c: char| !c.is_whitespace()) =>
            {
                String::new()
            }
            '"' if quoting => double_quote(&without_notes(head), &self.quotes),
            '\'' if quoting => {
                reopen_quotation(head, &self.quotes, mine);
                single_quote(&without_notes(head), &self.quotes)
            }
            _ => typed.to_string(),
        }
    }
}

/// Spaces before a word typed at the end of the line: one. At the end of a line two spaces
/// mean an empty line of a speech, so only the word behind them decides.
fn collapse_spaces(head: &mut String, typed: char, rest: &str) {
    let word_starts = !typed.is_whitespace() && rest.trim().is_empty();
    let words = head.trim_end_matches(' ').len();
    if word_starts && words > 0 && head.len() > words + 1 {
        head.truncate(words + 1);
    }
}

/// `--` becomes the language's dash once another character follows it.
fn shorten_dash(head: &mut String, typed: char, language: ScriptLanguage) {
    if typed == '-' || typed == '>' || !ends_in_double_hyphen(head) {
        return;
    }
    // Closes a `--` that stayed: the two stay alike.
    if without_notes(&head[..head.len() - 2]).matches("--").count() % 2 == 1 {
        return;
    }

    head.truncate(head.len() - 2);
    head.push(match language {
        ScriptLanguage::De => '–',
        ScriptLanguage::En => '—',
    });
}

/// Puts right a quote typed before, now that `typed` shows what it was.
fn fix_quotes(
    head: &mut String,
    typed: char,
    quotes: &Quotes,
    language: ScriptLanguage,
    mine: usize,
) {
    if language == ScriptLanguage::De {
        fix_apostrophe(head, typed, quotes);
    }
    if typed == '"' {
        restore_inches(head, quotes, mine);
    }
    if !typed.is_alphanumeric() {
        fix_short_word(head, typed, quotes, language);
    }
}

/// A `"` behind a letter with no quote open: the one that closed it behind a digit meant
/// inches (`„Nimm das 12" Rohr“`). From byte `mine` on the line was typed.
fn restore_inches(head: &mut String, quotes: &Quotes, mine: usize) {
    let read = without_notes(head);
    let closes = !opens(&read, quotes, (quotes.open, quotes.close));
    let after_digit = visible_last(&read).is_some_and(|c| c.is_ascii_digit());
    if !closes || after_digit || is_open(&read, quotes.open, quotes.close) {
        return;
    }

    let inches = head
        .rmatch_indices(quotes.close)
        .map(|(at, _)| at)
        .find(|at| head[..*at].ends_with(|c: char| c.is_ascii_digit()) && !in_note(head, *at))
        .filter(|at| *at >= mine);
    if let Some(at) = inches {
        head.replace_range(at..at + quotes.close.len_utf8(), "\"");
    }
}

/// `‚ne` and `‘90s` at the end of `head`: the word is a shortened one, its quote an apostrophe.
fn fix_short_word(head: &mut String, typed: char, quotes: &Quotes, language: ScriptLanguage) {
    let start = word_start(head);
    let word = head[start..].to_lowercase();
    let Some(before) = head[..start].strip_suffix(quotes.open_single) else {
        return;
    };

    let english = language == ScriptLanguage::En;
    // A quote behind the word closes a quotation, but for `'n'`.
    if typed == '\'' && !(english && word == SHORT_AND) {
        return;
    }
    let known: &[&str] = if english { &SHORT_EN } else { &SHORT_DE };
    if !is_year(&word) && !known.contains(&word.as_str()) {
        return;
    }

    head.replace_range(before.len()..start, &APOSTROPHE.to_string());
}

/// German closes a single quote with what English opens one with: a letter behind it shows it
/// was an apostrophe.
fn fix_apostrophe(head: &mut String, typed: char, quotes: &Quotes) {
    let mut back = head.chars().rev();
    let closed = back.next() == Some(quotes.close_single);
    if typed.is_alphabetic() && closed && back.next().is_some_and(char::is_alphabetic) {
        head.pop();
        head.push(APOSTROPHE);
    }
}

/// `90`, `90s`, `68`, `90er`: not `3` of `'3 Tage'`.
fn is_year(word: &str) -> bool {
    let end = word.trim_start_matches(|c: char| c.is_ascii_digit());

    word.len() - end.len() == YEAR_DIGITS && DECADE_ENDS.contains(&end)
}

/// `head` as a quote rule reads it, without its notes; blanks in front of the cursor stay.
fn without_notes(head: &str) -> String {
    // Stands for the key to come, so that no blank counts as the end of the line.
    const NEXT: char = 'x';

    let mut read = Bare::of(&format!("{head}{NEXT}")).text().to_owned();
    read.pop();

    read
}

fn in_note(head: &str, at: usize) -> bool {
    head[..at].rfind("[[") > head[..at].rfind("]]")
}

fn ends_in_double_hyphen(head: &str) -> bool {
    let Some(before) = head.strip_suffix("--") else {
        return false;
    };

    // `---` is a rule of its own, `<!--` a comment.
    !before.ends_with(['-', '!', '<'])
}

/// Whether the line holds `...` with the typed dot, not more.
fn completes_ellipsis(head: &str, typed: char) -> bool {
    typed == '.' && head.ends_with("..") && !head.ends_with("...")
}

/// Action and speech, not a line marked as something else.
fn is_prose(line: &str) -> bool {
    !line.starts_with(['#', '=', '~', '>', '!'])
}

/// Where the word at the end of `head` starts.
fn word_start(head: &str) -> usize {
    head.char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric())
        .last()
        .map_or(head.len(), |(i, _)| i)
}

/// `DIe` at the end of `head` becomes `Die`.
fn fix_capitals(head: &mut String) {
    let start = word_start(head);
    let word = &head[start..];

    let mut chars = word.chars();
    let (Some(first), Some(second)) = (chars.next(), chars.next()) else {
        return;
    };
    let tail = chars.as_str();
    let slipped = first.is_uppercase()
        && second.is_uppercase()
        && !tail.is_empty()
        && tail.chars().all(char::is_lowercase)
        && tail != PLURAL;
    let lower = word.to_lowercase();
    let kept = KEPT_STARTS.iter().any(|kept| lower.starts_with(kept))
        || KEPT_WORDS.iter().any(|kept| word.starts_with(kept));
    if !slipped || kept {
        return;
    }

    let fixed: String = std::iter::once(first)
        .chain(second.to_lowercase())
        .chain(tail.chars())
        .collect();
    head.replace_range(start.., &fixed);
}

/// The last character before the cursor that is no mark of emphasis.
fn visible_last(head: &str) -> Option<char> {
    head.chars().rev().find(|c| !matches!(c, '*' | '_'))
}

/// Whether a quote typed behind `head` opens; `pair` is the kind of quote it is.
fn opens(head: &str, quotes: &Quotes, pair: (char, char)) -> bool {
    let head = head.trim_end_matches(['*', '_']);
    let Some(last) = head.chars().next_back() else {
        return true;
    };

    // `Er sagt –"` opens, `Warte—"` closes an interrupted speech.
    if matches!(last, '–' | '—') {
        let before = head.chars().rev().nth(1);
        return before.is_none_or(char::is_whitespace);
    }

    // `Er sagt:"` opens, `„Folgendes:"` closes.
    if last == ':' {
        return !is_open(head, pair.0, pair.1);
    }

    last.is_whitespace()
        || matches!(last, '(' | '[' | '{' | '/' | '-' | '>' | '~')
        || last == quotes.open
        || last == quotes.open_single
}

/// Whether an `open` quote in `head` still waits for its `close`.
fn is_open(head: &str, open: char, close: char) -> bool {
    head.matches(open).count() > head.matches(close).count()
}

/// Whether a quotation opened with the straight `mark` still waits in `head`: what closes it
/// stays straight like it.
fn opened_straight(head: &str, mark: char, quotes: &Quotes, pair: (char, char)) -> bool {
    let opened = head
        .rfind(mark)
        .is_some_and(|at| opens(&head[..at], quotes, pair));

    opened && !is_open(head, pair.0, pair.1)
}

fn double_quote(head: &str, quotes: &Quotes) -> String {
    let pair = (quotes.open, quotes.close);
    if opens(head, quotes, pair) {
        return quotes.open.to_string();
    }
    if opened_straight(head, '"', quotes, pair) {
        return '"'.to_string();
    }

    // Inches: `12"` with no quote to close.
    let inches = visible_last(head).is_some_and(|c| c.is_ascii_digit())
        && !is_open(head, quotes.open, quotes.close);
    match inches {
        true => '"'.to_string(),
        false => quotes.close.to_string(),
    }
}

/// `’Raus!` with a closing quote coming: the word was no shortened one, but opened a
/// quotation.
fn reopen_quotation(head: &mut String, quotes: &Quotes, mine: usize) {
    let read = without_notes(head);
    let ended = visible_last(&read).is_some_and(|c| SENTENCE_ENDS.contains(&c));
    if !ended || is_open(&read, quotes.open_single, quotes.close_single) {
        return;
    }

    // At the start of a word: not the one of `geht’s`.
    let taken = head
        .rmatch_indices(APOSTROPHE)
        .map(|(at, _)| at)
        .find(|at| {
            let starts = head[..*at].chars().next_back();
            let word = starts.is_none_or(|c| c == ' ' || c == quotes.open);
            word && *at >= mine && !in_note(head, *at)
        });
    if let Some(at) = taken {
        head.replace_range(
            at..at + APOSTROPHE.len_utf8(),
            &quotes.open_single.to_string(),
        );
    }
}

fn single_quote(head: &str, quotes: &Quotes) -> String {
    let pair = (quotes.open_single, quotes.close_single);
    if opens(head, quotes, pair) {
        return quotes.open_single.to_string();
    }
    if opened_straight(head, '\'', quotes, pair) {
        return '\''.to_string();
    }

    // Feet: `6'2"`.
    let open = is_open(head, quotes.open_single, quotes.close_single);
    if !open && visible_last(head).is_some_and(|c| c.is_ascii_digit()) {
        return '\''.to_string();
    }

    match open {
        true => quotes.close_single.to_string(),
        false => APOSTROPHE.to_string(),
    }
}

/// Whether `line` has no small letter, notes and extensions aside: behind a blank one it
/// may be a cue, also one still to be named (`"`), before the speech below it makes it one.
/// A cue's extension may be small: `ANNA (leise)`, also while the bracket is open. A line
/// that starts with a bracket has no name in front of it, so none. `ß` counts as the parser
/// reads it: `GROßVATER` is in capitals.
fn may_be_cue(line: &str) -> bool {
    let bare = Bare::of(line);
    let text = bare.text().trim_start();
    let named = !text.starts_with('(');
    let mut depth = 0usize;
    let mut name = String::new();

    for c in text.chars() {
        match c {
            '(' if named => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            c if depth == 0 => name.push(c),
            _ => {}
        }
    }

    in_capitals(&name)
}

/// Whether the line starting at byte `start` follows a blank line or starts the text.
fn follows_blank(text: &str, start: usize) -> bool {
    let above = text[..start].strip_suffix('\n').unwrap_or_default();

    above
        .rsplit('\n')
        .find(|l| !Bare::of(l).is_notes_only())
        .is_none_or(|l| l.trim().is_empty())
}

/// Whether the line starting at byte `start` keeps what is typed at byte `at`: title page,
/// scene heading, cue, note or boneyard.
fn is_left_alone(text: &str, start: usize, at: usize) -> bool {
    let line = text[start..].split('\n').next().unwrap_or_default();
    let bare = Bare::of(line);
    let trimmed = bare.text().trim_start();
    let forced = trimmed.starts_with(FORCE_HEADING) && !trimmed.starts_with("..");
    if forced || heading_prefix(trimmed).is_some() || trimmed.starts_with(FORCE_CHARACTER) {
        return true;
    }

    // A note is read within its line, a boneyard over lines.
    let open = |before: &str, from: &str, to: &str| before.rfind(from) > before.rfind(to);
    if open(&text[start..at], "[[", "]]")
        || open(&text[..at], "/*", "*/")
        || (may_be_cue(line) && follows_blank(text, start))
    {
        return true;
    }

    let number = text[..start].matches('\n').count();
    matches!(
        text_kinds(text).get(number),
        Some(TextKind::Title | TextKind::Heading | TextKind::Character)
    )
}
