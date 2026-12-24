//! Autocorrect while typing in the screenplay (K-25).

use super::units::units_at;
use super::{q, qobject};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{AutoRule, Switch};
use serde_json::json;

/// The byte of `text` behind UTF-16 unit `units`; `None` past the end or inside a character.
fn byte_at(text: &str, units: usize) -> Option<usize> {
    let mut seen = 0;

    for (at, c) in text.char_indices() {
        if seen == units {
            return Some(at);
        }
        seen += c.len_utf16();
    }

    (seen == units).then_some(text.len())
}

impl qobject::Controller {
    pub(super) fn script_correct(
        &self,
        text: &QString,
        at: i32,
        typed: &QString,
        since: i32,
    ) -> QString {
        let text = text.to_string();
        let typed = typed.to_string().chars().next();
        let end = usize::try_from(at).ok().and_then(|at| byte_at(&text, at));
        let session = self.rust().session.as_ref();
        let (Some(session), Some(typed), Some(end)) = (session, typed, end) else {
            return QString::default();
        };
        // A start that is no place of the text: nothing before the key counts as typed.
        let since = usize::try_from(since).ok();
        let typed_from = since.and_then(|at| byte_at(&text, at)).unwrap_or(end);
        let language = self.rust().language;
        let Some(done) = session.autocorrect(&text, end, typed, typed_from, language) else {
            return QString::default();
        };

        let from = units_at(&text, text[..done.from].chars().count());

        q(&json!({ "from": from, "put": done.put }).to_string())
    }

    pub(super) fn set_autocorrect(mut self: Pin<&mut Self>, rule: &QString, on: bool) -> bool {
        let Some(rule) = AutoRule::from_name(&rule.to_string()) else {
            return false;
        };
        let Some(s) = self.as_mut().session() else {
            return false;
        };
        let switch = match on {
            true => Switch::On,
            false => Switch::Off,
        };
        let rules = s.project().autocorrect.with(rule, switch);
        s.set_autocorrect(rules);

        self.report(Some(Ok(())))
    }
}

#[cfg(test)]
mod tests {
    use super::byte_at;

    #[test]
    fn units_become_bytes() {
        assert_eq!(byte_at("🎬 a", 3), Some(5));
        assert_eq!(byte_at("ab", 2), Some(2));
        assert_eq!(byte_at("🎬", 1), None);
        assert_eq!(byte_at("ab", 3), None);
    }
}
