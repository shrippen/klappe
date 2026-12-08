use serde::{Deserialize, Serialize};

/// Which of the format checks (K-23) run for the project; all of them from the start.
/// `[format_checks]` in `projekt.toml`, left out while all are on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FormatChecks {
    /// A cue typed in lower case.
    pub lowercase_character: bool,
    /// A `(…)` line with no cue or dialogue before it.
    pub orphan_parenthetical: bool,
    /// More than one blank line in a row.
    pub double_blank: bool,
    /// Blanks at the edge of a line.
    pub edge_space: bool,
    /// A scene heading without a time of day.
    pub heading_without_time: bool,
}

impl Default for FormatChecks {
    fn default() -> Self {
        Self {
            lowercase_character: true,
            orphan_parenthetical: true,
            double_blank: true,
            edge_space: true,
            heading_without_time: true,
        }
    }
}

/// Whether a check runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    On,
    Off,
}

/// One format check (K-23). The one list of them: the file, the scripts' check, the session's
/// words and the project dialog all read `ALL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatCheck {
    /// A cue typed in lower case, so Fountain reads it and its dialogue as action.
    LowercaseCharacter,
    /// A `(…)` line with no cue or dialogue right before it.
    OrphanParenthetical,
    /// The second of two or more blank lines.
    DoubleBlank,
    /// A blank or tab at the end of a line, or at the start of a line that is no action,
    /// dialogue or centered text.
    EdgeSpace,
    /// A scene heading without a time of day after ` - `.
    HeadingWithoutTime,
}

impl FormatCheck {
    /// Every check, in the order the project dialog offers them.
    pub const ALL: [FormatCheck; 5] = [
        Self::LowercaseCharacter,
        Self::OrphanParenthetical,
        Self::DoubleBlank,
        Self::EdgeSpace,
        Self::HeadingWithoutTime,
    ];

    /// The name in `projekt.toml`, as `edge_space`.
    pub fn name(self) -> &'static str {
        match self {
            Self::LowercaseCharacter => "lowercase_character",
            Self::OrphanParenthetical => "orphan_parenthetical",
            Self::DoubleBlank => "double_blank",
            Self::EdgeSpace => "edge_space",
            Self::HeadingWithoutTime => "heading_without_time",
        }
    }

    /// The name in the catalogue, as `edgeSpace`: `lint.<key>` words a finding,
    /// `project.check.<key>` the tick of the dialog.
    pub fn key(self) -> &'static str {
        match self {
            Self::LowercaseCharacter => "lowercaseCharacter",
            Self::OrphanParenthetical => "orphanParenthetical",
            Self::DoubleBlank => "doubleBlank",
            Self::EdgeSpace => "edgeSpace",
            Self::HeadingWithoutTime => "headingWithoutTime",
        }
    }

    /// The check called `name` in the file; `None` for an unknown name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }
}

impl FormatChecks {
    /// Whether `check` runs.
    pub fn is_on(&self, check: FormatCheck) -> bool {
        match check {
            FormatCheck::LowercaseCharacter => self.lowercase_character,
            FormatCheck::OrphanParenthetical => self.orphan_parenthetical,
            FormatCheck::DoubleBlank => self.double_blank,
            FormatCheck::EdgeSpace => self.edge_space,
            FormatCheck::HeadingWithoutTime => self.heading_without_time,
        }
    }

    /// These checks with `check` switched.
    pub fn with(self, check: FormatCheck, switch: Switch) -> Self {
        let mut next = self;
        let field = match check {
            FormatCheck::LowercaseCharacter => &mut next.lowercase_character,
            FormatCheck::OrphanParenthetical => &mut next.orphan_parenthetical,
            FormatCheck::DoubleBlank => &mut next.double_blank,
            FormatCheck::EdgeSpace => &mut next.edge_space,
            FormatCheck::HeadingWithoutTime => &mut next.heading_without_time,
        };
        *field = switch == Switch::On;

        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_flags(checks: &FormatChecks) -> [bool; 5] {
        [
            checks.lowercase_character,
            checks.orphan_parenthetical,
            checks.double_blank,
            checks.edge_space,
            checks.heading_without_time,
        ]
    }

    #[test]
    fn each_check_switches_on_its_own() {
        for (i, check) in FormatCheck::ALL.into_iter().enumerate() {
            let off = FormatChecks::default().with(check, Switch::Off);
            let mut expected = [true; 5];
            expected[i] = false;

            assert_eq!(on_flags(&off), expected, "{check:?}");
            assert!(!off.is_on(check));
            assert_eq!(off.with(check, Switch::On), FormatChecks::default());
        }
    }

    #[test]
    fn an_unknown_name_is_no_check() {
        assert_eq!(FormatCheck::from_name("nothing"), None);
    }

    #[test]
    fn the_names_in_the_file_are_the_fields() {
        let all_off = FormatCheck::ALL
            .into_iter()
            .fold(FormatChecks::default(), |c, n| c.with(n, Switch::Off));
        let json = serde_json::to_value(all_off).unwrap();

        for check in FormatCheck::ALL {
            assert_eq!(json[check.name()], false, "{check:?}");
            assert_eq!(FormatCheck::from_name(check.name()), Some(check));
        }
        assert_eq!(json.as_object().unwrap().len(), FormatCheck::ALL.len());
    }

    #[test]
    fn the_keys_are_the_names_in_camel_case() {
        for check in FormatCheck::ALL {
            let camel: String = check
                .name()
                .split('_')
                .enumerate()
                .map(|(i, w)| match i {
                    0 => w.to_string(),
                    _ => w[..1].to_uppercase() + &w[1..],
                })
                .collect();

            assert_eq!(check.key(), camel);
        }
    }
}
