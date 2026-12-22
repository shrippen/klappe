//! The shooting schedule's edits (planung/drehplan/LASTENHEFT.md, DP-01 to DP-03): versions,
//! days and strips.

use std::num::NonZeroU8;

use klappe_model::{free_random_id, is_version_date, IdCase, Project, Schedule, ShootDay, Strip};

use super::name_of;
use crate::error::ServiceError;
use crate::field::Field;
use crate::unique_name::{check_unused, numbered_name};

/// Edits of the shooting schedule; each names its version by id.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub enum ScheduleEdit {
    /// A new version without days; the first one is active. Refused: an empty name, one
    /// another version has (case aside).
    AddSchedule {
        name: String,
    },
    RenameSchedule {
        schedule: String,
        name: String,
    },
    /// A copy of the version under a new name, not active, to try another order. A taken name
    /// is numbered: `Sommer (2)`.
    CopySchedule {
        schedule: String,
        name: String,
    },
    RemoveSchedule {
        schedule: String,
    },
    /// The version call sheets and reports take; the others are no longer active.
    ActivateSchedule {
        schedule: String,
    },
    /// A day at the end. Refused: a date that is no day (`YYYY-MM-DD`).
    AddDay {
        schedule: String,
        date: Option<String>,
        unit: NonZeroU8,
    },
    EditDay {
        schedule: String,
        day: String,
        date: Option<String>,
        unit: NonZeroU8,
    },
    /// Its scenes become unscheduled.
    RemoveDay {
        schedule: String,
        day: String,
    },
    /// Puts `strip` at `at` of the day (at the end when past it). A scene already on a day of
    /// the version is taken from there first; `at` counts after that. Refused: an unknown
    /// scene.
    PlaceStrip {
        schedule: String,
        day: String,
        at: usize,
        strip: Strip,
    },
    /// Takes the strip at `at` off the day; a scene becomes unscheduled.
    RemoveStrip {
        schedule: String,
        day: String,
        at: usize,
    },
    /// Moves the strip at `from` of `day` to `to_day`, where it stands at `at` afterwards (at
    /// the end when past it): `at` counts without the moved strip. In `[a, b, c]`, `a` to 2
    /// gives `[b, c, a]`. Nothing without a strip at `from`.
    MoveStrip {
        schedule: String,
        day: String,
        from: usize,
        to_day: String,
        at: usize,
    },
    /// The day stands at `at` of the days afterwards (at the end when past it).
    MoveDay {
        schedule: String,
        day: String,
        at: usize,
    },
    /// The note of the move or break at `at`; nothing for another strip.
    EditStripNote {
        schedule: String,
        day: String,
        at: usize,
        note: String,
    },
}

/// What the schedule edits do: those of the versions here, those of the days in `apply_day`.
pub(super) fn apply(project: &mut Project, edit: &ScheduleEdit) -> Result<(), ServiceError> {
    match edit {
        ScheduleEdit::AddSchedule { name } => add(project, name, None),
        ScheduleEdit::CopySchedule { schedule, name } => add(project, name, Some(schedule)),
        ScheduleEdit::RenameSchedule { schedule, name } => rename(project, schedule, name),
        ScheduleEdit::RemoveSchedule { schedule } => remove(project, schedule),
        ScheduleEdit::ActivateSchedule { schedule } => activate(project, schedule),
        ScheduleEdit::AddDay { .. }
        | ScheduleEdit::EditDay { .. }
        | ScheduleEdit::RemoveDay { .. }
        | ScheduleEdit::PlaceStrip { .. }
        | ScheduleEdit::RemoveStrip { .. } => apply_day(project, edit),
        ScheduleEdit::MoveStrip {
            schedule,
            day,
            from,
            to_day,
            at,
        } => move_strip(version(project, schedule)?, (day, *from), (to_day, *at)),
        ScheduleEdit::MoveDay { schedule, day, at } => {
            move_day(version(project, schedule)?, day, *at)
        }
        ScheduleEdit::EditStripNote {
            schedule,
            day,
            at,
            note,
        } => edit_note(version(project, schedule)?, (day, *at), note),
    }
}

