//! Who and what a shooting day needs and cannot have (N-51).
//!
//! ```text
//! scene ─► shooting location ──┐
//!       └► figures ─► fixed cast ─┴─► Needs ──(date of the day)──► BlockedRow
//! ```
//!
//! A person's title never enters a `BlockedRow`: it is confidential (D-74).

use std::collections::HashMap;

use klappe_model::{Blocked, BookState};
use klappe_planung::SceneFacts;

use super::Session;
use crate::scene_location;
use crate::views::{BlockedKind, BlockedRow};

/// One location or person a scene needs, with their blocked times.
pub(super) struct Need<'a> {
    kind: BlockedKind,
    name: &'a str,
    times: &'a [Blocked],
}

/// The needs of every register entry, by scene id.
pub(super) type Needs<'a> = HashMap<&'a str, Vec<Need<'a>>>;

impl Session {
    /// What each scene needs that has blocked times: where it is shot and the fixed cast of
    /// its figures.
    pub(super) fn needs(&self, facts: &[SceneFacts]) -> Needs<'_> {
        let places = scene_location::places_of(&self.places, &self.project.scenes);
        let team = &self.project.team;
        let person = |character: &String| {
            let id = team.casting(character)?.fixed.as_deref()?;
            let times = team.blocked.get(id)?;

            Some(Need {
                kind: BlockedKind::Person,
                name: &team.person(id)?.name,
                times,
            })
        };

        let entries = self.project.scenes.iter().zip(places).zip(facts);
        entries
            // A struck scene is not shot: nothing blocked concerns it.
            .filter(|((scene, _), _)| scene.state == BookState::InBook)
            .map(|((scene, place), fact)| {
                let location = scene_location::shot_at(&self.project, scene, place)
                    .filter(|l| !l.blocked.is_empty())
                    .map(|l| Need {
                        kind: BlockedKind::Location,
                        name: &l.name,
                        times: &l.blocked,
                    });
                let needs = location
                    .into_iter()
                    .chain(fact.characters.iter().filter_map(person))
                    .collect();

                (scene.id.as_str(), needs)
            })
            .collect()
    }
}

/// The rows of those of `needs` blocked on `date`, each once.
pub(super) fn blocked_on(needs: &[Need], date: &str) -> Vec<BlockedRow> {
    let mut rows = Vec::new();

    for need in needs {
        for time in need.times.iter().filter(|t| t.covers(date)) {
            let title = match need.kind {
                BlockedKind::Location => time.title.clone(),
                BlockedKind::Person => String::new(),
            };
            add_once(
                &mut rows,
                BlockedRow {
                    kind: need.kind,
                    name: need.name.to_owned(),
                    title,
                    start: time.start.clone().unwrap_or_default(),
                    end: time.end.clone().unwrap_or_default(),
                },
            );
        }
    }

    rows
}

/// Appends `row` unless it is there: two roles of one person, two scenes at one place.
pub(super) fn add_once(rows: &mut Vec<BlockedRow>, row: BlockedRow) {
    if !rows.contains(&row) {
        rows.push(row);
    }
}
