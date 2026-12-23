use serde::{Deserialize, Serialize};

use crate::format_checks::Switch;

/// What typing in the screenplay corrects (K-25); everything from the start. `[autocorrect]`
/// in `projekt.toml`, left out while all are on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Autocorrect {
    /// `"` and `'` become the quotes of the project's language.
    pub quotes: bool,
    /// `...` becomes `…`.
    pub ellipsis: bool,
    /// `--` becomes a dash.
    pub dash: bool,
    /// `DIe` becomes `Die`.
    pub capitals: bool,
    /// No double spaces between words.
    pub spaces: bool,
}

impl Default for Autocorrect {
    fn default() -> Self {
        Self {
            quotes: true,
            ellipsis: true,
            dash: true,
            capitals: true,
            spaces: true,
        }
    }
}

/// One rule of the autocorrection (K-25).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoRule {
    Quotes,
    Ellipsis,
    Dash,
    Capitals,
    Spaces,
}

impl AutoRule {
    /// Every rule, in the order the project dialog offers them.
    pub const ALL: [AutoRule; 5] = [
        Self::Quotes,
        Self::Ellipsis,
        Self::Dash,
        Self::Capitals,
        Self::Spaces,
    ];

    /// The name in `projekt.toml`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Quotes => "quotes",
            Self::Ellipsis => "ellipsis",
            Self::Dash => "dash",
            Self::Capitals => "capitals",
            Self::Spaces => "spaces",
        }
    }

    /// The rule called `name` in the file; `None` for an unknown name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.name() == name)
    }
}

impl Autocorrect {
    /// Whether `rule` applies.
    pub fn is_on(&self, rule: AutoRule) -> bool {
        match rule {
            AutoRule::Quotes => self.quotes,
            AutoRule::Ellipsis => self.ellipsis,
            AutoRule::Dash => self.dash,
            AutoRule::Capitals => self.capitals,
            AutoRule::Spaces => self.spaces,
        }
    }

    /// These rules with `rule` switched.
    pub fn with(self, rule: AutoRule, switch: Switch) -> Self {
        let mut next = self;
        let field = match rule {
            AutoRule::Quotes => &mut next.quotes,
            AutoRule::Ellipsis => &mut next.ellipsis,
            AutoRule::Dash => &mut next.dash,
            AutoRule::Capitals => &mut next.capitals,
            AutoRule::Spaces => &mut next.spaces,
        };
        *field = switch == Switch::On;

        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_switches_alone() {
        for rule in AutoRule::ALL {
            let off = Autocorrect::default().with(rule, Switch::Off);

            assert_eq!(AutoRule::from_name(rule.name()), Some(rule));
            for other in AutoRule::ALL {
                assert_eq!(off.is_on(other), other != rule);
            }
            assert_eq!(off.with(rule, Switch::On), Autocorrect::default());
        }
    }
}
