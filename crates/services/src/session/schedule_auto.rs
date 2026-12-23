//! The schedule made by rules (N-03, N-05): a rough plan sorted and split into days, and a
//! version's days split anew. The preview and the edit work out the same days.
//!
//! ```text
//! book ─► SortFacts ─► sorted ─► split ──► new version "Rohplan"
//!                      version ─► relay ─► its days anew
//! ```

use klappe_model::{
    free_random_id, BookState, DayKind, DayMeasure, Daylight, IdCase, Project, ShootDay, SortKey,
    Strip, WordLists, FIRST_UNIT,
};
use klappe_planung::{
    fallback, relay, sorted, split, Light, Limit, Relaid, Side, SortFacts, Weekends,
};
use klappe_script::{heading_place, heading_setting, heading_time, length_text, Setting};

use super::schedule::light_of;
use super::Session;
use crate::error::ServiceError;
use crate::field::Field;
use crate::project_edit::{ProjectEdit, ScheduleEdit};
use crate::scene_location;
use crate::sheet_time::{read_planned, read_prestop, show_planned, show_prestop};
use crate::views::{text_key, PlanPreview};

/// The eighths of a page.
const EIGHTHS: u64 = 8;

impl Session {
    /// The register's ids in the order of `keys`.
    pub(super) fn sorted_ids(&self, keys: &[SortKey]) -> Vec<String> {
        sorted(&self.sort_facts(), keys)
    }

    /// What `edit`, a `RoughPlan` or `SplitDays`, would give; refused as the edit would be.
    pub fn preview_plan(&self, edit: &ScheduleEdit) -> Result<PlanPreview, ServiceError> {
        let Some((made, measure)) = self.planned_days(edit)? else {
            return Err(ServiceError::BadValue {
                field: Field::Kind,
                value: String::new(),
            });
        };
        let printed = self.printed_numbers();
        let number = |id: &String| self.project.scene(id).map(|s| printed.of(s));
        let dated = match edit {
            ScheduleEdit::SplitDays { schedule, .. } => self
                .project
                .schedules
                .iter()
                .filter(|s| &s.id == schedule)
                .flat_map(|s| &s.days)
                .any(|d| d.kind.is_shoot() && d.date.is_some()),
            _ => false,
        };

        Ok(PlanPreview {
            days: made.days.iter().filter(|d| d.kind.is_shoot()).count(),
            without_length: made.without_length.len(),
            fallback: shown_fallback(measure),
            oversize: made.oversize.iter().filter_map(number).collect(),
            struck: made.struck.len(),
            dated,
        })
    }

    /// Gives the version that `edit` names or has just added to `next` its days.
    pub(super) fn plan_days(
        &self,
        edit: &ProjectEdit,
        next: &mut Project,
    ) -> Result<(), ServiceError> {
        let ProjectEdit::Schedule(edit) = edit else {
            return Ok(());
        };
        let Some((made, _)) = self.planned_days(edit)? else {
            return Ok(());
        };

        let had = |id: &str| self.project.schedules.iter().any(|s| s.id == id);
        let version = next.schedules.iter_mut().find(|v| match edit {
            ScheduleEdit::SplitDays { schedule, .. } => &v.id == schedule,
            _ => !had(&v.id),
        });
        if let Some(version) = version {
            version.days = made.days;
        }

        Ok(())
    }

    /// The days `edit` makes and what they are filled by; none for another edit.
    fn planned_days(
        &self,
        edit: &ScheduleEdit,
    ) -> Result<Option<(Relaid, DayMeasure)>, ServiceError> {
        match edit {
            ScheduleEdit::RoughPlan {
                sort, by, limit, ..
            } => {
                let limit = read_limit(*by, limit)?;

                Ok(Some((self.rough_days(sort, limit), *by)))
            }
            ScheduleEdit::SplitDays {
                schedule,
                by,
                limit,
                skip_weekends,
            } => {
                let limit = read_limit(*by, limit)?;
                let version = self
                    .project
                    .schedules
                    .iter()
                    .find(|s| &s.id == schedule)
                    .ok_or_else(|| ServiceError::NoSchedule(schedule.clone()))?;
                let weekends = match skip_weekends {
                    true => Weekends::Skip,
                    false => Weekends::Shoot,
                };
                let made = relay(&version.days, &self.scene_facts(), limit, weekends);

                Ok(Some((made, *by)))
            }
            _ => Ok(None),
        }
    }

    /// Every scene still in the book, sorted, on undated days.
    fn rough_days(&self, keys: &[SortKey], limit: Limit) -> Relaid {
        let strips: Vec<Strip> = self
            .sorted_ids(keys)
            .into_iter()
            .filter(|id| {
                let scene = self.project.scene(id);
                scene.is_some_and(|s| s.state == BookState::InBook)
            })
            .map(|scene| Strip::Scene { scene })
            .collect();
        let found = split(&strips, &self.scene_facts(), limit);

        let mut days: Vec<ShootDay> = Vec::new();
        for strips in found.days {
            let id = free_random_id(days.iter().map(|d| d.id.as_str()), IdCase::Exact);
            days.push(ShootDay {
                id,
                date: None,
                kind: DayKind::Shoot,
                unit: FIRST_UNIT,
                strips,
            });
        }

        Relaid {
            days,
            without_length: found.without_length,
            oversize: found.oversize,
            struck: found.struck,
        }
    }

