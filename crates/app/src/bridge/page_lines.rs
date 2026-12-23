//! The head and foot of the screenplay PDF in the window (K-38), for `PageLinesForm.qml`.

use super::{q, qobject};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{Language, PageLines, Session};
use serde_json::json;

/// The six texts and `first_page` as the project has them, and the placeholders there are, in
/// `language`'s words.
pub(super) fn lines_json(lines: &PageLines, language: Language) -> String {
    let placeholders = Session::page_placeholders(language);
    let mut view = serde_json::to_value(lines).unwrap_or_default();
    view["placeholders"] = json!(placeholders);

    view.to_string()
}

impl qobject::Controller {
    pub(super) fn page_lines_json(mut self: Pin<&mut Self>) -> QString {
        let language = self.rust().language;
        let Some(s) = self.as_mut().session() else {
            return q(&lines_json(&PageLines::default(), language));
        };

        q(&lines_json(&s.page_lines(language), language))
    }

    pub(super) fn set_page_lines(mut self: Pin<&mut Self>, lines: &QString) -> bool {
        let language = self.rust().language;
        let Ok(lines) = serde_json::from_str::<PageLines>(&lines.to_string()) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };
        s.set_page_lines(language, lines);

        self.report(Some(Ok(())))
    }
}
