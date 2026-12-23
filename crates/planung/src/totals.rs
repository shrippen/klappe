//! Unscheduled scenes (DP-04) and the totals of a day (DP-05).

use std::collections::HashSet;

use klappe_model::{BookState, Scene, Schedule, ShootDay, Strip};

use crate::SceneFacts;

/// The sums of a shooting day's scenes; a value a scene lacks counts as nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DayTotals {
    pub scenes: usize,
    pub eighths: u64,
    pub prestop_s: u64,
    /// The scenes' planned time and the free lines' minutes.
    pub planned_min: u64,
    /// The free lines' minutes alone.
    pub free_min: u64,
}

/// The register's entries that stand on no day of `schedule`, in register order.
pub fn unscheduled<'a>(schedule: &Schedule, scenes: &'a [Scene]) -> Vec<&'a Scene> {
    let on_days: HashSet<&str> = schedule.scheduled().collect();

    scenes
        .iter()
        .filter(|s| !on_days.contains(s.id.as_str()))
        .collect()
}

/// The totals of `day`; skipped are a scene struck from the book and a strip whose scene has no
/// facts (gone from the register).
pub fn day_totals(day: &ShootDay, facts: &[SceneFacts]) -> DayTotals {
    let mut totals = DayTotals::default();

    for id in day.scenes() {
        let Some(scene) = facts.iter().find(|f| f.id == id) else {
            continue;
        };
        if scene.book == BookState::NotInBook {
            continue;
        }
        totals.scenes += 1;
        totals.eighths += u64::from(scene.eighths);
        totals.prestop_s += u64::from(scene.prestop_s.unwrap_or(0));
        totals.planned_min += u64::from(scene.planned_min.unwrap_or(0));
    }
    let lines = day.strips.iter().filter_map(Strip::line);
    totals.free_min = lines.map(|(_, l)| u64::from(l.minutes.unwrap_or(0))).sum();
    totals.planned_min += totals.free_min;

    totals
}

/// Each day's number as a shooting day, counted from 1; none for a day without shooting.
pub fn shoot_numbers(schedule: &Schedule) -> Vec<Option<usize>> {
    let mut next = 0;

    schedule
        .days
        .iter()
        .map(|day| {
            day.kind.is_shoot().then(|| {
                next += 1;
                next
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use klappe_model::{DayKind, FreeLine, FIRST_UNIT};

    use super::*;

    fn day(scenes: &[&str]) -> ShootDay {
        let mut strips: Vec<Strip> = scenes
            .iter()
            .map(|s| Strip::Scene {
                scene: s.to_string(),
            })
            .collect();
        strips.push(Strip::Break(FreeLine::default()));

        ShootDay {
            id: "d".into(),
            date: None,
            kind: DayKind::Shoot,
            unit: FIRST_UNIT,
            strips,
        }
    }

    fn facts(id: &str, eighths: u32, prestop_s: Option<u32>) -> SceneFacts {
        SceneFacts {
            id: id.into(),
            book: BookState::InBook,
            eighths,
            prestop_s,
            planned_min: Some(30),
            characters: Vec::new(),
        }
    }

    /// Scenes on no day keep the register's order.
    #[test]
    fn unscheduled_keeps_register_order() {
        let scenes: Vec<Scene> = ["1", "2", "3", "4"]
            .into_iter()
            .map(|id| Scene {
                id: id.into(),
                ..Scene::default()
            })
            .collect();
        let schedule = Schedule {
            id: "s".into(),
            name: "A".into(),
            days: vec![day(&["3", "1"])],
        };

        let ids: Vec<&str> = unscheduled(&schedule, &scenes)
            .iter()
            .map(|s| s.id.as_str())
            .collect();

        assert_eq!(ids, ["2", "4"]);
    }

    /// Lengths add up; a missing pre-stop counts as 0, a gone scene not at all.
    #[test]
    fn totals_add_the_scenes() {
        let facts = [facts("1", 9, Some(60)), facts("2", 3, None)];

        let totals = day_totals(&day(&["1", "2", "gone"]), &facts);

        assert_eq!(
            totals,
            DayTotals {
                scenes: 2,
                eighths: 12,
                prestop_s: 60,
                planned_min: 60,
                free_min: 0,
            }
        );
    }

    /// A scene struck from the book stays on its strip and counts for nothing.
    #[test]
    fn totals_skip_struck_scenes() {
        let struck = SceneFacts {
            book: BookState::NotInBook,
            ..facts("2", 3, Some(40))
        };

        let totals = day_totals(&day(&["1", "2"]), &[facts("1", 9, Some(60)), struck]);

        let sums = [totals.eighths, totals.prestop_s, totals.planned_min];
        assert_eq!((totals.scenes, sums), (1, [9, 60, 30]));
    }

    /// Sums past `u32::MAX` are kept whole.
    #[test]
    fn totals_do_not_overflow() {
        let big = |id| SceneFacts {
            planned_min: Some(u32::MAX),
            ..facts(id, u32::MAX, Some(u32::MAX))
        };
        let one = |id| SceneFacts {
            planned_min: Some(1),
            ..facts(id, 1, Some(1))
        };

        let totals = day_totals(&day(&["1", "2"]), &[big("1"), one("2")]);

        let sum = u64::from(u32::MAX) + 1;
        let sums = [totals.eighths, totals.prestop_s, totals.planned_min];
        assert_eq!(sums, [sum; 3]);
    }

    /// Free lines count into the planned time and are summed apart; a line without a time
    /// counts as nothing.
    #[test]
    fn free_lines_count_into_the_time() {
        let timed = |minutes| {
            Strip::free(
                klappe_model::FreeKind::Rebuild,
                FreeLine {
                    minutes,
                    ..FreeLine::default()
                },
            )
        };
        let mut day = day(&["1"]);
        day.strips
            .extend([timed(Some(45)), timed(None), timed(Some(15))]);

        let totals = day_totals(&day, &[facts("1", 8, None)]);

        assert_eq!((totals.planned_min, totals.free_min), (90, 60));
    }

    /// Days without shooting get no number and do not use one up.
    #[test]
    fn only_shooting_days_are_numbered() {
        let kinds = [
            DayKind::Shoot,
            DayKind::Off,
            DayKind::Travel,
            DayKind::Shoot,
        ];
        let schedule = Schedule {
            id: "s".into(),
            name: "A".into(),
            days: kinds
                .into_iter()
                .map(|kind| ShootDay { kind, ..day(&[]) })
                .collect(),
        };

        assert_eq!(shoot_numbers(&schedule), [Some(1), None, None, Some(2)]);
    }
}