/// The edits of a version's days and strips; nothing for the others.
fn apply_day(project: &mut Project, edit: &ScheduleEdit) -> Result<(), ServiceError> {
    match edit {
        ScheduleEdit::AddDay {
            schedule,
            date,
            unit,
        } => add_day(version(project, schedule)?, date.as_deref(), *unit),
        ScheduleEdit::EditDay {
            schedule,
            day,
            date,
            unit,
        } => edit_day(version(project, schedule)?, day, (date.as_deref(), *unit)),
        ScheduleEdit::RemoveDay { schedule, day } => remove_day(version(project, schedule)?, day),
        ScheduleEdit::PlaceStrip {
            schedule,
            day,
            at,
            strip,
        } => place(project, (schedule, day, *at), strip),
        ScheduleEdit::RemoveStrip { schedule, day, at } => {
            remove_strip(version(project, schedule)?, day, *at)
        }
        _ => Ok(()),
    }
}

fn rename(project: &mut Project, id: &str, name: &str) -> Result<(), ServiceError> {
    let name = name_of(name)?;
    // A project may hold a name twice: keeping it is no rename.
    if version(project, id)?.name != name {
        check_name(project, &name, Some(id))?;
    }
    version(project, id)?.name = name;

    Ok(())
}

/// Refused: another version than `own` is called `name`.
fn check_name(project: &Project, name: &str, own: Option<&str>) -> Result<(), ServiceError> {
    let others = project
        .schedules
        .iter()
        .filter(|s| Some(s.id.as_str()) != own);

    check_unused(name, others.map(|s| s.name.as_str()))
}

fn remove(project: &mut Project, id: &str) -> Result<(), ServiceError> {
    version(project, id)?;
    project.schedules.retain(|s| s.id != id);
    if project.active_schedule.as_deref() == Some(id) {
        project.active_schedule = None;
    }

    Ok(())
}

/// The version `id` becomes the only active one.
fn activate(project: &mut Project, id: &str) -> Result<(), ServiceError> {
    version(project, id)?;
    project.active_schedule = Some(id.to_owned());

    Ok(())
}

fn edit_day(
    schedule: &mut Schedule,
    id: &str,
    (date, unit): (Option<&str>, NonZeroU8),
) -> Result<(), ServiceError> {
    let date = date_of(date)?;
    let day = day_of(schedule, id)?;
    day.date = date;
    day.unit = unit.get();

    Ok(())
}

fn remove_day(schedule: &mut Schedule, id: &str) -> Result<(), ServiceError> {
    day_of(schedule, id)?;
    schedule.days.retain(|d| d.id != id);

    Ok(())
}

/// `RemoveStrip`: past the end there is nothing to take.
fn remove_strip(schedule: &mut Schedule, day: &str, at: usize) -> Result<(), ServiceError> {
    let strips = &mut day_of(schedule, day)?.strips;
    if at < strips.len() {
        strips.remove(at);
    }

    Ok(())
}

/// `MoveStrip`: both days are checked before the strip is taken.
fn move_strip(
    schedule: &mut Schedule,
    (day, from): (&str, usize),
    (to_day, at): (&str, usize),
) -> Result<(), ServiceError> {
    day_of(schedule, to_day)?;
    let strips = &mut day_of(schedule, day)?.strips;
    if from >= strips.len() {
        return Ok(());
    }
    let strip = strips.remove(from);

    let strips = &mut day_of(schedule, to_day)?.strips;
    strips.insert(at.min(strips.len()), strip);

    Ok(())
}

fn move_day(schedule: &mut Schedule, id: &str, at: usize) -> Result<(), ServiceError> {
    let from = schedule
        .days
        .iter()
        .position(|d| d.id == id)
        .ok_or_else(|| ServiceError::NoDay(id.to_owned()))?;

    let day = schedule.days.remove(from);
    schedule.days.insert(at.min(schedule.days.len()), day);

    Ok(())
}

