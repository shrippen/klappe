//! Strips split into days (N-05): a day takes strips until the next would pass its limit.
//!
//! ```text
//! limit 2 scenes:  A  B │ [lunch] C  D │ E
//!                          └ a free line stays with the strip that follows it,
//!                            so does a scene struck from the book
//! ```

use std::collections::HashMap;

use klappe_model::{BookState, DayMeasure, Strip};

use crate::SceneFacts;

/// What a scene without the value counts as.
const FALLBACK_PLANNED_MIN: u64 = 30;
const FALLBACK_PRESTOP_S: u64 = 30;
const FALLBACK_EIGHTHS: u64 = 1;

/// The most one day takes: scenes, minutes, seconds or eighths, as the measure says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit {
    pub measure: DayMeasure,
    pub max: u64,
}

/// What the strips become.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Split {
    pub days: Vec<Vec<Strip>>,
    /// Scenes counted with the fallback.
    pub without_length: Vec<String>,
    /// Scenes longer than a day alone.
    pub oversize: Vec<String>,
    /// Scenes struck from the book, counted as nothing.
    pub struck: Vec<String>,
}

/// What a scene without the value counts as, in the measure's unit; none where no scene lacks
/// it.
pub fn fallback(measure: DayMeasure) -> Option<u64> {
    match measure {
        DayMeasure::Scenes => None,
        DayMeasure::Planned => Some(FALLBACK_PLANNED_MIN),
        DayMeasure::Prestop => Some(FALLBACK_PRESTOP_S),
        DayMeasure::Pages => Some(FALLBACK_EIGHTHS),
    }
}

/// `strips` in their order on days of at most `limit`. A scene longer than that has a day of
/// its own; free lines after the last scene stay with it.
pub fn split(strips: &[Strip], facts: &[SceneFacts], limit: Limit) -> Split {
    let known: HashMap<&str, &SceneFacts> = facts.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut out = Split::default();
    let mut day = Vec::new();
    let mut load = 0;
    let mut waiting = Vec::new();
    let mut waiting_load = 0;

    for strip in strips {
        let Some(id) = strip.scene() else {
            waiting_load += line_load(strip, limit.measure);
            waiting.push(strip.clone());
            continue;
        };
        let found = known.get(id);
        // A scene struck from the book waits like a free line and takes nothing.
        if found.is_some_and(|f| f.book == BookState::NotInBook) {
            out.struck.push(id.to_owned());
            waiting.push(strip.clone());
            continue;
        }

        // A scene gone from the register is still a scene to count, but has no time.
        let own = match found {
            Some(found) => scene_load(found, limit.measure, &mut out),
            None => u64::from(limit.measure == DayMeasure::Scenes),
        };
        if own > limit.max {
            out.oversize.push(id.to_owned());
        }
        let block = waiting_load + own;
        if !day.is_empty() && load + block > limit.max {
            out.days.push(std::mem::take(&mut day));
            load = 0;
        }
        load += block;
        waiting_load = 0;
        day.append(&mut waiting);
        day.push(strip.clone());
    }

    day.append(&mut waiting);
    if !day.is_empty() {
        out.days.push(day);
    }

    out
}

/// What a scene takes of a day; one without the value is noted in `out`.
fn scene_load(scene: &SceneFacts, measure: DayMeasure, out: &mut Split) -> u64 {
    let value = match measure {
        DayMeasure::Scenes => return 1,
        DayMeasure::Planned => scene.planned_min,
        DayMeasure::Prestop => scene.prestop_s,
        DayMeasure::Pages => Some(scene.eighths).filter(|e| *e > 0),
    };

    match value {
        Some(value) => u64::from(value),
        None => {
            out.without_length.push(scene.id.clone());
            fallback(measure).unwrap_or(0)
        }
    }
}

/// A free line takes time of the day, nothing else.
fn line_load(strip: &Strip, measure: DayMeasure) -> u64 {
    if measure != DayMeasure::Planned {
        return 0;
    }

    strip
        .line()
        .and_then(|(_, line)| line.minutes)
        .map_or(0, u64::from)
}

