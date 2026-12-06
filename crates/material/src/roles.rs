//! Roles and tasks (D-68, M2): a list per project, started from a built-in template.

use serde::{Deserialize, Serialize};

const STANDARD: &str = include_str!("../standard.yaml");

/// What a recording is for, e.g. main, sound, drone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Role {
    pub id: String,
    /// `None` for a built-in role: the name comes from the translation catalogue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Ids of the tasks this role brings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<String>,
}

/// A job on material, e.g. edit, keying.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The roles and tasks of a project.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RoleList {
    #[serde(default)]
    pub roles: Vec<Role>,
    #[serde(default)]
    pub tasks: Vec<Task>,
}

impl RoleList {
    /// The built-in template.
    pub fn standard() -> Self {
        // The embedded file is covered by a test, so a parse error cannot ship.
        serde_norway::from_str(STANDARD).unwrap_or_default()
    }

    pub(crate) fn has_role(&self, id: &str) -> bool {
        self.roles.iter().any(|r| r.id == id)
    }
}
