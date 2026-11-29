//! What deleting a shooting location changes (D-56), as the question before it says.

use crate::catalog::Language;

/// A plan that goes with its location: its scene's number and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovedPlan {
    pub scene: String,
    pub plan: String,
}

/// What losing a shooting location does: the scripted locations and scenes that lose it, and
/// the plans drawn on it, which go too.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LocationRemoval {
    pub places: usize,
    pub scenes: usize,
    pub plans: Vec<RemovedPlan>,
}

impl LocationRemoval {
    /// The question before the delete: it names the changes, parts only when not zero.
    /// `Drehort X löschen? 2 Spielorte und 4 Szenen verlieren ihren Drehort. 1 Plan (Szene 8,
    /// Plan A) wird mit gelöscht. Rückgängig mit Strg+Z.`
    pub fn question(&self, language: Language, name: &str) -> String {
        let text = |key: &str| language.text(&format!("remove.location.{key}"));
        let base = language.text("remove.location").replace("{name}", name);
        let mut parts = vec![base];

        if let Some(lose) = self.lose_sentence(language) {
            parts.push(lose);
        }
        if !self.plans.is_empty() {
            let list = self
                .plans
                .iter()
                .map(|p| {
                    text("plan")
                        .replace("{scene}", &p.scene)
                        .replace("{plan}", &p.plan)
                })
                .collect::<Vec<_>>()
                .join("; ");
            let key = if self.plans.len() == 1 {
                "plans.one"
            } else {
                "plans.many"
            };
            parts.push(
                text(key)
                    .replace("{count}", &self.plans.len().to_string())
                    .replace("{list}", &list),
            );
        }
        if parts.len() > 1 {
            parts.push(text("undo"));
        }

        parts.join(" ")
    }

    /// `2 Spielorte und 4 Szenen verlieren ihren Drehort.`; `None` when neither loses it.
    fn lose_sentence(&self, language: Language) -> Option<String> {
        let text = |key: &str| language.text(&format!("remove.location.{key}"));
        let counted = |count: usize, kind: &str| {
            let key = if count == 1 { "one" } else { "many" };

            text(&format!("{kind}.{key}")).replace("{count}", &count.to_string())
        };
        let what = match (self.places, self.scenes) {
            (0, 0) => return None,
            (places, 0) => counted(places, "places"),
            (0, scenes) => counted(scenes, "scenes"),
            (places, scenes) => text("and")
                .replace("{places}", &counted(places, "places"))
                .replace("{scenes}", &counted(scenes, "scenes")),
        };
        // One alone takes its own gender: "1 Spielort verliert seinen", "1 Szene verliert ihren".
        let key = match (self.places, self.scenes) {
            (1, 0) => "lose.place",
            (0, 1) => "lose.scene",
            _ => "lose.many",
        };

        Some(text(key).replace("{what}", &what))
    }
}