#[cfg(test)]
mod tests {
    use klappe_model::{FreeKind, FreeLine};

    use super::*;

    fn scene(id: &str) -> Strip {
        Strip::Scene { scene: id.into() }
    }

    fn pause(minutes: u32) -> Strip {
        Strip::free(
            FreeKind::Break,
            FreeLine {
                minutes: Some(minutes),
                ..FreeLine::default()
            },
        )
    }

    fn facts(id: &str, value: Option<u32>) -> SceneFacts {
        SceneFacts {
            id: id.into(),
            book: BookState::InBook,
            eighths: value.unwrap_or(0),
            prestop_s: value,
            planned_min: value,
            characters: Vec::new(),
        }
    }

    /// The scene ids per day, a free line as `-`.
    fn days(split: &Split) -> Vec<String> {
        split
            .days
            .iter()
            .map(|d| d.iter().map(|s| s.scene().unwrap_or("-")).collect())
            .collect()
    }

    fn run(values: &[Option<u32>], measure: DayMeasure, max: u64) -> Split {
        let ids = ["a", "b", "c", "d", "e"];
        let facts: Vec<SceneFacts> = ids.iter().zip(values).map(|(i, v)| facts(i, *v)).collect();
        let strips: Vec<Strip> = facts.iter().map(|f| scene(&f.id)).collect();

        split(&strips, &facts, Limit { measure, max })
    }

    #[test]
    fn scenes_are_counted() {
        let split = run(&[None; 5], DayMeasure::Scenes, 2);

        assert_eq!(days(&split), ["ab", "cd", "e"]);
        assert!(split.without_length.is_empty());
    }

    /// A day filled to the limit holds; one more unit starts the next, in every timed measure.
    #[test]
    fn a_day_is_full_at_its_limit() {
        for measure in [DayMeasure::Planned, DayMeasure::Prestop, DayMeasure::Pages] {
            let split = run(&[Some(60), Some(40), Some(61), Some(40)], measure, 100);

            assert_eq!(days(&split), ["ab", "c", "d"], "{measure:?}");
            assert!(split.oversize.is_empty());
        }
    }

    #[test]
    fn a_scene_longer_than_a_day_has_its_own() {
        let split = run(&[Some(10), Some(300), Some(10)], DayMeasure::Planned, 100);

        assert_eq!(days(&split), ["a", "b", "c"]);
        assert_eq!(split.oversize, ["b"]);
    }

    #[test]
    fn a_missing_value_counts_as_the_fallback() {
        let split = run(&[None, None, None], DayMeasure::Planned, 60);

        assert_eq!(days(&split), ["ab", "c"]);
        assert_eq!(split.without_length, ["a", "b", "c"]);

        let pages = run(&[None, None, None], DayMeasure::Pages, 2);
        assert_eq!(days(&pages), ["ab", "c"]);
    }

    /// A line goes to the day of the strip after it; its time counts there.
    #[test]
    fn free_lines_stay_with_the_next_strip() {
        let facts = [facts("a", Some(50)), facts("b", Some(50))];
        let strips = [scene("a"), pause(30), scene("b"), pause(30)];
        let of = |measure, max| split(&strips, &facts, Limit { measure, max });

        assert_eq!(days(&of(DayMeasure::Planned, 100)), ["a", "-b-"]);
        assert_eq!(days(&of(DayMeasure::Scenes, 1)), ["a", "-b-"]);
        assert_eq!(days(&of(DayMeasure::Planned, 130)), ["a-b-"]);
    }

    #[test]
    fn many_scenes_keep_their_order() {
        let facts: Vec<SceneFacts> = (0..300).map(|n| facts(&n.to_string(), Some(20))).collect();
        let strips: Vec<Strip> = facts.iter().map(|f| scene(&f.id)).collect();

        let split = split(
            &strips,
            &facts,
            Limit {
                measure: DayMeasure::Planned,
                max: 600,
            },
        );

        assert_eq!(split.days.len(), 10);
        let kept: Vec<Strip> = split.days.into_iter().flatten().collect();
        assert_eq!(kept, strips);
    }
}
