//! The days of a version split anew, the strips in their order (N-05).
//!
//! ```text
//! before  Mo 1 [a b c]  Tu 2 (off)  We 3 [d]
//! 2/day   Mo 1 [a b]    Tu 2 (off)  We 3 [c d]
//! 1/day   Mo 1 [a]      Tu 2 (off)  We 3 [b]  Th 4 [c]  Fr 5 [d]
//! ```
//!
//! Shooting days are filled in order and keep date and id; further ones follow the last date,
//! leaving out days off and travel days (and weekends on request); surplus ones go. Days
//! without shooting stay as they are. Each unit is split on its own.

use std::collections::HashSet;

use klappe_model::{free_random_id, DayKind, IdCase, ShootDay, Strip};

use crate::date::{is_weekend, next_date};
use crate::split::{split, Limit};
use crate::SceneFacts;

/// Whether new dates leave out Saturday and Sunday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekends {
    Skip,
    Shoot,
}

/// The days after the split.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Relaid {
    pub days: Vec<ShootDay>,
    /// Scenes counted with the fallback.
    pub without_length: Vec<String>,
    /// Scenes longer than a day alone.
    pub oversize: Vec<String>,
    /// Scenes struck from the book, counted as nothing.
    pub struck: Vec<String>,
}

/// `days` with the strips of the shooting days on days of at most `limit`. A unit without any
/// strip keeps its days.
pub fn relay(days: &[ShootDay], facts: &[SceneFacts], limit: Limit, weekends: Weekends) -> Relaid {
    let mut out = Relaid {
        days: days.to_vec(),
        ..Relaid::default()
    };
    let mut units: Vec<u8> = days
        .iter()
        .filter(|d| d.kind.is_shoot())
        .map(|d| d.unit)
        .collect();
    units.sort_unstable();
    units.dedup();

    for unit in units {
        relay_unit(&mut out, (unit, weekends), facts, limit);
    }

    out
}

fn relay_unit(out: &mut Relaid, unit: (u8, Weekends), facts: &[SceneFacts], limit: Limit) {
    let (unit, weekends) = unit;
    let own = |d: &ShootDay| d.unit == unit && d.kind.is_shoot();
    let strips: Vec<Strip> = out
        .days
        .iter()
        .filter(|d| own(d))
        .flat_map(|d| d.strips.clone())
        .collect();
    if strips.is_empty() {
        return;
    }
    let found = split(&strips, facts, limit);
    out.without_length.extend(found.without_length);
    out.oversize.extend(found.oversize);
    out.struck.extend(found.struck);

    let last_date = out
        .days
        .iter()
        .filter(|d| own(d))
        .filter_map(|d| d.date.clone())
        .max();
    let mut chunks = found.days.into_iter();
    let mut at = 0;
    let mut after = 0;
    while at < out.days.len() {
        if !own(&out.days[at]) {
            at += 1;
            continue;
        }
        let Some(chunk) = chunks.next() else {
            out.days.remove(at);
            continue;
        };
        out.days[at].strips = chunk;
        at += 1;
        after = at;
    }

    append(out, (unit, weekends), (after, last_date), chunks.collect());
}

/// New days for `chunks`, dated on from `last_date`, placed by date behind index `after`.
fn append(
    out: &mut Relaid,
    (unit, weekends): (u8, Weekends),
    (mut after, last_date): (usize, Option<String>),
    chunks: Vec<Vec<Strip>>,
) {
    let free: HashSet<String> = out
        .days
        .iter()
        .filter(|d| d.unit == unit && !d.kind.is_shoot())
        .filter_map(|d| d.date.clone())
        .collect();
    let mut date = last_date;

    for strips in chunks {
        date = date.and_then(|last| {
            let mut next = next_date(&last)?;
            while free.contains(&next) || (weekends == Weekends::Skip && is_weekend(&next)) {
                next = next_date(&next)?;
            }
            Some(next)
        });
        // Days off dated before the new day stay before it.
        while let Some(found) = out.days.get(after).and_then(|d| d.date.as_ref()) {
            if date.as_ref().is_none_or(|new| found > new) {
                break;
            }
            after += 1;
        }
        let id = free_random_id(out.days.iter().map(|d| d.id.as_str()), IdCase::Exact);
        let day = ShootDay {
            id,
            date: date.clone(),
            kind: DayKind::Shoot,
            unit,
            strips,
        };
        out.days.insert(after, day);
        after += 1;
    }
}

#[cfg(test)]
mod tests {
    use klappe_model::{DayMeasure, FIRST_UNIT};

    use super::*;

    fn day(id: &str, date: Option<&str>, kind: DayKind, scenes: &[&str]) -> ShootDay {
        ShootDay {
            id: id.into(),
            date: date.map(str::to_owned),
            kind,
            unit: FIRST_UNIT,
            strips: scenes
                .iter()
                .map(|s| Strip::Scene {
                    scene: s.to_string(),
                })
                .collect(),
        }
    }

    fn per_day(max: u64) -> Limit {
        Limit {
            measure: DayMeasure::Scenes,
            max,
        }
    }

    /// Date and scenes of each day.
    fn shown(days: &[ShootDay]) -> Vec<(String, String)> {
        days.iter()
            .map(|d| {
                let date = d.date.clone().unwrap_or_default();
                (date, d.scenes().collect())
            })
            .collect()
    }

    fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
        of.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    /// 2027-03-05 is a Friday.
    #[test]
    fn more_days_follow_the_last_date_over_days_off() {
        let days = [
            day("1", Some("2027-03-04"), DayKind::Shoot, &["a", "b", "c"]),
            day("2", Some("2027-03-05"), DayKind::Shoot, &["d"]),
            day("o", Some("2027-03-08"), DayKind::Off, &[]),
        ];

        let relaid = relay(&days, &[], per_day(1), Weekends::Skip);

        assert_eq!(
            shown(&relaid.days),
            pairs(&[
                ("2027-03-04", "a"),
                ("2027-03-05", "b"),
                ("2027-03-08", ""),
                ("2027-03-09", "c"),
                ("2027-03-10", "d"),
            ])
        );
        assert_eq!(relaid.days[0].id, "1");

        let weekend = relay(&days, &[], per_day(1), Weekends::Shoot);
        assert_eq!(weekend.days[2].date.as_deref(), Some("2027-03-06"));
    }

    #[test]
    fn surplus_days_go_and_days_off_stay() {
        let days = [
            day("1", None, DayKind::Shoot, &["a"]),
            day("o", None, DayKind::Travel, &["x"]),
            day("2", None, DayKind::Shoot, &["b"]),
            day("3", None, DayKind::Shoot, &[]),
        ];

        let relaid = relay(&days, &[], per_day(5), Weekends::Skip);

        assert_eq!(shown(&relaid.days), pairs(&[("", "ab"), ("", "x")]));
    }

    #[test]
    fn a_unit_is_split_on_its_own() {
        let second = ShootDay {
            unit: 2,
            ..day("2", None, DayKind::Shoot, &["c", "d"])
        };
        let days = [day("1", None, DayKind::Shoot, &["a", "b"]), second];

        let relaid = relay(&days, &[], per_day(1), Weekends::Skip);

        let units: Vec<u8> = relaid.days.iter().map(|d| d.unit).collect();
        assert_eq!(units, [1, 1, 2, 2]);
    }

    #[test]
    fn days_without_strips_stay() {
        let days = [day("1", None, DayKind::Shoot, &[])];

        assert_eq!(relay(&days, &[], per_day(1), Weekends::Skip).days, days);
    }
}