fn edit_note(
    schedule: &mut Schedule,
    (day, at): (&str, usize),
    text: &str,
) -> Result<(), ServiceError> {
    let strips = &mut day_of(schedule, day)?.strips;
    if let Some(Strip::Move { note } | Strip::Break { note }) = strips.get_mut(at) {
        *note = text.trim().to_owned();
    }

    Ok(())
}

fn version<'a>(project: &'a mut Project, id: &str) -> Result<&'a mut Schedule, ServiceError> {
    project
        .schedules
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or_else(|| ServiceError::NoSchedule(id.to_owned()))
}

fn day_of<'a>(schedule: &'a mut Schedule, id: &str) -> Result<&'a mut ShootDay, ServiceError> {
    schedule
        .days
        .iter_mut()
        .find(|d| d.id == id)
        .ok_or_else(|| ServiceError::NoDay(id.to_owned()))
}

/// A date that exists, trimmed; empty is no date.
fn date_of(date: Option<&str>) -> Result<Option<String>, ServiceError> {
    let Some(date) = date.map(str::trim).filter(|d| !d.is_empty()) else {
        return Ok(None);
    };
    if !is_version_date(date) {
        return Err(ServiceError::BadValue {
            field: Field::Date,
            value: date.to_owned(),
        });
    }

    Ok(Some(date.to_owned()))
}

/// The name of a copy: as given, else the first free `name (2)` …
fn free_name(project: &Project, name: &str) -> String {
    let is_free = |name: &str| check_name(project, name, None).is_ok();

    match is_free(name) {
        true => name.to_owned(),
        false => numbered_name(name, is_free),
    }
}

/// A new version, empty or a copy of `from`, in id order as the folder lists it; the project's
/// first version becomes active.
fn add(project: &mut Project, name: &str, from: Option<&String>) -> Result<(), ServiceError> {
    let mut name = name_of(name)?;
    let days = match from {
        Some(from) => {
            let days = version(project, from)?.days.clone();
            name = free_name(project, &name);
            days
        }
        None => {
            check_name(project, &name, None)?;
            Vec::new()
        }
    };

    let id = free_random_id(
        project.schedules.iter().map(|s| s.id.as_str()),
        IdCase::Ignored,
    );
    if project.schedules.is_empty() {
        project.active_schedule = Some(id.clone());
    }
    project.schedules.push(Schedule { id, name, days });
    project.schedules.sort_by(|a, b| a.id.cmp(&b.id));

    Ok(())
}

fn add_day(
    schedule: &mut Schedule,
    date: Option<&str>,
    unit: NonZeroU8,
) -> Result<(), ServiceError> {
    let date = date_of(date)?;
    let id = free_random_id(schedule.days.iter().map(|d| d.id.as_str()), IdCase::Exact);

    schedule.days.push(ShootDay {
        id,
        date,
        unit: unit.get(),
        strips: Vec::new(),
    });

    Ok(())
}

