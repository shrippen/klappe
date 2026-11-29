use serde::{Deserialize, Serialize};

/// What a shot needs of the VFX checklist (LH-124).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vfx {
    /// What the effect is; empty for none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub effect: String,
    /// Ids of the checklist points the shot needs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// Ids of the needed points that are done; never a point that is not needed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done: Vec<String>,
}

impl Vfx {
    /// A shot without VFX writes nothing.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Whether the shot asks for VFX: an effect or a needed point. Printed on the VFX sheet and
    /// tagged on the plan (LH-126, LH-127).
    pub fn is_set(&self) -> bool {
        !self.effect.is_empty() || !self.needs.is_empty()
    }
}

/// One point of the project's VFX checklist (LH-125).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VfxPoint {
    /// Stable id, e.g. `clean-plate`; the name may change, the id does not.
    pub id: String,
    /// The name the project gave it. `None` is a standard point under its name in the
    /// catalogue, so it follows the language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