    /// What each register entry is sorted by, in register order.
    fn sort_facts(&self) -> Vec<SortFacts> {
        let places = scene_location::places_of(&self.places, &self.project.scenes);
        let numbers = self.cast_numbers();
        let entries = self.project.scenes.iter().zip(places).enumerate();

        entries
            .map(|(entry, (scene, place))| {
                let shot_at = scene_location::shot_at(&self.project, scene, place);
                let mut cast: Vec<u32> = self
                    .scene_figures(entry, scene)
                    .iter()
                    .filter_map(|c| numbers.get(&c.id))
                    .copied()
                    .collect();
                cast.sort_unstable();
                // Two spellings of one scripted location are one place.
                let read = heading_place(&scene.heading);
                let script_place = place.map_or(&*read, |p| &p.name);

                SortFacts {
                    id: scene.id.clone(),
                    shooting_place: shot_at.map_or_else(String::new, |l| text_key(&l.name)),
                    script_place: text_key(script_place),
                    side: side(&scene.heading),
                    light: light(&scene.heading, &self.project.words),
                    cast,
                }
            })
            .collect()
    }
}

fn side(heading: &str) -> Side {
    match heading_setting(heading) {
        Some(Setting::Interior) => Side::Interior,
        Some(Setting::Exterior) => Side::Exterior,
        Some(Setting::Both) => Side::Both,
        None => Side::Unknown,
    }
}

fn light(heading: &str, words: &WordLists) -> Light {
    let time = heading_time(heading).unwrap_or_default();

    match light_of(&time, words) {
        Some(Daylight::Day) => Light::Day,
        Some(Daylight::Night) => Light::Night,
        None if time.is_empty() => Light::Unknown,
        None => Light::Other(time.to_uppercase()),
    }
}

/// A day's limit without a colon is in the larger unit: `10` hours of shooting time, `4`
/// minutes of pre-stop.
fn larger_unit(text: &str) -> String {
    let typed = text.trim();
    let bare = !typed.is_empty() && typed.bytes().all(|b| b.is_ascii_digit());
    if !bare {
        return typed.to_owned();
    }

    format!("{typed}:00")
}

/// The limit as typed for its measure; refused: empty, 0 or unreadable.
fn read_limit(measure: DayMeasure, text: &str) -> Result<Limit, ServiceError> {
    let bad = || ServiceError::BadValue {
        field: Field::DayLimit,
        value: text.trim().to_owned(),
    };
    let max = match measure {
        DayMeasure::Scenes => text.trim().parse::<u64>().ok(),
        DayMeasure::Planned => read_planned(&larger_unit(text))
            .ok()
            .flatten()
            .map(u64::from),
        DayMeasure::Prestop => read_prestop(&larger_unit(text))
            .ok()
            .flatten()
            .map(u64::from),
        DayMeasure::Pages => read_eighths(text),
    };

    match max {
        Some(max) if max > 0 => Ok(Limit { measure, max }),
        _ => Err(bad()),
    }
}

/// Pages as `4`, `4/8` or `3 4/8`, in eighths.
fn read_eighths(text: &str) -> Option<u64> {
    let number = |part: &str| part.parse::<u32>().ok().map(u64::from);
    let mut parts = text.split_whitespace();
    let first = parts.next()?;
    let second = parts.next();
    if parts.next().is_some() {
        return None;
    }

    let eighths = |part: &str| number(part.strip_suffix("/8")?).filter(|n| *n < EIGHTHS);
    match second {
        Some(rest) => Some(number(first)? * EIGHTHS + eighths(rest)?),
        None => eighths(first).or_else(|| Some(number(first)? * EIGHTHS)),
    }
}

/// What a scene without the value counts as, printed like a limit.
fn shown_fallback(measure: DayMeasure) -> String {
    let Some(value) = fallback(measure).and_then(|v| u32::try_from(v).ok()) else {
        return String::new();
    };

    match measure {
        DayMeasure::Scenes => String::new(),
        DayMeasure::Planned => show_planned(Some(value)),
        DayMeasure::Prestop => show_prestop(Some(value)),
        DayMeasure::Pages => length_text(value as usize),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_read_whole_and_in_eighths() {
        assert_eq!(read_eighths("4"), Some(32));
        assert_eq!(read_eighths(" 3 4/8 "), Some(28));
        assert_eq!(read_eighths("5/8"), Some(5));
        assert_eq!(read_eighths("3 9/8"), None);
        assert_eq!(read_eighths("3,5"), None);
        assert_eq!(read_eighths(""), None);
    }
}
