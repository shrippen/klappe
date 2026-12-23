//! What a casting reads about a role (K-60), kept with its character in `figuren.toml`. Every
//! field is optional and an empty one is not written.

use serde::{Deserialize, Serialize};

/// A playing age is 0 (a baby) to 120 years.
pub const MAX_PLAYING_AGE: u32 = 120;

/// How big a part is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoleSize {
    Lead,
    Supporting,
    Minor,
    Extra,
}

impl RoleSize {
    pub const ALL: [RoleSize; 4] = [Self::Lead, Self::Supporting, Self::Minor, Self::Extra];

    /// The name the file format uses, e.g. `lead`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Lead => "lead",
            Self::Supporting => "supporting",
            Self::Minor => "minor",
            Self::Extra => "extra",
        }
    }

    /// The size `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// The gender of the character; not stated is no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Gender {
    Female,
    Male,
    Diverse,
}

impl Gender {
    pub const ALL: [Gender; 3] = [Self::Female, Self::Male, Self::Diverse];

    /// The name the file format uses, e.g. `female`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Female => "female",
            Self::Male => "male",
            Self::Diverse => "diverse",
        }
    }

    /// The gender `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.name() == name)
    }
}

/// The profile of a role.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoleProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_size: Option<RoleSize>,
    /// The playing age in years, from and to; either may stand alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_from: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_to: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<Gender>,
    /// One sentence, one line.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub summary: String,
    /// The long description; may have several lines.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The role's one photo, a JPEG of `fotos/`, e.g. `fotos/<hash>.jpg`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// Only heard, never seen: no call times and no costume (N-53).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub off_only: bool,
    /// A child's part: its shooting times are limited (N-53).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub minor: bool,
}

impl RoleProfile {
    /// Whether nothing is filled in.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Whether the playing ages are usable: none over `MAX_PLAYING_AGE`, from not after to.
    pub fn has_usable_ages(&self) -> bool {
        let in_range = [self.age_from, self.age_to]
            .into_iter()
            .flatten()
            .all(|age| age <= MAX_PLAYING_AGE);
        let ordered = self
            .age_from
            .zip(self.age_to)
            .is_none_or(|(from, to)| from <= to);

        in_range && ordered
    }
}
