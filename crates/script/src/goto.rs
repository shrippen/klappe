//! What a "go to" input asks for (K-48): a scene, a page or a minute of the screenplay.
//!
//! ```text
//! "12" "12A"                     ─►  Scene("12") "12A"
//! "S. 30" "s30" "Seite 30" "p 30" ─►  Page(30)
//! "42 min" "42:00" "42:30"       ─►  Minute(2520) 2550  (seconds)
//! ```

use crate::numbering::number_key;

/// Seconds in a minute.
const MINUTE: u32 = 60;

/// The words in front of a page number, as typed: `s`, `s.`, `seite`, `p`, `p.`, `page`.
const PAGE_WORDS: [&str; 6] = ["s", "s.", "seite", "p", "p.", "page"];

/// The words behind a number of minutes.
const MINUTE_WORDS: [&str; 2] = ["min.", "min"];

/// What the input asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    /// The scene with this number, as typed (`12`, `12A`).
    Scene(String),
    /// The page, from 1.
    Page(usize),
    /// The time into the screenplay, in seconds.
    Minute(u32),
}

fn digits(text: &str) -> Option<u32> {
    let numeric = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());

    numeric.then(|| text.parse().ok()).flatten()
}

/// `42:30` as seconds; the seconds have two digits below 60.
fn clock(text: &str) -> Option<u32> {
    let (minutes, seconds) = text.split_once(':')?;
    let seconds = digits(seconds).filter(|s| seconds.len() == 2 && *s < MINUTE)?;

    digits(minutes)?.checked_mul(MINUTE)?.checked_add(seconds)
}

/// A scene number: digits, then letters (`12`, `12a`).
fn is_number(text: &str) -> bool {
    let letters = text.trim_start_matches(|c: char| c.is_ascii_digit());

    letters.len() < text.len() && letters.chars().all(|c| c.is_ascii_alphabetic())
}

/// A page word, with or without a space before the number (`s30`, `S. 30`, `Seite 30`).
fn page_of(typed: &str) -> Option<usize> {
    let split = typed.find(|c: char| c.is_ascii_digit())?;
    let (word, number) = typed.split_at(split);
    let word = word.trim();

    if !PAGE_WORDS.contains(&number_key(word).as_str()) {
        return None;
    }

    digits(number.trim()).and_then(|n| usize::try_from(n).ok())
}

/// A clock time, or a count of minutes before `min`.
fn minute_of(typed: &str) -> Option<u32> {
    if let Some(time) = clock(typed) {
        return Some(time);
    }

    let lower = number_key(typed);
    let count = MINUTE_WORDS
        .iter()
        .find_map(|word| lower.strip_suffix(word))?;

    digits(count.trim())?.checked_mul(MINUTE)
}

/// What `input` asks for; `None` for anything else, also for empty input.
pub fn read_wish(input: &str) -> Option<Wish> {
    let typed = input.trim();

    // "42min" is a time, not scene 42 with a letter.
    if let Some(time) = minute_of(typed) {
        return Some(Wish::Minute(time));
    }
    if is_number(typed) {
        return Some(Wish::Scene(typed.to_owned()));
    }

    page_of(typed).map(Wish::Page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_a_scene() {
        assert_eq!(read_wish("12"), Some(Wish::Scene("12".into())));
        assert_eq!(read_wish(" 12A "), Some(Wish::Scene("12A".into())));
        assert_eq!(read_wish("7b"), Some(Wish::Scene("7b".into())));
    }

    #[test]
    fn a_page_word_makes_a_page() {
        for typed in [
            "S. 30", "s30", "Seite 30", "p 30", "P.30", "page 30", "s. 30",
        ] {
            assert_eq!(read_wish(typed), Some(Wish::Page(30)), "{typed}");
        }
    }

    #[test]
    fn minutes_and_clock_make_a_time() {
        assert_eq!(read_wish("42 min"), Some(Wish::Minute(2520)));
        assert_eq!(read_wish("42min"), Some(Wish::Minute(2520)));
        assert_eq!(read_wish("42 MIN."), Some(Wish::Minute(2520)));
        assert_eq!(read_wish("42:00"), Some(Wish::Minute(2520)));
        assert_eq!(read_wish("42:30"), Some(Wish::Minute(2550)));
        assert_eq!(read_wish("0:05"), Some(Wish::Minute(5)));
    }

    #[test]
    fn anything_else_is_nothing() {
        for typed in [
            "", "  ", "x", "S.", "seite", "min", "12 x", "42:7", "42:75", ":30", "s 3 0",
        ] {
            assert_eq!(read_wish(typed), None, "{typed:?}");
        }
    }
}
