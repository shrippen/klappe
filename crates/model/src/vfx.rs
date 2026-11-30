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

    /// Whether the shot asks for VFX: an effect, or a need on a point of `list`. A need on a
    /// point the list lacks (a merge took it out) asks for nothing.
    pub fn needs_vfx(&self, list: &[String]) -> bool {
        !self.effect.is_empty() || self.needs.iter().any(|id| list.contains(id))
    }

    /// The needs that are points of `list`, in the order of `needs`.
    pub fn needed_points(&self, list: &[String]) -> Vec<String> {
        self.needs
            .iter()
            .filter(|id| list.contains(id))
            .cloned()
            .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Vec<String> {
        vec!["a".into(), "b".into()]
    }

    fn needing(ids: &[&str]) -> Vfx {
        Vfx {
            needs: ids.iter().map(|id| (*id).into()).collect(),
            ..Vfx::default()
        }
    }

    #[test]
    fn an_effect_needs_vfx_without_points() {
        let vfx = Vfx {
            effect: "Nebel".into(),
            ..Vfx::default()
        };

        assert!(vfx.needs_vfx(&[]));
    }

    #[test]
    fn a_need_on_a_listed_point_needs_vfx() {
        assert!(needing(&["gone", "b"]).needs_vfx(&list()));
    }

    #[test]
    fn a_need_the_list_lacks_needs_nothing() {
        assert!(!needing(&["gone"]).needs_vfx(&list()));
        assert!(!Vfx::default().needs_vfx(&list()));
    }

    #[test]
    fn needed_points_drop_what_the_list_lacks() {
        let vfx = needing(&["b", "gone", "a"]);

        assert_eq!(vfx.needed_points(&list()), vec!["b", "a"]);
        assert!(vfx.needed_points(&[]).is_empty());
    }
}
