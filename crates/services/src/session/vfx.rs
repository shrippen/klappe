//! A shot's needs of the VFX checklist (LH-124).

use klappe_model::{Shot, VfxPoint};

use super::Session;
use crate::error::ServiceError;
use crate::project_edit;
use crate::vfx::{points, Ticked};

/// Puts `id` into `ids` or takes it out; `true` if that changed the list.
fn set(ids: &mut Vec<String>, id: &str, tick: Ticked) -> bool {
    let at = ids.iter().position(|i| i == id);

    match (tick, at) {
        (Ticked::On, None) => {
            ids.push(id.to_owned());
            true
        }
        (Ticked::Off, Some(at)) => {
            ids.remove(at);
            true
        }
        _ => false,
    }
}

impl Session {
    /// The VFX checklist of the project: its own list, else the standard one.
    pub fn vfx_points(&self) -> Vec<VfxPoint> {
        points(&self.project)
    }

    /// Adds a point named `name` to the VFX checklist; its id comes from the name, which is
    /// returned. The first change of the list makes the standard list the project's own.
    /// Undoable.
    pub fn add_vfx_point(&mut self, name: &str) -> Result<String, ServiceError> {
        let mut next = self.project.clone();
        let id = project_edit::add_point(&mut next, name)?;

        self.commit_step(next, "AddVfxPoint");
        Ok(id)
    }

    /// Renames the point `id`; the id stays. Undoable.
    pub fn rename_vfx_point(&mut self, id: &str, name: &str) -> Result<(), ServiceError> {
        let mut next = self.project.clone();
        project_edit::rename_point(&mut next, id, name)?;
        if next == self.project {
            return Ok(());
        }

        self.commit_step(next, "EditVfxPoint");
        Ok(())
    }

    /// Takes the point `id` off the checklist; refused while a shot needs it. Undoable.
    pub fn remove_vfx_point(&mut self, id: &str) -> Result<(), ServiceError> {
        let mut next = self.project.clone();
        project_edit::remove_point(&mut next, id)?;

        self.commit_step(next, "RemoveVfxPoint");
        Ok(())
    }

    /// Says that shot `id` needs the checklist point `point`, or no longer does; undoable. A
    /// point no longer needed is no longer done. A point the list lacks (a merge took it out)
    /// cannot be set, but can be taken back.
    pub fn set_vfx_need(
        &mut self,
        id: &str,
        point: &str,
        tick: Ticked,
    ) -> Result<(), ServiceError> {
        if tick == Ticked::On {
            self.check_vfx_point(point)?;
        }

        self.edit_vfx(id, "SetVfxNeed", |shot| {
            let changed = set(&mut shot.vfx.needs, point, tick);
            // Taken back or needed anew, the point starts open: a done the file held without
            // a need was never ticked for this need.
            let cleared =
                (changed || tick == Ticked::Off) && set(&mut shot.vfx.done, point, Ticked::Off);

            Ok(changed || cleared)
        })
    }

    /// Ticks the checklist point `point` of shot `id` done, or open again; undoable. Refused
    /// for a point the shot does not need.
    pub fn set_vfx_done(
        &mut self,
        id: &str,
        point: &str,
        tick: Ticked,
    ) -> Result<(), ServiceError> {
        if tick == Ticked::On {
            self.check_vfx_point(point)?;
        }

        self.edit_vfx(id, "SetVfxDone", |shot| {
            let needed = shot.vfx.needs.iter().any(|n| n == point);
            if tick == Ticked::On && !needed {
                return Err(ServiceError::VfxNotNeeded(point.to_owned()));
            }

            Ok(set(&mut shot.vfx.done, point, tick))
        })
    }

    fn check_vfx_point(&self, point: &str) -> Result<(), ServiceError> {
        match points(&self.project).iter().any(|p| p.id == point) {
            true => Ok(()),
            false => Err(ServiceError::NoVfxPoint(point.to_owned())),
        }
    }

    /// Runs `change` on shot `id` as one undo step named `step`; nothing happens when it
    /// reports no change.
    fn edit_vfx(
        &mut self,
        id: &str,
        step: &'static str,
        change: impl FnOnce(&mut Shot) -> Result<bool, ServiceError>,
    ) -> Result<(), ServiceError> {
        let mut next = self.project.clone();
        let plan = self.plan_in(&mut next)?;
        let shot = plan
            .shots
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| ServiceError::NoShot(id.to_owned()))?;

        if !change(shot)? {
            return Ok(());
        }

        self.commit_step(next, step);
        Ok(())
    }
}
