//! Where scenes and characters occur, and what renaming them does to the script (D-08).

use klappe_script::{heading_time, plain_text, Element, Noted};

use super::Session;
use crate::script_refs::{self, ScriptChange};
use crate::views::{CastUse, SceneCard, SceneUse};

impl Session {
    /// The scenes the character plays in, in scene order.
    pub fn character_uses(&self, id: &str) -> Vec<SceneUse> {
        let Some(character) = self.project.character(id) else {
            return Vec::new();
        };

        let numbers = self.printed_numbers();

        self.project
            .scenes
            .iter()
            .zip(self.heading_lines())
            .filter_map(|(scene, line)| {
                let cues = script_refs::cue_count(self.script_text(), line, character);
                let figures = scene
                    .plans
                    .iter()
                    .filter(|p| p.figure(&character.id).is_some())
                    .count();
                if cues == 0 && figures == 0 {
                    return None;
                }

                Some(SceneUse {
                    id: scene.id.clone(),
                    number: numbers.of(scene),
                    heading: scene.heading.clone(),
                    cues,
                    figures,
                })
            })
            .collect()
    }

    /// The card of the scene `id`; `None` without such a scene.
    pub fn scene_card(&self, id: &str) -> Option<SceneCard> {
        let scene = self.project.scene(id)?;
        let line = self.heading_line_of(id);
        let cast = self
            .project
            .characters
            .iter()
            .filter_map(|c| {
                let cues = script_refs::cue_count(self.script_text(), line, c);
                let planned = scene.plans.iter().any(|p| p.figure(&c.id).is_some());
                (cues > 0 || planned).then(|| CastUse {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    color: c.color.name(),
                    cues,
                })
            })
            .collect();

        Some(SceneCard {
            time: time_of(&scene.heading),
            plans: scene.plans.len(),
            shots: scene.plans.iter().map(|p| p.shots.len()).sum(),
            cast,
        })
    }

    /// What the new `number` and `heading` of the scene `id` would change in the script.
    pub fn scene_script_changes(&self, id: &str, number: &str, heading: &str) -> Vec<ScriptChange> {
        let line = self.edit_line_of(id);

        script_refs::scene_changes(&self.project, self.script_text(), line, id, number, heading)
    }

    /// What the new `name` and other names `aliases` (`None`: kept) of the character `id`
    /// would change in the script: the renamed cues, then the cues no character answers to
    /// any more (DB-50).
    pub fn character_script_changes(
        &self,
        id: &str,
        name: &str,
        aliases: Option<&[String]>,
    ) -> Vec<ScriptChange> {
        let text = self.script_text();
        let mut changes = script_refs::character_changes(&self.project, text, id, name);

        let mut after = self.project.clone();
        let Some(character) = after.characters.iter_mut().find(|c| c.id == id) else {
            return changes;
        };
        let old_name = std::mem::replace(&mut character.name, name.trim().to_owned());
        if let Some(aliases) = aliases {
            character.aliases = aliases.iter().map(|a| a.trim().to_owned()).collect();
        }
        changes.extend(script_refs::lost_cues(
            &self.project,
            &after,
            text,
            Some(&old_name),
        ));

        changes
    }

    /// The cues of the script that taking the mark "no character" from `name` leaves unknown
    /// (DB-50): the book asks for them again.
    pub fn not_figure_changes(&self, name: &str) -> Vec<ScriptChange> {
        let mut after = self.project.clone();
        after
            .not_figures
            .retain(|n| !klappe_model::same_character_name(n, name));

        script_refs::lost_cues(&self.project, &after, self.script_text(), None)
    }

    /// The id of the character a cue names.
    pub(super) fn cue_character(&self, element: &Element) -> String {
        self.project
            .characters
            .iter()
            .find(|c| script_refs::calls(element, c))
            .map(|c| c.id.clone())
            .unwrap_or_default()
    }
}

/// The time of day of the heading as printed (no notes, no emphasis marks), read by the script
/// crate like the format check does; empty without one.
pub(super) fn time_of(heading: &str) -> String {
    heading_time(&plain_text(&Noted::heading(heading)))
        .unwrap_or_default()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::time_of;

    #[test]
    fn the_time_follows_the_last_dash() {
        assert_eq!(time_of("INT. SÄNGERSAAL – TAG"), "TAG");
        assert_eq!(time_of("EXT. HOF - NACHT"), "NACHT");
        assert_eq!(time_of("EXT. HOF"), "");
    }

    #[test]
    fn the_script_crate_reads_the_time() {
        assert_eq!(time_of("INT. HAUS — NACHT"), "NACHT");
        assert_eq!(time_of("INT. A – B - NACHT"), "NACHT");
    }

    #[test]
    fn the_time_is_read_as_printed() {
        assert_eq!(time_of("INT. SAAL – *TAG* [[Notiz]]"), "TAG");
    }
}
