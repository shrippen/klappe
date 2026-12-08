//! Text normalisation shared by the comparison code.

/// `ß` has no common capital, so a word written with it still counts as capitals.
pub(crate) const SHARP_S: char = 'ß';

const DASHES: [char; 4] = ['–', '—', '‑', '−'];
const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;

/// `text` with CRLF and a lone CR as LF, the way the parser counts lines. A byte order mark
/// stays. The one rule for line ends in this crate and the session.
pub fn unify_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Lower case, runs of whitespace collapsed, dash variants equal and set off by spaces:
/// `"INT.  Küche – Tag"`, `"int. küche - tag"` and `"INT. KÜCHE—TAG"` are equal.
pub fn normal(text: &str) -> String {
    let mut spaced = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        if c == '-' || DASHES.contains(&c) {
            spaced.push_str(" - ");
            continue;
        }
        spaced.push(c);
    }

    spaced
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a text has no lowercase letter; `ß` is not one.
pub(crate) fn in_capitals(text: &str) -> bool {
    !text.chars().any(|c| c.is_lowercase() && c != SHARP_S)
}

/// FNV-1a over a kind tag and the normalised text; the same on every machine and
/// release, so it can be saved.
pub(crate) fn hash(tag: u8, text: &str) -> u32 {
    let mut hash = FNV_OFFSET;
    for byte in std::iter::once(tag).chain(normal(text).bytes()) {
        hash = (hash ^ u32::from(byte)).wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Distinct lower-case words, sorted; punctuation separates words.
pub(crate) fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut words: Vec<String> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    words.sort();
    words.dedup();
    words
}

#[cfg(test)]
mod tests {
    use super::unify_newlines;

    #[test]
    fn crlf_and_cr_become_lf() {
        assert_eq!(unify_newlines("a\r\nb\rc\nd\r\r\ne"), "a\nb\nc\nd\n\ne");
    }

    #[test]
    fn empty_and_unix_text_stay() {
        assert_eq!(unify_newlines(""), "");
        assert_eq!(unify_newlines("a\n\nb\n"), "a\n\nb\n");
    }

    #[test]
    fn a_byte_order_mark_stays() {
        assert_eq!(unify_newlines("\u{feff}a\r\nb"), "\u{feff}a\nb");
    }
}
