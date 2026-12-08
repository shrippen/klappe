//! The number a scene heading is printed with: the one in the text, else its place among the
//! headings of the book, counted from 1. The PDF, the sides and the reports all name a scene
//! this way.

use klappe_script::{is_omitted, Element, Located};

/// A scene heading of the book and its printed number.
pub(crate) struct Printed {
    /// Index of the heading in the parsed book.
    pub element: usize,
    /// The text line the heading starts on.
    pub line: usize,
    pub number: String,
    /// The heading as typed, without the number.
    pub text: String,
    /// Whether the number is in the text.
    pub written: bool,
    /// Whether it is a struck scene's heading.
    pub struck: bool,
}

/// The headings of `located` in book order. A struck scene's heading counts like any other.
pub(crate) fn printed_numbers(located: &[Located]) -> Vec<Printed> {
    let mut out: Vec<Printed> = Vec::new();

    for (element, one) in located.iter().enumerate() {
        let Element::SceneHeading { text, number } = &one.element else {
            continue;
        };

        let place = out.len() + 1;
        out.push(Printed {
            element,
            line: one.lines.first().copied().unwrap_or_default(),
            number: number.clone().unwrap_or_else(|| place.to_string()),
            text: text.clone(),
            written: number.is_some(),
            struck: is_omitted(text),
        });
    }

    out
}
