//! Taking a suggestion: the slate on the clapper becomes the project's ids.

use klappe_material::{suggest, Catalog, ClockOffsets, Proposal, Recording, RoleList, Suggestion};
use klappe_model::Project;

use super::MaterialProblem;
use crate::error::ServiceError;

/// A slate's shot number is the scene's, a dot and the shot's own: `4.4`.
const SHOT_NUMBER_SEP: char = '.';

/// The scenes of a project with their shots, as far as a slate needs them.
#[derive(Debug)]
pub(super) struct Slates(Vec<SceneKeys>);

#[derive(Debug)]
struct SceneKeys {
    id: String,
    number: String,
    /// `(id, number)` of every shot of every plan of the scene.
    shots: Vec<(String, String)>,
}

impl Slates {
    pub(super) fn of(project: &Project) -> Self {
        let scenes = project.scenes.iter().map(|scene| SceneKeys {
            id: scene.id.clone(),
            number: scene.number.clone(),
            shots: scene
                .plans
                .iter()
                .flat_map(|plan| &plan.shots)
                .map(|shot| (shot.id.clone(), shot.number.clone()))
                .collect(),
        });

        Slates(scenes.collect())
    }

    /// The ids of scene number `scene` and of its shot numbered `shot` (`4`, `4` is shot
    /// `4.4`): the shot's number ends in a dot and the slate's shot.
    fn resolve(&self, scene: &str, shot: &str) -> Result<(String, String), ServiceError> {
        let not_found = || MaterialProblem::SlateNotFound {
            scene: scene.to_string(),
            shot: shot.to_string(),
        };
        let keys = self
            .0
            .iter()
            .find(|s| s.number.eq_ignore_ascii_case(scene))
            .ok_or_else(not_found)?;
        let (shot_id, _) = keys
            .shots
            .iter()
            .find(|(_, number)| {
                let own = number.rsplit_once(SHOT_NUMBER_SEP).map(|(_, own)| own);
                own.is_some_and(|own| own.eq_ignore_ascii_case(shot))
            })
            .ok_or_else(not_found)?;

        Ok((keys.id.clone(), shot_id.clone()))
    }

    /// Refuses an id of a scene or shot the project does not have.
    pub(super) fn check(
        &self,
        scene: Option<&str>,
        shot: Option<&str>,
    ) -> Result<(), ServiceError> {
        let found = match scene {
            Some(scene) => Some(
                self.0
                    .iter()
                    .find(|s| s.id == scene)
                    .ok_or_else(|| ServiceError::NoScene(scene.to_string()))?,
            ),
            None => None,
        };
        let Some(shot) = shot else {
            return Ok(());
        };

        // A shot belongs to one scene: it is refused without that scene or with another.
        let in_scene = found.is_some_and(|s| s.shots.iter().any(|(id, _)| id == shot));
        if !in_scene {
            return Err(ServiceError::NoShot(shot.to_string()));
        }

        Ok(())
    }
}

pub(super) fn recording_mut<'a>(
    catalog: &'a mut Catalog,
    id: &str,
) -> Result<&'a mut Recording, ServiceError> {
    catalog
        .recordings
        .iter_mut()
        .find(|r| r.id == id)
        .ok_or_else(|| klappe_material::MaterialError::NoRecording(id.to_string()).into())
}

/// Applies the current suggestion `key` of `recording`; the catalogue is unchanged on error.
pub(super) fn accept(
    catalog: &mut Catalog,
    roles: &RoleList,
    slates: &Slates,
    recording: &str,
    key: &str,
) -> Result<(), ServiceError> {
    let found: Suggestion = suggest(catalog, roles, &ClockOffsets::new())
        .into_iter()
        .find(|s| s.recording == recording && s.key == key)
        .ok_or_else(|| MaterialProblem::NoSuggestion(key.to_string()))?;

    match &found.proposal {
        Proposal::Role(_) => klappe_material::accept(catalog, &found)?,
        Proposal::Slate { scene, shot, take } => {
            let (scene_id, shot_id) = slates.resolve(scene, shot)?;
            let target = recording_mut(catalog, recording)?;
            target.assigned.scene = Some(scene_id);
            target.assigned.shot = Some(shot_id);
            target.assigned.take = Some(*take);
        }
        Proposal::WitnessOf(main) => {
            recording_mut(catalog, recording)?.witness_of = Some(main.clone());
        }
    }

    Ok(())
}
