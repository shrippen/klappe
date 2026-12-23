//! `{word}` in a text, filled in: of the head and foot, a version's name, a message.

/// `text` with each `{word}` that `value` knows replaced, in one pass: braces in a value
/// stay as they are (a version `Cut {color}`), as does any other `{word}`.
pub(crate) fn replaced(text: &str, value: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;

    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];

        let word = rest[1..].find(['{', '}']).map(|end| &rest[1..=end]);
        let closed = word.filter(|w| rest[1 + w.len()..].starts_with('}'));
        let Some((word, value)) = closed.and_then(|w| Some((w, value(w)?))) else {
            out.push('{');
            rest = &rest[1..];
            continue;
        };

        out.push_str(&value);
        rest = &rest[word.len() + 2..];
    }
    out.push_str(rest);

    out
}
