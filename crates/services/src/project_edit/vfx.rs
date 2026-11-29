//! The project's VFX checklist as project edits: add, rename, remove a point (LH-125). The
//! first one makes the standard list the project's own; until then nothing is stored.

use klappe_model::{Project, VfxPoint};

use super::{name_of, slug, unique_id};
use crate::error::ServiceError;
use crate::vfx::points;

const POINT_ID_FALLBACK: &str = "punkt";

/// The project's list for changing: its own, made from the standard list on the first change.
fn own(project: &mut Project) -> &mut Vec<VfxPoint> {
    let list = points(project);

    project.vfx.get_or_insert(list)
}

/// Adds a point named `name`; its id comes from the name. Returns the id.
pub(crate) fn add_point(project: &mut Project, name: &str) -> Result<String, ServiceError> {
    let name = name_of(name)?;
    let list = own(project);
    let id = unique_id(
        &slug(&name, POINT_ID_FALLBACK),
        list.iter().map(|p| p.id.as_str()),
    );

    list.push(VfxPoint {
        id: id.clone(),
        name: Some(name),
    });
    Ok(id)
}

/// Renames a point; the id stays.
pub(crate) fn rename_point(
    project: &mut Project,
    id: &str,
    name: &str,
) -> Result<(), ServiceError> {
    let name = name_of(name)?;
    let list = own(project);
    let point = list
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| ServiceError::NoVfxPoint(id.to_owned()))?;

    point.name = Some(name);
    Ok(())
}

/// Takes a point out, unless a shot still needs it.
pub(crate) fn remove_point(project: &mut Project, id: &str) -> Result<(), ServiceError> {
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
