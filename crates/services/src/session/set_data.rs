//! The data from the set of the open project (E-19 to E-23).

use super::Session;
use crate::error::ServiceError;
use crate::set_data::{SetData, SetProblem};
use crate::vfx::Ticked;

impl Session {
    /// The data from the set of this project, with the machine's config folder (its device
    /// id lives there). Not part of the project: no undo, no `save`; what Klappe sets for the
    /// phones is written at once (E-21).
    pub fn set_data(&self) -> Result<SetData, ServiceError> {
        let config = klappe_store::config_dir()?;

        Ok(SetData::new(&self.dir, &config, &self.project))
    }

    /// Ticks the checklist point `point` of shot `id` done because the set data says so
    /// (`SetView::suggestions`, E-20): one undoable edit of the plan, in whichever plan the
    /// shot is. Refused when the set data does not say it, or the plan does not need it.
    pub fn take_set_done(&mut self, id: &str, point: &str) -> Result<(), ServiceError> {
        if !self.set_data()?.says_done(id, point) {
            return Err(SetProblem::NotDone(point.to_owned()).into());
        }

        let mut next = self.project.clone();
        let shot = next
            .scenes
            .iter_mut()
            .flat_map(|scene| &mut scene.plans)
            .flat_map(|plan| &mut plan.shots)
            .find(|shot| shot.id == id)
            .ok_or_else(|| ServiceError::NoShot(id.to_owned()))?;
        super::vfx::set(&mut shot.vfx.done, point, Ticked::On);

        self.commit_step(next, "SetVfxDone");
        Ok(())
    }
}
