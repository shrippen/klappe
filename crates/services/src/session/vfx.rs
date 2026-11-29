//! A shot's needs of the VFX checklist (LH-124).

use klappe_model::{Shot, VfxPoint};

use super::Session;
use crate::error::ServiceError;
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

    /// Says that shot `id` needs the checklist point `point`, or no longer does; undoable. A
    /// point no longer needed is no longer done.
    pub fn set_vfx_need(
        &mut self,
        id: &str,
        point: &str,
        tick: Ticked,
    ) -> Result<(), ServiceError> {
        self.edit_vfx(id, point, "SetVfxNeed", |shot| {
            let changed = set(&mut shot.vfx.needs, point, tick);
            if tick == Ticked::Off {
                set(&mut shot.vfx.done, point, Ticked::Off);
            }

            changed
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
        let needed = self
            .plan()
            .and_then(|p| p.shots.iter().find(|s| s.id == id))
            .is_some_and(|s| s.vfx.needs.iter().any(|n| n == point));
        if tick == Ticked::On && !needed {
            return Err(ServiceError::VfxNotNeeded(point.to_owned()));
        }

        self.edit_vfx(id, point, "SetVfxDone", |shot| {
            set(&mut shot.vfx.done, point, tick)
        })
    }

    /// Runs `change` on shot `id` as one undo step named `step`; nothing happens when it
    /// reports no change.
    fn edit_vfx(
        &mut self,
        id: &str,
        point: &str,
        step: &'static str,
        change: impl FnOnce(&mut Shot) -> bool,
    ) -> Result<(), ServiceError> {
        if !points(&self.project).iter().any(|p| p.id == point) {
            return Err(ServiceError::NoVfxPoint(point.to_owned()));
        }

        let mut next = self.project.clone();
        let plan = self.plan_in(&mut next)?;
        let shot = plan
            .shots
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| ServiceError::NoShot(id.to_owned()))?;

        if !change(shot) {
            return Ok(());
        }

        self.commit_step(next, step);
        Ok(())
    }
}
