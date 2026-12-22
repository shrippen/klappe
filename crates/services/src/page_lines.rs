//! The running head and foot of the screenplay PDF (K-38): its placeholders, worded for a
//! surface and back, and filled in for each page.
//!
//! ```text
//! projekt.toml  {page}   ◄─►  surface (German)  {seite}
//!      └─► filled in per page  3A
//! ```

use klappe_export::PageLine;
use klappe_model::PageLines;

use crate::catalog::Language;

/// What a head or foot can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placeholder {
    Title,
    Version,
    Date,
    Page,
    Pages,
    Scene,
}

impl Placeholder {
    pub(crate) const ALL: [Placeholder; 6] = [
        Placeholder::Title,
        Placeholder::Version,
        Placeholder::Date,
        Placeholder::Page,
        Placeholder::Pages,
        Placeholder::Scene,
    ];

    /// The word between the braces in the file; also the end of the key `pageLines.<name>`.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Placeholder::Title => "title",
            Placeholder::Version => "version",
            Placeholder::Date => "date",
            Placeholder::Page => "page",
            Placeholder::Pages => "pages",
            Placeholder::Scene => "scene",
        }
    }

    /// The word between the braces as `language` shows it: `seite`.
    pub(crate) fn word(self, language: Language) -> String {
        language.text(&format!("pageLines.{}", self.name()))
    }

    fn of_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// `text` with each `{word}` that `value` knows replaced, in one pass; any other stays as it is.
fn replaced(text: &str, value: impl Fn(&str) -> Option<String>) -> String {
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

/// The lines with the placeholders in `language`'s words.
pub(crate) fn shown(language: Language, lines: &PageLines) -> PageLines {
    let mut lines = lines.clone();
    for field in lines.fields_mut() {
        *field = replaced(field, |word| {
            Placeholder::of_name(word).map(|p| format!("{{{}}}", p.word(language)))
        });
    }

    lines
}

/// The lines as the file keeps them, from the words `language` shows.
pub(crate) fn stored(language: Language, mut lines: PageLines) -> PageLines {
    for field in lines.fields_mut() {
        *field = replaced(field, |word| {
            Placeholder::ALL
                .into_iter()
                .find(|p| p.word(language) == word)
                .map(|p| format!("{{{}}}", p.name()))
        });
    }

    lines
}

/// What the head and foot of every page of one print have in common.
pub(crate) struct Running<'a> {
    pub(crate) lines: &'a PageLines,
    /// The title page's title, else the project's.
    pub(crate) title: String,
    /// The last locked version, else the title page's draft date.
    pub(crate) version: String,
    /// The day of the print.
    pub(crate) date: String,
    /// The pages of the whole book, also where a part is printed.
    pub(crate) pages: usize,
}

/// What differs from page to page.
pub(crate) struct OnPage<'a> {
    /// Its place in the book, from 1.
    pub(crate) number: usize,
    /// What it is called: `3`, `3A`.
    pub(crate) label: &'a str,
    /// The number of the scene at its top; empty before the first.
    pub(crate) scene: &'a str,
}

impl Running<'_> {
    /// The head and foot of `page`; none on the first unless asked for.
    pub(crate) fn on(&self, page: &OnPage) -> (PageLine, PageLine) {
        if page.number == 1 && !self.lines.first_page {
            return (PageLine::default(), PageLine::default());
        }

        let fill = |text: &String| {
            replaced(text, |word| {
                Placeholder::of_name(word).map(|p| self.value(p, page))
            })
        };
        let line = |[left, center, right]: [&String; 3]| PageLine {
            left: fill(left),
            center: fill(center),
            right: fill(right),
        };
        let lines = self.lines;

        (
            line([&lines.top_left, &lines.top_center, &lines.top_right]),
            line([
                &lines.bottom_left,
                &lines.bottom_center,
                &lines.bottom_right,
            ]),
        )
    }

    fn value(&self, placeholder: Placeholder, page: &OnPage) -> String {
        match placeholder {
            Placeholder::Title => self.title.clone(),
            Placeholder::Version => self.version.clone(),
            Placeholder::Date => self.date.clone(),
            Placeholder::Page => page.label.to_owned(),
            Placeholder::Pages => self.pages.to_string(),
            Placeholder::Scene => page.scene.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top_left(text: &str) -> PageLines {
        PageLines {
            top_left: text.into(),
            ..PageLines::default()
        }
    }

    #[test]
    fn placeholders_are_worded_and_kept_in_both_directions() {
        let file = top_left("{title} {page}/{pages} {scene} {version} {date}");
        let german = "{titel} {seite}/{seiten} {szene} {fassung} {datum}";

        assert_eq!(shown(Language::German, &file).top_left, german);
        assert_eq!(stored(Language::German, top_left(german)), file);
        assert_eq!(stored(Language::English, file.clone()), file);
    }

    #[test]
    fn unknown_braces_stay_as_text() {
        for text in ["{x}", "{", "}{", "{{page", "a {page } b", "{ü}"] {
            let lines = top_left(text);

            assert_eq!(shown(Language::German, &lines).top_left, text);
            assert_eq!(stored(Language::German, lines).top_left, text);
        }
        let inner = shown(Language::German, &top_left("{{page}}"));
        assert_eq!(inner.top_left, "{{seite}}");
    }
}
