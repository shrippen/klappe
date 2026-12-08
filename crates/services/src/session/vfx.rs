//! A shot's needs of the VFX checklist (LH-124).

use klappe_model::VfxPoint;

use super::Session;
use crate::edit::ShotEdit;
use crate::error::ServiceError;
use crate::vfx::{points, Ticked};
use crate::{project_edit, shot_edit};

/// Puts `id` into `ids` or takes it out; `true` if that changed the list.
pub(super) fn set(ids: &mut Vec<String>, id: &str, tick: Ticked) -> bool {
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

        self.shot_step(ShotEdit::List, "SetVfxNeed", |plan| {
            let shot = shot_edit::shot_mut(&mut plan.shots, id)?;
            let changed = set(&mut shot.vfx.needs, point, tick);
            // Taken back or needed anew, the point starts open: a done the file held without
            // a need was never ticked for this need.
            if changed || tick == Ticked::Off {
                set(&mut shot.vfx.done, point, Ticked::Off);
            }

            Ok(())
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

        self.shot_step(ShotEdit::List, "SetVfxDone", |plan| {
            let shot = shot_edit::shot_mut(&mut plan.shots, id)?;
            let needed = shot.vfx.needs.iter().any(|n| n == point);
            if tick == Ticked::On && !needed {
                return Err(ServiceError::VfxNotNeeded(point.to_owned()));
            }

            set(&mut shot.vfx.done, point, tick);
            Ok(())
        })
    }

    fn check_vfx_point(&self, point: &str) -> Result<(), ServiceError> {
        match points(&self.project).iter().any(|p| p.id == point) {
            true => Ok(()),
            false => Err(ServiceError::NoVfxPoint(point.to_owned())),
        }
    }
}
