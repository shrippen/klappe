//! The working mode of the window (D-01) as far as the plan's drawing depends on it (D-48).

use klappe_stellprobe::{Aids, Cones, Detail, Lengths};

use super::Session;

/// The four working modes, keys 1 to 4. A view setting of the window, not of the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlanMode {
    #[default]
    Build,
    Stage,
    Resolve,
    Draw,
}

impl PlanMode {
    /// The mode `name` names, as QML spells it; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "build" => Some(PlanMode::Build),
            "stage" => Some(PlanMode::Stage),
            "resolve" => Some(PlanMode::Resolve),
            "draw" => Some(PlanMode::Draw),
            _ => None,
        }
    }

    /// What the window draws in this mode: the cones in full only while resolving, the walls'
    /// lengths always while building and otherwise as `asked` (D-48: switchable).
    pub(super) fn detail(self, asked: Lengths) -> Detail {
        let cones = match self {
            PlanMode::Resolve => Cones::Full,
            PlanMode::Build | PlanMode::Stage | PlanMode::Draw => Cones::Outline,
        };

        let lengths = match self {
            PlanMode::Build => Lengths::Shown,
            PlanMode::Stage | PlanMode::Resolve | PlanMode::Draw => asked,
        };

        Detail {
            cones,
            aids: Aids::On,
            lengths,
        }
    }
}

impl Session {
    /// Sets the working mode; the plan's display list follows it, the exports do not.
    pub fn set_mode(&mut self, mode: PlanMode) {
        self.plan_view.set_mode(mode);
    }

    /// Whether the walls show their lengths outside the build mode, which always shows them;
    /// the plan's display list follows it, the exports do not.
    pub fn set_lengths(&mut self, lengths: Lengths) {
        self.plan_view.set_lengths(lengths);
    }
}
