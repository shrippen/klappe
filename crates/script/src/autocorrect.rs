//! What a typed character corrects in the screenplay (K-25). Only the neighbourhood of that
//! character is looked at, so text that stood there before never changes on its own, and an
//! undone correction does not come back with the next key.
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
const KEPT_STARTS: [&str; 9] = ["vw", "dj", "ok", "tv", "pc", "cd", "mhz", "ghz", "thz"];

/// The plural ending of an abbreviation (`CDs`), no slip either.
const PLURAL: &str = "s";

/// Shortened words that start with an apostrophe (`'ne`), in lower case.
const SHORT_DE: [&str; 13] = [
    "ne", "n", "nen", "nem", "ner", "s", "rein", "raus", "rum", "runter", "rauf", "rüber", "ran",
];
const SHORT_EN: [&str; 8] = ["em", "cause", "til", "tis", "twas", "n", "bout", "round"];

/// The one of `SHORT_EN` with an apostrophe behind it too: `rock 'n' roll`.
const SHORT_AND: &str = "n";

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
/// when it stays as typed. A line break stands for Enter.
pub fn autocorrect(
    text: &str,
    end: usize,
    typed: char,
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

    let quotes = quotes_of(language);
    let mut head = corrected_head(line, typed, rest, rules, &quotes, language);
    if rules.is_on(AutoRule::Ellipsis) && completes_ellipsis(&head, typed) {
        head.truncate(head.len() - 2);
        head.push_str(ELLIPSIS);
    } else {
        let out = corrected_key(&head, line, typed, rest, rules, &quotes);
        head.push_str(&out);
    }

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

/// The line before the typed character, corrected for what that character ends.
fn corrected_head(
    line: &str,
    typed: char,
    rest: &str,
    rules: &Autocorrect,
    quotes: &Quotes,
    language: ScriptLanguage,
) -> String {
    let mut head = line.to_owned();
    if rules.is_on(AutoRule::Spaces) {
        collapse_spaces(&mut head, typed, rest);
    }
    if rules.is_on(AutoRule::Dash) {
        shorten_dash(&mut head, typed, language);
    }
    if rules.is_on(AutoRule::Capitals)
        && !typed.is_alphanumeric()
        && is_prose(Bare::of(line).text())
    {
        fix_capitals(&mut head);
    }
    if rules.is_on(AutoRule::Quotes) {
        fix_quotes(&mut head, typed, quotes, language);
    }

    head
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

    head.truncate(head.len() - 2);
    head.push(match language {
        ScriptLanguage::De => '–',
        ScriptLanguage::En => '—',
    });
}

/// Puts right a quote typed before, now that `typed` shows what it was.
fn fix_quotes(head: &mut String, typed: char, quotes: &Quotes, language: ScriptLanguage) {
    if language == ScriptLanguage::De {
        fix_apostrophe(head, typed, quotes);
    }
    if typed == '"' {
        restore_inches(head, quotes);
    }
    if !typed.is_alphanumeric() {
        fix_short_word(head, typed, quotes, language);
    }
}

/// A `"` behind a letter with no quote open: the one that closed it behind a digit meant
/// inches (`„Nimm das 12" Rohr“`).
fn restore_inches(head: &mut String, quotes: &Quotes) {
    let closes = !opens(head, quotes, (quotes.open, quotes.close));
    let after_digit = visible_last(head).is_some_and(|c| c.is_ascii_digit());
    if !closes || after_digit || is_open(head, quotes.open, quotes.close) {
        return;
    }

    let inches = head
        .rmatch_indices(quotes.close)
        .map(|(at, _)| at)
        .find(|at| head[..*at].ends_with(|c: char| c.is_ascii_digit()));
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
    let year = word.starts_with(|c: char| c.is_ascii_digit());
    if !year && !known.contains(&word.as_str()) {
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

/// The typed character as it goes behind `head`; empty when it is dropped.
fn corrected_key(
    head: &str,
    line: &str,
    typed: char,
    rest: &str,
    rules: &Autocorrect,
    quotes: &Quotes,
) -> String {
    match typed {
        // A second space between two words.
        ' ' if rules.is_on(AutoRule::Spaces)
            && head.ends_with(' ')
            && !head.trim().is_empty()
            && rest.starts_with(|c: char| !c.is_whitespace()) =>
        {
            String::new()
        }
        '"' if rules.is_on(AutoRule::Quotes) => double_quote(head, quotes),
        '\'' if rules.is_on(AutoRule::Quotes) => single_quote(head, line, quotes),
        _ => typed.to_string(),
    }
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
    if !slipped || KEPT_STARTS.iter().any(|kept| lower.starts_with(kept)) {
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

fn double_quote(head: &str, quotes: &Quotes) -> String {
    if opens(head, quotes, (quotes.open, quotes.close)) {
        return quotes.open.to_string();
    }

    // Inches: `12"` with no quote to close.
    let inches = visible_last(head).is_some_and(|c| c.is_ascii_digit())
        && !is_open(head, quotes.open, quotes.close);
    match inches {
        true => '"'.to_string(),
        false => quotes.close.to_string(),
    }
}

fn single_quote(head: &str, line: &str, quotes: &Quotes) -> String {
    if opens(head, quotes, (quotes.open_single, quotes.close_single)) {
        return quotes.open_single.to_string();
    }

    // Feet: `6'2"`.
    let open = is_open(head, quotes.open_single, quotes.close_single);
    if !open && visible_last(head).is_some_and(|c| c.is_ascii_digit()) {
        return '\''.to_string();
    }

    // `O'NEILL` is a name in capitals, maybe a cue being typed: another apostrophe would
    // make it another figure.
    let capitals = line.chars().any(char::is_alphabetic) && !line.chars().any(char::is_lowercase);
    if capitals && visible_last(head).is_some_and(char::is_alphabetic) {
        return '\''.to_string();
    }

    match open {
        true => quotes.close_single.to_string(),
        false => APOSTROPHE.to_string(),
    }
}

/// Whether the line starting at byte `start` is in capitals behind a blank line: a cue, also
/// before the speech below it makes it one. Notes count as for the parser.
fn is_new_cue(text: &str, start: usize) -> bool {
    let bare = Bare::of(text[start..].split('\n').next().unwrap_or_default());
    let line = bare.text();
    let capitals = line.chars().any(char::is_alphabetic) && !line.chars().any(char::is_lowercase);
    let above = text[..start].strip_suffix('\n').unwrap_or_default();

    capitals
        && above
            .rsplit('\n')
            .find(|l| !Bare::of(l).is_notes_only())
            .is_none_or(|l| l.trim().is_empty())
}

/// Whether the line starting at byte `start` keeps what is typed at byte `at`: title page,
/// scene heading, cue, note or boneyard.
fn is_left_alone(text: &str, start: usize, at: usize) -> bool {
    let bare = Bare::of(text[start..].split('\n').next().unwrap_or_default());
    let trimmed = bare.text().trim_start();
    let forced = trimmed.starts_with(FORCE_HEADING) && !trimmed.starts_with("..");
    if forced || heading_prefix(trimmed).is_some() || trimmed.starts_with(FORCE_CHARACTER) {
        return true;
    }

    // A note is read within its line, a boneyard over lines.
    let open = |before: &str, from: &str, to: &str| before.rfind(from) > before.rfind(to);
    if open(&text[start..at], "[[", "]]")
        || open(&text[..at], "/*", "*/")
        || is_new_cue(text, start)
    {
        return true;
    }

    let number = text[..start].matches('\n').count();
    matches!(
        text_kinds(text).get(number),
        Some(TextKind::Title | TextKind::Heading | TextKind::Character)
    )
}
