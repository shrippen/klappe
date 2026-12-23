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
use crate::{text_kinds, TextKind};

/// What to put in place of the text from byte `from` to behind the typed character; `put`
/// holds that character, changed or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    pub from: usize,
    pub put: String,
}

const ELLIPSIS: &str = "…";

/// Two capitals that are no slip of the shift key: units.
const KEPT_WORDS: [&str; 3] = ["MHz", "GHz", "THz"];

/// The plural ending of an abbreviation (`CDs`), no slip either.
const PLURAL: &str = "s";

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
    if rules.is_on(AutoRule::Capitals) && !typed.is_alphanumeric() && is_prose(line) {
        fix_capitals(&mut head);
    }
    if rules.is_on(AutoRule::Quotes) && language == ScriptLanguage::De {
        fix_apostrophe(&mut head, typed, quotes);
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

/// `DIe` at the end of `head` becomes `Die`.
fn fix_capitals(head: &mut String) {
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric())
        .last()
        .map_or(head.len(), |(i, _)| i);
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
        && tail != PLURAL
        && !KEPT_WORDS.contains(&word);
    if !slipped {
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

/// Whether a quote typed behind `head` opens.
fn opens(head: &str, quotes: &Quotes) -> bool {
    let head = head.trim_end_matches(['*', '_']);
    let Some(last) = head.chars().next_back() else {
        return true;
    };

    // `Er sagt –"` opens, `Warte—"` closes an interrupted speech.
    if matches!(last, '–' | '—') {
        let before = head.chars().rev().nth(1);
        return before.is_none_or(char::is_whitespace);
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
    if opens(head, quotes) {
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
    if opens(head, quotes) {
        return quotes.open_single.to_string();
    }

    // `O'NEILL` is a name in capitals, maybe a cue being typed: another apostrophe would
    // make it another figure.
    let capitals = line.chars().any(char::is_alphabetic) && !line.chars().any(char::is_lowercase);
    if capitals && visible_last(head).is_some_and(char::is_alphabetic) {
        return '\''.to_string();
    }

    match is_open(head, quotes.open_single, quotes.close_single) {
        true => quotes.close_single.to_string(),
        false => APOSTROPHE.to_string(),
    }
}

/// Whether the line starting at byte `start` keeps what is typed at byte `at`: title page,
/// scene heading, cue, note or boneyard.
fn is_left_alone(text: &str, start: usize, at: usize) -> bool {
    let line = text[start..].split('\n').next().unwrap_or_default();
    let trimmed = line.trim_start();
    let forced = trimmed.starts_with(FORCE_HEADING) && !trimmed.starts_with("..");
    if forced || heading_prefix(trimmed).is_some() || trimmed.starts_with(FORCE_CHARACTER) {
        return true;
    }

    let before = &text[..at];
    let open = |from: &str, to: &str| before.rfind(from) > before.rfind(to);
    if open("[[", "]]") || open("/*", "*/") {
        return true;
    }

    let number = text[..start].matches('\n').count();
    matches!(
        text_kinds(text).get(number),
        Some(TextKind::Title | TextKind::Heading | TextKind::Character)
    )
}
