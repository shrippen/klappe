//! Edits of the project's VFX checklist (LH-125). The first one makes the standard list the
//! project's own; until then nothing is stored.

use klappe_model::{Project, VfxPoint};

use super::{name_of, BreakdownEdit};
use crate::error::ServiceError;
use crate::project_edit::{slug, unique_id};
use crate::vfx::points;

const POINT_ID_FALLBACK: &str = "punkt";

/// The project's list for changing: its own, made from the standard list on the first change.
fn own(project: &mut Project) -> &mut Vec<VfxPoint> {
    let list = points(project);

    project.vfx.get_or_insert(list)
}

/// What the checklist edits do; the other edits of the breakdown are `super::apply`'s.
pub(super) fn apply(project: &mut Project, edit: &BreakdownEdit) -> Result<(), ServiceError> {
    match edit {
        BreakdownEdit::AddVfxPoint { name } => add(project, name),
        BreakdownEdit::EditVfxPoint { id, name } => rename(project, id, name),
        BreakdownEdit::RemoveVfxPoint { id } => remove(project, id),
        _ => Ok(()),
    }
}

fn add(project: &mut Project, name: &str) -> Result<(), ServiceError> {
    let name = name_of(name)?;
    let list = own(project);
    let id = unique_id(
        &slug(&name, POINT_ID_FALLBACK),
        list.iter().map(|p| p.id.as_str()),
    );

    list.push(VfxPoint {
        id,
        name: Some(name),
    });
    Ok(())
}

fn rename(project: &mut Project, id: &str, name: &str) -> Result<(), ServiceError> {
    let name = name_of(name)?;
    let list = own(project);
    let point = list
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| ServiceError::NoVfxPoint(id.to_owned()))?;

    point.name = Some(name);
    Ok(())
}

fn remove(project: &mut Project, id: &str) -> Result<(), ServiceError> {
    if !points(project).iter().any(|p| p.id == id) {
        return Err(ServiceError::NoVfxPoint(id.to_owned()));
    }

    let shots = project
        .scenes
        .iter()
        .flat_map(|s| &s.plans)
        .flat_map(|p| &p.shots)
        .filter(|s| s.vfx.needs.iter().any(|n| n == id))
        .count();
    if shots > 0 {
        return Err(ServiceError::VfxPointInUse {
            id: id.to_owned(),
            shots,
        });
    }

    own(project).retain(|p| p.id != id);
    Ok(())
}