/// `PlaceStrip`: a scene moves (taken off its day first), a move or break is added.
fn place(
    project: &mut Project,
    (schedule, day, at): (&str, &str, usize),
    strip: &Strip,
) -> Result<(), ServiceError> {
    if let Some(scene) = strip.scene() {
        if project.scene(scene).is_none() {
            return Err(ServiceError::NoScene(scene.to_owned()));
        }
    }

    let version = version(project, schedule)?;
    day_of(version, day)?;
    if let Some(scene) = strip.scene() {
        for d in &mut version.days {
            d.strips.retain(|s| s.scene() != Some(scene));
        }
    }

    let strips = &mut day_of(version, day)?.strips;
    strips.insert(at.min(strips.len()), strip.clone());

    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use klappe_model::{Scene, FIRST_UNIT};

    use super::*;

    const ONE: NonZeroU8 = NonZeroU8::MIN;

    fn project() -> Project {
        let mut project = Project::new("T");
        for id in ["s1", "s2", "s3"] {
            project.scenes.push(Scene {
                id: id.into(),
                ..Scene::default()
            });
        }
        apply(
            &mut project,
            &ScheduleEdit::AddSchedule { name: "A".into() },
        )
        .unwrap();
        let schedule = project.schedules[0].id.clone();
        for _ in 0..2 {
            let edit = ScheduleEdit::AddDay {
                schedule: schedule.clone(),
                date: None,
                unit: ONE,
            };
            apply(&mut project, &edit).unwrap();
        }

        project
    }

    fn ids(project: &Project) -> (String, String, String) {
        let schedule = &project.schedules[0];

        (
            schedule.id.clone(),
            schedule.days[0].id.clone(),
            schedule.days[1].id.clone(),
        )
    }

    fn place(project: &mut Project, day: &str, at: usize, scene: &str) {
        let (schedule, _, _) = ids(project);
        let edit = ScheduleEdit::PlaceStrip {
            schedule,
            day: day.into(),
            at,
            strip: Strip::Scene {
                scene: scene.into(),
            },
        };
        apply(project, &edit).unwrap();
    }

    fn scenes(project: &Project, day: usize) -> Vec<&str> {
        project.schedules[0].days[day].scenes().collect()
    }

    /// The first version is active, a copy is not; activating one ends the other; removing
    /// the active one leaves none.
    #[test]
    fn one_version_is_active() {
        let mut project = project();
        let (first, _, _) = ids(&project);
        let copy = ScheduleEdit::CopySchedule {
            schedule: first.clone(),
            name: "B".into(),
        };
        apply(&mut project, &copy).unwrap();
        let named = |project: &Project, name: &str| {
            project
                .schedules
                .iter()
                .find(|s| s.name == name)
                .unwrap()
                .clone()
        };
        let (a, b) = (named(&project, "A"), named(&project, "B"));

        assert_eq!(project.active_schedule.as_ref(), Some(&a.id));
        assert_eq!(a.id, first);
        assert_eq!(a.days, b.days);

        let activate = ScheduleEdit::ActivateSchedule {
            schedule: b.id.clone(),
        };
        apply(&mut project, &activate).unwrap();

        assert_eq!(project.active_schedule.as_ref(), Some(&b.id));

        let remove = ScheduleEdit::RemoveSchedule { schedule: b.id };
        apply(&mut project, &remove).unwrap();

        assert_eq!(project.active_schedule, None);
    }

    /// A scene placed again moves: it is never on two strips.
    #[test]
    fn a_scene_moves_between_days() {
        let mut project = project();
        let (_, d1, d2) = ids(&project);

        place(&mut project, &d1, 0, "s1");
        place(&mut project, &d1, 9, "s2");
        place(&mut project, &d2, 0, "s1");

        assert_eq!(scenes(&project, 0), ["s2"]);
        assert_eq!(scenes(&project, 1), ["s1"]);

        place(&mut project, &d2, 0, "s2");

        assert!(scenes(&project, 0).is_empty());
        assert_eq!(scenes(&project, 1), ["s2", "s1"]);
    }

    /// Unknown scenes, versions and days and impossible dates are refused.
    #[test]
    fn wrong_names_are_refused() {
        let mut project = project();
        let (schedule, day, _) = ids(&project);
        let strip = |scene: &str| Strip::Scene {
            scene: scene.into(),
        };

        let unknown = ScheduleEdit::PlaceStrip {
            schedule: schedule.clone(),
            day: day.clone(),
            at: 0,
            strip: strip("nope"),
        };
        let no_day = ScheduleEdit::PlaceStrip {
            schedule: schedule.clone(),
            day: "nope".into(),
            at: 0,
            strip: strip("s1"),
        };
        let bad_date = ScheduleEdit::EditDay {
            schedule,
            day,
            date: Some("2027-02-30".into()),
            unit: ONE,
        };

        assert!(matches!(
            apply(&mut project, &unknown),
            Err(ServiceError::NoScene(_))
        ));
        assert!(matches!(
            apply(&mut project, &no_day),
            Err(ServiceError::NoDay(_))
        ));
        assert!(matches!(
            apply(&mut project, &bad_date),
            Err(ServiceError::BadValue { .. })
        ));
        assert!(project.schedules[0].days[0].strips.is_empty());
    }

    fn move_strip(project: &mut Project, (day, from): (&str, usize), (to_day, at): (&str, usize)) {
        let (schedule, _, _) = ids(project);
        let edit = ScheduleEdit::MoveStrip {
            schedule,
            day: day.into(),
            from,
            to_day: to_day.into(),
            at,
        };
        apply(project, &edit).unwrap();
    }

    /// The index is the strip's place afterwards, down a day too; a break moves like a scene.
    #[test]
    fn a_strip_moves_in_one_edit() {
        let mut project = project();
        let (schedule, d1, d2) = ids(&project);
        for (at, scene) in ["s1", "s2", "s3"].into_iter().enumerate() {
            place(&mut project, &d1, at, scene);
        }

        move_strip(&mut project, (&d1, 0), (&d1, 2));
        assert_eq!(scenes(&project, 0), ["s2", "s3", "s1"]);
        move_strip(&mut project, (&d1, 2), (&d1, 0));
        assert_eq!(scenes(&project, 0), ["s1", "s2", "s3"]);
        move_strip(&mut project, (&d1, 1), (&d2, 9));
        assert_eq!(scenes(&project, 1), ["s2"]);
        move_strip(&mut project, (&d1, 9), (&d2, 0));
        assert_eq!(scenes(&project, 1), ["s2"]);

        let pause = ScheduleEdit::PlaceStrip {
            schedule: schedule.clone(),
            day: d1.clone(),
            at: 0,
            strip: Strip::Break {
                note: String::new(),
            },
        };
        apply(&mut project, &pause).unwrap();
        move_strip(&mut project, (&d1, 0), (&d2, 0));
        let note = ScheduleEdit::EditStripNote {
            schedule: schedule.clone(),
            day: d2.clone(),
            at: 0,
            note: " Mittag ".into(),
        };
        apply(&mut project, &note).unwrap();

        assert_eq!(
            project.schedules[0].days[1].strips[0],
            Strip::Break {
                note: "Mittag".into()
            }
        );
        let lost = ScheduleEdit::MoveStrip {
            schedule,
            day: d1,
            from: 0,
            to_day: "nope".into(),
            at: 0,
        };
        assert!(matches!(
            apply(&mut project, &lost),
            Err(ServiceError::NoDay(_))
        ));
        assert_eq!(scenes(&project, 0), ["s1", "s3"]);
    }

    /// A day takes its strips to its new place.
    #[test]
    fn days_change_their_order() {
        let mut project = project();
        let (schedule, d1, d2) = ids(&project);
        let edit = ScheduleEdit::MoveDay {
            schedule,
            day: d1.clone(),
            at: 1,
        };

        apply(&mut project, &edit).unwrap();

        let days: Vec<&String> = project.schedules[0].days.iter().map(|d| &d.id).collect();
        assert_eq!(days, [&d2, &d1]);
    }

    /// Removing a strip or a day leaves its scenes unscheduled; units are kept.
    #[test]
    fn removed_strips_are_unscheduled() {
        let mut project = project();
        let (schedule, d1, d2) = ids(&project);
        place(&mut project, &d1, 0, "s1");
        place(&mut project, &d2, 0, "s2");
        let edit = ScheduleEdit::EditDay {
            schedule: schedule.clone(),
            day: d2.clone(),
            date: Some(" 2027-03-16 ".into()),
            unit: NonZeroU8::new(2).unwrap(),
        };
        apply(&mut project, &edit).unwrap();

        let day = &project.schedules[0].days[1];
        assert_eq!((day.date.as_deref(), day.unit), (Some("2027-03-16"), 2));
        assert_ne!(day.unit, FIRST_UNIT);

        let remove_strip = ScheduleEdit::RemoveStrip {
            schedule: schedule.clone(),
            day: d1,
            at: 0,
        };
        apply(&mut project, &remove_strip).unwrap();
        let remove_day = ScheduleEdit::RemoveDay { schedule, day: d2 };
        apply(&mut project, &remove_day).unwrap();

        assert_eq!(project.schedules[0].days.len(), 1);
        assert_eq!(project.schedules[0].scheduled().count(), 0);
    }
}
