//! The shooting schedule (planung/drehplan/LASTENHEFT.md): one `drehplan/<id>.toml` per
//! version. The folder is optional.

use std::collections::HashSet;
use std::path::Path;

use klappe_model::{is_version_date, Project, Schedule};

use crate::files::{Dir, Kind};
use crate::{check_ids, load_all, FileWrite, StoreError, SCHEDULES_DIR};

/// The versions of the folder `dir`, sorted by id. Scene ids that name no scene are left in.
pub(crate) fn load(dir: &Path) -> Result<Vec<Schedule>, StoreError> {
    let folder = dir.join(SCHEDULES_DIR);
    let schedules = load_all::<Schedule>(&folder, Kind::Toml, |s| &s.id)?;

    for schedule in &schedules {
        let path = folder.join(format!("{}.toml", schedule.id));
        check(schedule).map_err(|message| StoreError::Parse { path, message })?;
    }

    Ok(schedules)
}

/// A name; day ids not empty and used once; a unit of 1 or more; a date that exists; a scene
/// on one strip only.
fn check(schedule: &Schedule) -> Result<(), String> {
    if schedule.name.trim().is_empty() {
        return Err("the version has no name".into());
    }

    let mut days = HashSet::new();
    for day in &schedule.days {
        if day.id.trim().is_empty() || !days.insert(day.id.as_str()) {
            return Err(format!("{}: a day id is empty or used twice", day.id));
        }
        if day.unit == 0 {
            return Err(format!("{}: the unit is 1 or more", day.id));
        }
        if day.date.as_deref().is_some_and(|d| !is_version_date(d)) {
            return Err(format!("{}: the date is no day (YYYY-MM-DD)", day.id));
        }
    }

    let mut scenes = HashSet::new();
    for scene in schedule.scheduled() {
        if !scenes.insert(scene) {
            return Err(format!("{scene}: the scene is scheduled twice"));
        }
    }

    Ok(())
}

/// The active version's id as `projekt.toml` keeps it: none when no version has it.
pub(crate) fn active(project: &Project) -> Option<&str> {
    let id = project.active_schedule.as_deref()?;

    project.schedules.iter().any(|s| s.id == id).then_some(id)
}

/// The version files a save keeps; it removes the others.
pub(crate) fn kept(project: &Project) -> HashSet<&str> {
    project.schedules.iter().map(|s| s.id.as_str()).collect()
}

/// A file per version, checked first.
pub(crate) fn encode(dir: &Path, project: &Project) -> Result<Vec<FileWrite>, StoreError> {
    let folder = dir.join(SCHEDULES_DIR);
    check_ids(project.schedules.iter().map(|s| s.id.as_str()))?;

    let files = Dir::new(folder, Kind::Toml);
    let mut writes = Vec::new();
    for schedule in &project.schedules {
        let (path, bytes) = files.encode(&schedule.id, schedule)?;
        check(schedule).map_err(|message| StoreError::Encode {
            path: path.clone(),
            message,
        })?;
        writes.push((path, bytes));
    }

    Ok(writes)
}
