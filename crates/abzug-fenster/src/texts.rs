//! The window's own catalogue: German and English JSON, compiled in. The language comes from
//! the system's locale variables; German unless they say English.

const DE: &str = include_str!("../i18n/de.json");
const EN: &str = include_str!("../i18n/en.json");
/// Set in this order; the first one that is not empty decides.
const LOCALE_VARS: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];
const ENGLISH_PREFIX: &str = "en";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Language {
    German,
    English,
}

impl Language {
    /// `locale` as in `LANG` (`en_GB.UTF-8`); German for anything else or nothing.
    pub(crate) fn of_locale(locale: &str) -> Self {
        if locale.starts_with(ENGLISH_PREFIX) {
            return Self::English;
        }

        Self::German
    }

    pub(crate) fn system() -> Self {
        let locale = LOCALE_VARS
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty())
            .unwrap_or_default();

        Self::of_locale(&locale)
    }

    pub(crate) fn json(self) -> &'static str {
        match self {
            Self::German => DE,
            Self::English => EN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    const KEY_AREAS: [&str; 12] = [
        "settings.",
        "app.",
        "card.",
        "target.",
        "template.",
        "project.",
        "run.",
        "result.",
        "stop.",
        "unit.",
        "time.",
        "gap.",
    ];

    fn looks_like_key(text: &str) -> bool {
        KEY_AREAS.iter().any(|area| text.starts_with(area))
            && !text.ends_with('.')
            && text.chars().all(|c| c.is_ascii_lowercase() || c == '.')
    }

    fn keys(json: &str) -> BTreeSet<String> {
        let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(json).unwrap();

        map.keys().cloned().collect()
    }

    #[test]
    fn the_locale_picks_the_language() {
        assert_eq!(Language::of_locale("en_GB.UTF-8"), Language::English);
        assert_eq!(Language::of_locale("de_DE.UTF-8"), Language::German);
        assert_eq!(Language::of_locale("fr_FR"), Language::German);
        assert_eq!(Language::of_locale(""), Language::German);
    }

    #[test]
    fn both_languages_have_the_same_keys() {
        assert_eq!(keys(DE), keys(EN));
    }

    /// Every string in the pages that looks like a key, and the keys Rust names, are in the
    /// catalogue.
    #[test]
    fn every_key_in_use_is_in_the_catalogue() {
        let known = keys(DE);
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
        let mut used = BTreeSet::new();
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let text = fs::read_to_string(entry.path()).unwrap();
            // The odd parts between quotes are the strings.
            for string in text.split('"').skip(1).step_by(2) {
                if looks_like_key(string) {
                    used.insert(string.to_string());
                }
            }
        }
        // Named by the page from the kind of the notice.
        used.extend(["settings.broken".to_string(), "settings.gone".to_string()]);
        for gap in [
            crate::plan::Gap::NoCard,
            crate::plan::Gap::TooFewTargets,
            crate::plan::Gap::MissingTarget,
            crate::plan::Gap::BadTemplate,
            crate::plan::Gap::BadProject,
        ] {
            used.insert(gap.key().to_string());
        }

        let missing: Vec<_> = used.difference(&known).collect();

        assert!(missing.is_empty(), "not in the catalogue: {missing:?}");
        assert!(used.len() > 20);
    }
}
