//! Location and time of day of a scene heading, read from the heading without its notes.

use std::borrow::Cow;
use std::ops::Range;

use crate::inline::{printed_chars, Seen};
use crate::parse::{heading_prefix, FORCE_HEADING, NOTE_CLOSE, NOTE_OPEN};

pub(crate) const SEPARATORS: [&str; 3] = [" - ", " – ", " — "];

/// The time of day of a heading (`TAG` of `INT. SAAL - TAG`); `None` without one.
pub fn heading_time(text: &str) -> Option<Cow<'_, str>> {
    split_heading(text).1.filter(|time| !time.is_empty())
}

/// The location of a scene heading without prefix (`INT.`, `INNEN`), time of day (`TAG`),
/// scene number and notes: `INT. SÄNGERSAAL – TAG #12#` has the location `SÄNGERSAAL`.
pub fn heading_place(heading: &str) -> Cow<'_, str> {
    split_heading(heading).0
}

/// `heading` with `name` as its location; all else stays, and notes that stood inside the
/// old name follow the new one. `None` without a location.
pub fn with_heading_place(heading: &str, name: &str) -> Option<String> {
    let span = place_span(heading)?;
    let mut inside = String::new();
    let mut rest = &heading[span.clone()];
    while let Some(open) = rest.find(NOTE_OPEN) {
        let Some(close) = rest[open..].find(NOTE_CLOSE) else {
            break;
        };
        let end = open + close + NOTE_CLOSE.len();
        inside.push(' ');
        inside.push_str(&rest[open..end]);
        rest = &rest[end..];
    }

    let (before, after) = (&heading[..span.start], &heading[span.end..]);

    Some(format!("{before}{name}{inside}{after}"))
}

/// A heading's text cut into location and time of day, without its prefix. With a note in
/// it, the text a reader sees is cut, and the parts are copies.
pub(crate) fn split_heading(text: &str) -> (Cow<'_, str>, Option<Cow<'_, str>>) {
    if !text.contains(NOTE_OPEN) {
        let (place, time) = cut(text);
        return (place.into(), time.map(Into::into));
    }

    let bare: String = printed_chars(text)
        .unwrap_or_default()
        .iter()
        .map(|c| c.ch)
        .collect();
    let (mut place, time) = cut(&bare);
    // The time of day was a note: `SAAL -` is left.
    if time.is_none() {
        place = SEPARATORS
            .iter()
            .find_map(|s| place.strip_suffix(s.trim_end()))
            .unwrap_or(place);
    }

    (
        Cow::Owned(place.to_owned()),
        time.map(|t| Cow::Owned(t.to_owned())),
    )
}

/// Where the location stands in the typed `heading`, in bytes.
fn place_span(heading: &str) -> Option<Range<usize>> {
    let place = heading_place(heading);
    if place.is_empty() {
        return None;
    }
    if let Cow::Borrowed(place) = place {
        // A slice of `heading`.
        let at = place.as_ptr() as usize - heading.as_ptr() as usize;
        return Some(at..at + place.len());
    }

    let chars: Vec<Seen> = printed_chars(heading)?;
    let bare: String = chars.iter().map(|c| c.ch).collect();
    let (cut, _) = cut(&bare);
    let first = bare[..cut.as_ptr() as usize - bare.as_ptr() as usize]
        .chars()
        .count();
    let last = chars.get(first + place.chars().count() - 1)?;

    Some(chars.get(first)?.at..last.at + last.ch.len_utf8())
}

fn cut(text: &str) -> (&str, Option<&str>) {
    // The prefix is found in lower case, whose bytes differ from the text's (`ẞ` is `ß`): cut
    // the same number of chars from the original.
    let prefix = heading_prefix(text).map_or(0, |p| p.chars().count());
    let rest = text
        .char_indices()
        .nth(prefix)
        .map_or("", |(at, _)| &text[at..]);
    let rest = rest
        .strip_prefix(FORCE_HEADING)
        .unwrap_or(rest)
        .trim_start();

    let cut = SEPARATORS
        .iter()
        .filter_map(|s| rest.rfind(s).map(|at| (at, s.len())))
        .max_by_key(|(at, _)| *at);
    match cut {
        Some((at, len)) => (rest[..at].trim(), Some(rest[at + len..].trim())),
        None => (rest.trim(), None),
    }
}
