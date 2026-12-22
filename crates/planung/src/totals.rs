//! Unscheduled scenes (DP-04) and the totals of a day (DP-05).

use std::collections::HashSet;

use klappe_model::{Scene, Schedule, ShootDay};

use crate::SceneFacts;

/// The sums of a shooting day's scenes; a value a scene lacks counts as nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DayTotals {
    pub scenes: usize,
    pub eighths: u64,
    pub prestop_s: u64,
    pub planned_min: u64,
}

/// The register's entries that stand on no day of `schedule`, in register order.
pub fn unscheduled<'a>(schedule: &Schedule, scenes: &'a [Scene]) -> Vec<&'a Scene> {
    let on_days: HashSet<&str> = schedule.scheduled().collect();

    scenes
        .iter()
        .filter(|s| !on_days.contains(s.id.as_str()))
        .collect()
}

/// The totals of `day`; a strip whose scene has no facts (gone from the register) is skipped.
pub fn day_totals(day: &ShootDay, facts: &[SceneFacts]) -> DayTotals {
    let mut totals = DayTotals::default();

    for id in day.scenes() {
        let Some(scene) = facts.iter().find(|f| f.id == id) else {
            continue;
        };
        totals.scenes += 1;
        totals.eighths += u64::from(scene.eighths);
        totals.prestop_s += u64::from(scene.prestop_s.unwrap_or(0));
        totals.planned_min += u64::from(scene.planned_min.unwrap_or(0));
    }

    totals
}

#[cfg(test)]
mod tests {
    use klappe_model::{Strip, FIRST_UNIT};

    use super::*;

    fn day(scenes: &[&str]) -> ShootDay {
        let mut strips: Vec<Strip> = scenes
            .iter()
            .map(|s| Strip::Scene {
                scene: s.to_string(),
            })
            .collect();
        strips.push(Strip::Break {
            note: "Mittag".into(),
        });

        ShootDay {
            id: "d".into(),
            date: None,
            unit: FIRST_UNIT,
            strips,
        }
    }

    fn facts(id: &str, eighths: u32, prestop_s: Option<u32>) -> SceneFacts {
        SceneFacts {
            id: id.into(),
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
            }
        );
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
}
