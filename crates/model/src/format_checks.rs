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

impl FormatChecks {
    /// These checks with the one called `key` (its field's name) switched; `None` for an
    /// unknown key.
    pub fn with(self, key: &str, switch: Switch) -> Option<Self> {
        let mut next = self;
        let field = match key {
            "lowercase_character" => &mut next.lowercase_character,
            "orphan_parenthetical" => &mut next.orphan_parenthetical,
            "double_blank" => &mut next.double_blank,
            "edge_space" => &mut next.edge_space,
            "heading_without_time" => &mut next.heading_without_time,
            _ => return None,
        };
        *field = switch == Switch::On;

        Some(next)
    }
}
