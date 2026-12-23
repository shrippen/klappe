//! Scenes in the order of several keys, one after another (N-03).
//!
//! ```text
//! keys: place, setting
//! 1 HOF EXT ─┐        3 BURG INT
//! 2 HOF INT  ├─────►  2 HOF  INT
//! 3 BURG INT ┘        1 HOF  EXT
//! ```

use std::cmp::Ordering;

use klappe_model::SortKey;

/// Inside before outside; a heading that says neither comes last.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Interior,
    Exterior,
    Both,
    #[default]
    Unknown,
}

/// Day, then other times by their word, then night; none comes last.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Light {
    Day,
    Other(String),
    Night,
    #[default]
    Unknown,
}

/// What a scene is sorted by. A place is the key of its name, compared as it is; an empty one
/// or an empty cast comes last.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SortFacts {
    pub id: String,
    pub shooting_place: String,
    pub script_place: String,
    pub side: Side,
    pub light: Light,
    /// Cast numbers, ascending.
    pub cast: Vec<u32>,
}

/// The ids of `scenes`, given in book order, sorted by `keys`; equal ones keep their order.
pub fn sorted(scenes: &[SortFacts], keys: &[SortKey]) -> Vec<String> {
    let mut order: Vec<(usize, &SortFacts)> = scenes.iter().enumerate().collect();
    order.sort_by(|a, b| {
        keys.iter()
            .map(|key| compare(*key, *a, *b))
            .find(|found| found.is_ne())
            .unwrap_or(Ordering::Equal)
    });

    order.into_iter().map(|(_, s)| s.id.clone()).collect()
}

fn compare(key: SortKey, (i, a): (usize, &SortFacts), (j, b): (usize, &SortFacts)) -> Ordering {
    let named = |x: &str, y: &str| (x.is_empty(), x).cmp(&(y.is_empty(), y));

    match key {
        SortKey::ShootingPlace => named(&a.shooting_place, &b.shooting_place),
        SortKey::ScriptPlace => named(&a.script_place, &b.script_place),
        SortKey::Setting => a.side.cmp(&b.side),
        SortKey::Time => a.light.cmp(&b.light),
        SortKey::Cast => (a.cast.is_empty(), &a.cast).cmp(&(b.cast.is_empty(), &b.cast)),
        SortKey::Book => i.cmp(&j),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(id: &str, place: &str, side: Side) -> SortFacts {
        SortFacts {
            id: id.into(),
            shooting_place: place.into(),
            side,
            ..SortFacts::default()
        }
    }

    /// The second key orders within the first; equal scenes keep book order.
    #[test]
    fn keys_apply_one_after_another() {
        let scenes = [
            scene("1", "HOF", Side::Exterior),
            scene("2", "", Side::Interior),
            scene("3", "HOF", Side::Interior),
            scene("4", "BURG", Side::Exterior),
            scene("5", "HOF", Side::Exterior),
        ];

        let ids = sorted(&scenes, &[SortKey::ShootingPlace, SortKey::Setting]);

        assert_eq!(ids, ["4", "3", "1", "5", "2"]);
    }

    #[test]
    fn without_keys_the_book_order_stays() {
        let scenes = [scene("b", "Z", Side::Both), scene("a", "A", Side::Interior)];

        assert_eq!(sorted(&scenes, &[]), ["b", "a"]);
        assert_eq!(sorted(&scenes, &[SortKey::Book]), ["b", "a"]);
    }

    /// Day, other times, night, none; cast numbers compare in order, no cast last.
    #[test]
    fn times_and_cast_have_an_order() {
        let timed = |id: &str, light, cast: &[u32]| SortFacts {
            id: id.into(),
            light,
            cast: cast.to_vec(),
            ..SortFacts::default()
        };
        let scenes = [
            timed("none", Light::Unknown, &[]),
            timed("night", Light::Night, &[2]),
            timed("dusk", Light::Other("ABEND".into()), &[1, 3]),
            timed("day", Light::Day, &[1, 2]),
        ];

        assert_eq!(
            sorted(&scenes, &[SortKey::Time]),
            ["day", "dusk", "night", "none"]
        );
        assert_eq!(
            sorted(&scenes, &[SortKey::Cast]),
            ["day", "dusk", "night", "none"]
        );
    }
}
