//! The little XML the history needs: writing text, and reading what this program and the
//! reference tool write.

/// Text for an element's content or attribute.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(c),
        }
    }
    out
}

/// The text a character reference or one of the five named entities stands for.
fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix('x') {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

pub(crate) fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        let named = tail
            .find(';')
            .and_then(|end| Some((end, entity(&tail[..end])?)));
        match named {
            Some((end, c)) => {
                out.push(c);
                rest = &tail[end + 1..];
            }
            None => {
                out.push('&');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A character XML 1.0 allows (production `Char`); the C1 controls U+0080..U+009F are in.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')
}

pub(crate) fn is_xml_text(text: &str) -> bool {
    text.chars().all(is_xml_char)
}

/// Every `<tag ...>inner</tag>` in `text` as `(attributes, inner)`. Only what this program
/// and the reference tool write: default namespace, no nesting of a tag in itself.
pub(crate) fn elements<'a>(text: &'a str, tag: &str) -> Vec<(&'a str, &'a str)> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(&open) {
        let after = &rest[at + open.len()..];
        let Some(end) = after.find('>') else {
            break;
        };
        let attrs = &after[..end];
        let named = attrs.is_empty() || attrs.starts_with(|c: char| c.is_ascii_whitespace());
        rest = &after[end + 1..];
        if !named {
            continue;
        }
        let Some(stop) = rest.find(&close) else {
            break;
        };
        found.push((attrs, &rest[..stop]));
        rest = &rest[stop + close.len()..];
    }
    found
}

/// Whether every `<tag ...>` in `text` has its `</tag>`; `elements` passes over one that has not.
pub(crate) fn is_closed(text: &str, tag: &str) -> bool {
    let opened = text
        .split(&format!("<{tag}"))
        .skip(1)
        .filter(|after| after.starts_with(|c: char| c == '>' || c.is_ascii_whitespace()))
        .count();

    opened == elements(text, tag).len() && opened == text.matches(&format!("</{tag}>")).count()
}

/// The value of attribute `name` in the attributes of an opening tag.
pub(crate) fn attribute<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let after = attrs.split_once(&format!("{name}="))?.1;
    let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    after[1..].split(quote).next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_and_unescape_round_trip() {
        let name = "Tom & <Jerry> \"x\" 'y' \u{fc}\r";
        assert_eq!(unescape(&escape(name)), name);
        assert_eq!(escape("a&b<c"), "a&amp;b&lt;c");
        assert_eq!(
            unescape("&#252;&#xFC;&amp;&unknown; &"),
            "\u{fc}\u{fc}&&unknown; &"
        );
    }

    /// The reference tool's first generation: paths, `xxh64` only (no `xxh128`, so no
    /// history), and its `directoryhash` is not mistaken for a file.
    #[test]
    fn reads_the_reference_generation() {
        let text = include_str!("../tests/fixtures/ref-0001.mhl");
        let hashes = elements(text, "hash");
        let paths: Vec<_> = hashes
            .iter()
            .map(|(_, b)| elements(b, "path")[0].1)
            .collect();
        assert_eq!(
            paths,
            [
                "Clips/A002C006_141024_R2EC.mov",
                "Clips/A002C007_141024_R2EC.mov",
                "Sidecar.txt"
            ]
        );
        assert_eq!(
            attribute(elements(text, "hashlist")[0].0, "version"),
            Some("2.0")
        );
    }
}
