//! What the standard fonts of a PDF can print: WinAnsi (Windows-1252). A Latin letter it
//! lacks prints as its base letter, and no text gets longer, as the columns count characters.
//!
//! ```text
//! "Łukasz"            ─► "Lukasz"
//! "S + ¸" "ahin ruft" ─► "Sahin  ruft"   (the word closes up, the next keeps its column)
//! "Иван"              ─► "????"          (no Latin letter: see `pdf_prints`)
//! ```

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// The 0x80-0x9F block, where WinAnsi differs from Latin-1.
const SPECIAL: [(char, u8); 27] = [
    ('€', 0x80),
    ('‚', 0x82),
    ('ƒ', 0x83),
    ('„', 0x84),
    ('…', 0x85),
    ('†', 0x86),
    ('‡', 0x87),
    ('ˆ', 0x88),
    ('‰', 0x89),
    ('Š', 0x8A),
    ('‹', 0x8B),
    ('Œ', 0x8C),
    ('Ž', 0x8E),
    ('‘', 0x91),
    ('’', 0x92),
    ('“', 0x93),
    ('”', 0x94),
    ('•', 0x95),
    ('–', 0x96),
    ('—', 0x97),
    ('˜', 0x98),
    ('™', 0x99),
    ('š', 0x9A),
    ('›', 0x9B),
    ('œ', 0x9C),
    ('ž', 0x9E),
    ('Ÿ', 0x9F),
];

/// Latin letters Unicode does not take apart into a letter and a mark, and typeset hyphens.
const BASE_LETTERS: [(char, char); 29] = [
    ('Ł', 'L'),
    ('ł', 'l'),
    ('Đ', 'D'),
    ('đ', 'd'),
    ('Ħ', 'H'),
    ('ħ', 'h'),
    ('Ŧ', 'T'),
    ('ŧ', 't'),
    ('Ŋ', 'N'),
    ('ŋ', 'n'),
    ('Ŀ', 'L'),
    ('ŀ', 'l'),
    ('ı', 'i'),
    ('ĸ', 'k'),
    ('ſ', 's'),
    ('ẞ', 'ß'),
    ('Ə', 'E'),
    ('ə', 'e'),
    ('Ĳ', 'I'),
    ('ĳ', 'i'),
    ('Ǆ', 'D'),
    ('ǅ', 'D'),
    ('ǆ', 'd'),
    ('Ǉ', 'L'),
    ('ǉ', 'l'),
    ('Ǌ', 'N'),
    ('ǌ', 'n'),
    ('\u{2010}', '-'),
    ('\u{2011}', '-'),
];

/// The WinAnsi byte of a char, if it has one.
pub(crate) fn byte(c: char) -> Option<u8> {
    if let Some((_, b)) = SPECIAL.iter().find(|(ch, _)| *ch == c) {
        return Some(*b);
    }

    match u32::from(c) {
        n @ (0x20..=0x7E | 0xA0..=0xFF) => Some(n as u8),
        _ => None,
    }
}

/// `text` as the PDF prints it; a character without any Latin form stays.
pub(crate) fn printed(text: &str) -> String {
    text.split(' ')
        .map(printed_word)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a PDF prints `text` without a `?` in its place.
pub fn pdf_prints(text: &str) -> bool {
    printed(text)
        .chars()
        .all(|c| c.is_whitespace() || byte(c).is_some())
}

/// Letters and marks typed apart are joined, a mark left over is dropped; blanks at the end
/// of the word make up for them.
fn printed_word(word: &str) -> String {
    let mut out: String = word
        .nfc()
        .filter(|c| !is_combining_mark(*c))
        .map(latin)
        .collect();
    let lost = word.chars().count().saturating_sub(out.chars().count());
    out.extend(std::iter::repeat_n(' ', lost));

    out
}

/// `c` itself if WinAnsi has it, else its base letter if it is a Latin one.
fn latin(c: char) -> char {
    if byte(c).is_some() {
        return c;
    }

    let mut parts = std::iter::once(c).nfd();
    let base = parts.next().filter(|b| byte(*b).is_some());
    if let Some(base) = base.filter(|_| parts.all(is_combining_mark)) {
        return base;
    }

    BASE_LETTERS
        .iter()
        .find(|(from, _)| *from == c)
        .map_or(c, |(_, to)| *to)
}
