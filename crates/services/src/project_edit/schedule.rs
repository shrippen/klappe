//! The shooting schedule's edits (planung/drehplan/LASTENHEFT.md, DP-01 to DP-03): versions,
//! days and strips.

mod lines;

use std::num::NonZeroU8;

use klappe_model::{
    free_random_id, is_version_date, DayKind, DayMeasure, FreeKind, IdCase, Project, Schedule,
    ShootDay, SortKey, Strip,
};
use lines::Typed;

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
        /// Shooting day, day off or travel day; none keeps what the day is.
        #[serde(default)]
        kind: Option<DayKind>,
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
    /// A free line at `at` of the day (at the end when past it). `duration` as `45` (minutes)
    /// or `1:30`, empty for none; anything else is refused.
    AddLine {
        schedule: String,
        day: String,
        at: usize,
        kind: FreeKind,
        #[serde(default)]
        note: String,
        #[serde(default)]
        duration: String,
        #[serde(default)]
        no_print: bool,
    },
    /// The free line at `at` as it shall be; nothing for a scene.
    EditLine {
        schedule: String,
        day: String,
        at: usize,
        note: String,
        duration: String,
        no_print: bool,
    },
    /// Keeps the free line at `at` in the project, to insert it again.
    RememberLine {
        schedule: String,
        day: String,
        at: usize,
    },
    /// The kept line number `template` (from 0) as a new strip at `at`.
    InsertLineTemplate {
        schedule: String,
        day: String,
        at: usize,
        template: usize,
    },
    /// Forgets the kept line number `template` (from 0).
    RemoveLineTemplate {
        template: usize,
    },
    /// A new version of all scenes of the book, sorted by `sort` and split into days of at
    /// most `limit`: scenes `6`, planned time `10:00`, pre-stop `4:00`, pages `4` or `3 4/8`.
    /// A taken name is numbered. The session makes its days (N-03, N-05).
    RoughPlan {
        name: String,
        sort: Vec<SortKey>,
        by: DayMeasure,
        limit: String,
    },
    /// The strips of the version on days of at most `limit`, in their order. Days off and
    /// travel days stay; new dates leave out weekends on request. The session makes its days.
    SplitDays {
        schedule: String,
        by: DayMeasure,
        limit: String,
        #[serde(default)]
        skip_weekends: bool,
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
        ScheduleEdit::RoughPlan { name, .. } => {
            let name = free_name(project, &name_of(name)?);
            add(project, &name, None)
        }
        ScheduleEdit::SplitDays { schedule, .. } => version(project, schedule).map(|_| ()),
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
        ScheduleEdit::AddLine { .. }
        | ScheduleEdit::EditLine { .. }
        | ScheduleEdit::RememberLine { .. }
        | ScheduleEdit::InsertLineTemplate { .. }
        | ScheduleEdit::RemoveLineTemplate { .. } => apply_line(project, edit),
    }
}

/// The edits of free lines and the kept ones; nothing for the others.
fn apply_line(project: &mut Project, edit: &ScheduleEdit) -> Result<(), ServiceError> {
    match edit {
        ScheduleEdit::AddLine {
            schedule,
            day,
            at,
            kind,
            note,
            duration,
            no_print,
        } => {
            let typed = Typed {
                note,
                duration,
                no_print: *no_print,
            };
            lines::add(project, (schedule, day, *at), *kind, &typed)
        }
        ScheduleEdit::EditLine {
            schedule,
            day,
            at,
            note,
            duration,
            no_print,
        } => {
            let typed = Typed {
                note,
                duration,
                no_print: *no_print,
            };
            lines::edit(project, (schedule, day, *at), &typed)
        }
        ScheduleEdit::RememberLine { schedule, day, at } => {
            lines::remember(project, (schedule, day, *at))
        }
        ScheduleEdit::InsertLineTemplate {
            schedule,
            day,
            at,
            template,
        } => lines::from_template(project, (schedule, day, *at), *template),
        ScheduleEdit::RemoveLineTemplate { template } => {
            lines::forget(project, *template);
            Ok(())
        }
        _ => Ok(()),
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
            kind,
        } => {
            let new = (date.as_deref(), *unit, *kind);
            edit_day(version(project, schedule)?, day, new)
        }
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
    (date, unit, kind): (Option<&str>, NonZeroU8, Option<DayKind>),
) -> Result<(), ServiceError> {
    let date = date_of(date)?;
    let day = day_of(schedule, id)?;
    day.date = date;
    day.unit = unit.get();
    day.kind = kind.unwrap_or(day.kind);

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
        kind: DayKind::Shoot,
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
mod tests;
