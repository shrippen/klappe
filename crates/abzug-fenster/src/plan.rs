//! What the user has put together on the page, and whether it can start.

use klappe_abzug::{ProxyPlace, Template};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// What a project folder holds; `abzug` refuses one without it.
const PROJECT_FILE: &str = "projekt.toml";
/// Stands for what the card's files will be called, in the example path.
const ELLIPSIS: &str = "…";
/// The card's name in the example while none is chosen.
const EXAMPLE_CARD: &str = "A001";
const SEPARATORS: [char; 2] = ['/', '\\'];

/// Why a template is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TemplateFault {
    Empty,
    /// Unclosed or unknown `{…}`.
    Syntax,
    /// A `..` part.
    Climbs,
    /// Starts at a root, such as `/x` or `C:`.
    Absolute,
}

/// The first thing that keeps the run from starting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gap {
    NoCard,
    TooFewTargets,
    MissingTarget,
    BadTemplate,
    BadProject,
}

impl Gap {
    /// The catalogue key of its text.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::NoCard => "gap.card",
            Self::TooFewTargets => "gap.targets",
            Self::MissingTarget => "gap.missing",
            Self::BadTemplate => "gap.template",
            Self::BadProject => "gap.project",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Plan {
    pub card: Option<PathBuf>,
    pub card_name: String,
    pub targets: Vec<PathBuf>,
    pub template: String,
    pub proxies: ProxyPlace,
    pub project: Option<PathBuf>,
}

impl Plan {
    /// The first gap, `None` when the run can start.
    pub(crate) fn gap(&self) -> Option<Gap> {
        if !self.card.as_deref().is_some_and(Path::is_dir) {
            return Some(Gap::NoCard);
        }
        if self.targets.len() < 2 {
            return Some(Gap::TooFewTargets);
        }
        if self.targets.iter().any(|t| !t.is_dir()) {
            return Some(Gap::MissingTarget);
        }
        if template_fault(&self.template).is_some() {
            return Some(Gap::BadTemplate);
        }
        if self.project.as_deref().is_some_and(|p| !is_project(p)) {
            return Some(Gap::BadProject);
        }

        None
    }
}

/// Whether `folder` is a Klappe project.
pub(crate) fn is_project(folder: &Path) -> bool {
    folder.join(PROJECT_FILE).is_file()
}

/// Why `text` is no template; `None` when the run takes it. The parser knows the
/// placeholders, the rest repeats what a render refuses so it shows before the run.
pub(crate) fn template_fault(text: &str) -> Option<TemplateFault> {
    if text.trim().is_empty() {
        return Some(TemplateFault::Empty);
    }
    if Template::parse(text).is_err() {
        return Some(TemplateFault::Syntax);
    }
    let drive = text.as_bytes().get(1) == Some(&b':')
        && text.as_bytes().first().is_some_and(u8::is_ascii_alphabetic);
    if text.starts_with(SEPARATORS) || drive {
        return Some(TemplateFault::Absolute);
    }
    if text.split(SEPARATORS).any(|part| part == "..") {
        return Some(TemplateFault::Climbs);
    }

    None
}

/// Where a file would land below a target: `2026-12-06/A001/…`. `day` is `YYYY-MM-DD`.
/// The file's own folders and name are shown as `…`.
pub(crate) fn example(template: &str, card: &str, day: &str) -> String {
    let card = if card.is_empty() { EXAMPLE_CARD } else { card };
    let mut shown = template
        .replace("{datum}", day)
        .replace("{karte}", card)
        .replace("{pfad}", ELLIPSIS)
        .replace("{datei}", ELLIPSIS);

    // The name always ends the path, also when the template does not say so.
    let ends_in_name = template.contains("{datei}") || template.ends_with("{pfad}");
    if !ends_in_name {
        if !shown.ends_with(SEPARATORS) {
            shown.push('/');
        }
        shown.push_str(ELLIPSIS);
    }

    shown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::scratch;
    use std::fs;

    const DAY: &str = "2026-12-06";

    #[test]
    fn the_example_shows_where_a_file_lands() {
        assert_eq!(
            example("{datum}/{karte}/{pfad}", "A001", DAY),
            "2026-12-06/A001/…"
        );
        assert_eq!(example("{karte}/{datei}", "B002", DAY), "B002/…");
        assert_eq!(example("{datum}", "", DAY), "2026-12-06/…");
        assert_eq!(example("Dreh/", "A001", DAY), "Dreh/…");
    }

    #[test]
    fn faults_are_named() {
        assert_eq!(template_fault("{datum}/{karte}/{pfad}"), None);
        assert_eq!(template_fault("  "), Some(TemplateFault::Empty));
        assert_eq!(template_fault("{nope}/{pfad}"), Some(TemplateFault::Syntax));
        assert_eq!(template_fault("{karte"), Some(TemplateFault::Syntax));
        assert_eq!(template_fault("../{pfad}"), Some(TemplateFault::Climbs));
        assert_eq!(template_fault("/x/{pfad}"), Some(TemplateFault::Absolute));
        assert_eq!(template_fault("C:/{pfad}"), Some(TemplateFault::Absolute));
    }

    fn plan_in(root: &Path) -> Plan {
        let dir = |name: &str| {
            let path = root.join(name);
            fs::create_dir_all(&path).unwrap();
            path
        };

        Plan {
            card: Some(dir("A001")),
            card_name: "A001".into(),
            targets: vec![dir("ssd1"), dir("ssd2")],
            template: "{datum}/{karte}/{pfad}".into(),
            proxies: ProxyPlace::Beside,
            project: None,
        }
    }

    #[test]
    fn a_complete_plan_has_no_gap() {
        let root = scratch("plan-ready");

        assert_eq!(plan_in(&root).gap(), None);
    }

    #[test]
    fn the_first_gap_is_named() {
        let root = scratch("plan-gaps");
        let ready = plan_in(&root);

        let mut plan = ready.clone();
        plan.card = None;
        assert_eq!(plan.gap(), Some(Gap::NoCard));

        let mut plan = ready.clone();
        plan.targets.truncate(1);
        assert_eq!(plan.gap(), Some(Gap::TooFewTargets));

        let mut plan = ready.clone();
        plan.targets.push(root.join("gone"));
        assert_eq!(plan.gap(), Some(Gap::MissingTarget));

        let mut plan = ready.clone();
        plan.template = "{x}".into();
        assert_eq!(plan.gap(), Some(Gap::BadTemplate));

        let mut plan = ready.clone();
        plan.project = Some(root.join("A001"));
        assert_eq!(plan.gap(), Some(Gap::BadProject));

        fs::write(root.join("A001/projekt.toml"), "").unwrap();
        assert_eq!(plan.gap(), None);
    }
}
