//! What a "go to" input asks for (K-48): a scene, a page or a minute of the screenplay.
//!
//! ```text
//! "12" "12A"                     ─►  Scene("12") "12A"
//! "Szene 12" ─► Scene("12")
//! "S. 30" "s30" "Seite 30" "p 30" ─►  Page("30"), "S. 2A" ─► Page("2A")
//! "42 min" "Minute 42" "42:00" "42:30"  ─►  Minute(2520) 2550  (seconds)
//! ```

use crate::numbering::number_key;

/// Seconds in a minute.
const MINUTE: u32 = 60;

/// The words in front of a page number, as typed: `s`, `s.`, `seite`, `p`, `p.`, `page`.
const PAGE_WORDS: [&str; 6] = ["s", "s.", "seite", "p", "p.", "page"];

/// The words behind a number of minutes (`42 min`) or in front of it (`Minute 42`).
const MINUTE_WORDS: [&str; 3] = ["minute", "min.", "min"];

/// The words in front of a scene number.
const SCENE_WORDS: [&str; 2] = ["szene", "scene"];

/// What the input asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    /// The scene with this number, as typed (`12`, `12A`).
    Scene(String),
    /// The page as printed: `30`, or `2A` once the pages are locked.
    Page(String),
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

/// The number behind a word, with or without a space (`s30`, `S. 30`, `Seite 30`): the word
/// and the number.
fn split_word(typed: &str) -> Option<(String, &str)> {
    let split = typed.find(|c: char| c.is_ascii_digit())?;
    let (word, number) = typed.split_at(split);

    Some((number_key(word.trim()), number.trim()))
}

/// A page word and a page number as printed (`s30`, `S. 2A`).
fn page_of(typed: &str) -> Option<String> {
    let (word, number) = split_word(typed)?;

    (PAGE_WORDS.contains(&word.as_str()) && is_number(number)).then(|| number.to_owned())
}

/// A scene word and a scene number (`Szene 12`).
fn scene_of(typed: &str) -> Option<String> {
    let (word, number) = split_word(typed)?;

    (SCENE_WORDS.contains(&word.as_str()) && is_number(number)).then(|| number.to_owned())
}

/// A clock time, a count of minutes before `min`, or one behind `Minute` or `min`.
fn minute_of(typed: &str) -> Option<u32> {
    if let Some(time) = clock(typed) {
        return Some(time);
    }

    let lower = number_key(typed);
    let behind = MINUTE_WORDS
        .iter()
        .find_map(|word| lower.strip_suffix(word));
    if let Some(count) = behind {
        return digits(count.trim())?.checked_mul(MINUTE);
    }

    let (word, number) = split_word(typed)?;
    if !MINUTE_WORDS.contains(&word.as_str()) {
        return None;
    }

    clock(number).or_else(|| digits(number)?.checked_mul(MINUTE))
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
    if let Some(number) = scene_of(typed) {
        return Some(Wish::Scene(number));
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
            assert_eq!(read_wish(typed), Some(Wish::Page("30".into())), "{typed}");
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

    #[test]
    fn a_page_number_may_have_letters() {
        assert!(read_wish("S. 2A").is_some());
        assert!(read_wish("s2a").is_some());
        assert!(read_wish("Seite 12B").is_some());
    }

    #[test]
    fn a_word_before_the_number_names_the_kind() {
        for typed in ["Szene 12", "scene 12", "Scene 12A"] {
            assert!(matches!(read_wish(typed), Some(Wish::Scene(_))), "{typed}");
        }
        assert_eq!(read_wish("scene 12a"), Some(Wish::Scene("12a".into())));
        for typed in ["Minute 42", "minute 42", "min 42", "min. 42"] {
            assert_eq!(read_wish(typed), Some(Wish::Minute(2520)), "{typed}");
        }
        assert_eq!(read_wish("Minute 42:30"), Some(Wish::Minute(2550)));
    }
}
