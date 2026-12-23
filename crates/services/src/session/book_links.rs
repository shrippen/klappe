//! What the project links to each scene of the book: counts of its first plan and the chips
//! of its elements, keyed by the scene's place among the headings of the book (the n-th
//! heading), which survives lines typed above it. The links also keep the headings they were
//! read from, so a surface pairs the headings of its unsaved text with them (`pair`).

use std::collections::HashMap;

use klappe_script::number_key;

use super::scene_book::headings_of;
use super::Session;
use crate::views::{BookLinks, SceneLinks};

impl Session {
    /// The links of every scene of the book that the register holds, for the terminal after
    /// it handed over its text. Selects each entry in turn, which resets its plan to the
    /// first, the playhead to 0, the selected shot, the camera look-through and the edits
    /// token, and selects the entry from before again, so a window that shows a scene must
    /// not call it. The book and the register stay as they are.
    pub fn book_links(&mut self) -> BookLinks {
        let before = self.scene().map(|s| s.id.clone());
        let headings = headings_of(self.script_text());
        let entries: Vec<(String, usize)> = self
            .project()
            .scenes
            .iter()
            .zip(self.heading_lines())
            .filter_map(|(s, line)| {
                let place = headings.iter().position(|h| Some(h.line) == line)?;

                Some((s.id.clone(), place))
            })
            .collect();
        let mut scenes = HashMap::new();

        for (id, place) in entries {
            if self.select_scene(&id).is_err() {
                continue;
            }
            scenes.insert(place, self.scene_links());
        }

        if let Some(id) = before {
            // The entry was there a moment ago; if it is gone nothing is selected to restore.
            let _ = self.select_scene(&id);
        }

        let headings = headings
            .iter()
            .map(|h| HeadingKey::of(&h.text, h.number.as_deref()))
            .collect();

        BookLinks { scenes, headings }
    }

    fn scene_links(&self) -> SceneLinks {
        let counts = self
            .plan()
            .map(|plan| (plan.shots.len(), plan.figures.len()));
        let chips = self
            .script_lines()
            .into_iter()
            .filter(|line| !line.chips.is_empty())
            .map(|line| (line.index, line.chips))
            .collect();

        SceneLinks { counts, chips }
    }
}

/// For each key, how many equal keys stand before it (0 for the first `INT. FLUR`).
fn nth(keys: &[HeadingKey]) -> Vec<usize> {
    let mut seen: HashMap<&HeadingKey, usize> = HashMap::new();

    keys.iter()
        .map(|key| {
            let n = seen.entry(key).or_default();
            *n += 1;
            *n - 1
        })
        .collect()
}

/// What a heading is known by: its number (any case), or its text when it has none.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum HeadingKey {
    Number(String),
    Text(String),
}

impl HeadingKey {
    fn of(heading: &str, number: Option<&str>) -> Self {
        match number {
            Some(n) => Self::Number(number_key(n)),
            None => Self::Text(heading.to_owned()),
        }
    }
}

impl BookLinks {
    /// For each heading of the book as it stands now (text and number, in order), the place
    /// of the scene whose links it shows, so the links follow unsaved edits:
    /// - the scene read at its own place, if that is still the same heading (same number,
    ///   or for an unnumbered heading the same text) and, for a heading the book has more
    ///   than once, the same of them (the second `INT. FLUR` is not the first);
    /// - else the scene read with its number or text at another place, if exactly one heading
    ///   was read so and the book now has it once (a heading typed or deleted above moved it);
    /// - else `None`: a new heading, or one that cannot be told apart.
    ///
    /// Twins are told apart by their order only: of two equal headings in a row, after the
    /// first is deleted the second stands at its place and shows its links until saving.
    pub fn pair(&self, now: &[(&str, Option<&str>)]) -> Vec<Option<usize>> {
        let keys: Vec<HeadingKey> = now.iter().map(|(h, n)| HeadingKey::of(h, *n)).collect();
        let now_nth = nth(&keys);
        let read_nth = nth(&self.headings);
        let mut read_at: HashMap<&HeadingKey, Vec<usize>> = HashMap::new();
        for (place, key) in self.headings.iter().enumerate() {
            read_at.entry(key).or_default().push(place);
        }
        let mut count: HashMap<&HeadingKey, usize> = HashMap::new();
        for key in &keys {
            *count.entry(key).or_default() += 1;
        }

        keys.iter()
            .enumerate()
            .map(|(place, key)| {
                let read = read_at.get(key)?;
                let same = self.headings.get(place) == Some(key)
                    && read_nth.get(place) == now_nth.get(place);
                // Moved: one heading was read with it, and one has it now.
                let moved = read.len() == 1 && count.get(key) == Some(&1);
                let at = match (same, moved) {
                    (true, _) => place,
                    (false, true) => *read.first()?,
                    (false, false) => return None,
                };

                self.scenes.contains_key(&at).then_some(at)
            })
            .collect()
    }

    /// The links of the scene read at this place (see `pair`).
    pub fn get(&self, place: usize) -> Option<&SceneLinks> {
        self.scenes.get(&place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Links read for these headings, at their place.
    fn read(headings: &[(&str, Option<&str>)]) -> BookLinks {
        let keys = headings
            .iter()
            .map(|(h, n)| HeadingKey::of(h, *n))
            .collect();
        let scenes = (0..headings.len())
            .map(|place| (place, SceneLinks::default()))
            .collect();

        BookLinks {
            scenes,
            headings: keys,
        }
    }

    /// A heading typed above keeps the links on their scenes (a number in any case); the new
    /// one has none.
    #[test]
    fn a_typed_heading_moves_the_scenes_below() {
        let links = read(&[
            ("INT. A", Some("11")),
            ("INT. B", Some("12A")),
            ("INT. C", None),
        ]);
        let now = [
            ("INT. A", Some("11")),
            ("INT. NEU", None),
            ("INT. B", Some("12a")),
            ("INT. C", None),
        ];

        assert_eq!(links.pair(&now), [Some(0), None, Some(1), Some(2)]);
    }

    /// A deleted heading: the scenes below move up with their links.
    #[test]
    fn a_deleted_heading_moves_the_scenes_up() {
        let links = read(&[("INT. A", Some("11")), ("INT. B", Some("12"))]);

        assert_eq!(links.pair(&[("INT. B", Some("12"))]), [Some(1)]);
    }

    /// A heading the book has twice now, or read twice, keeps only its own place.
    #[test]
    fn twins_off_their_place_get_none() {
        let links = read(&[("INT. A", Some("11")), ("INT. B", Some("12"))]);
        let now = [
            ("INT. A", Some("11")),
            ("INT. B", Some("12")),
            ("INT. B", Some("12")),
        ];
        assert_eq!(links.pair(&now), [Some(0), Some(1), None]);

        // The first FLUR, now at place 2, is not the second one read there.
        let links = read(&[
            ("INT. FLUR", None),
            ("INT. KÜCHE", None),
            ("INT. FLUR", None),
        ]);
        let now = [
            ("INT. N1", None),
            ("INT. N2", None),
            ("INT. FLUR", None),
            ("INT. KÜCHE", None),
            ("INT. FLUR", None),
        ];
        assert_eq!(links.pair(&now), [None, None, None, Some(1), None]);

        // Unchanged twins keep their own.
        let now = [
            ("INT. FLUR", None),
            ("INT. KÜCHE", None),
            ("INT. FLUR", None),
        ];
        assert_eq!(links.pair(&now), [Some(0), Some(1), Some(2)]);
    }

    /// A heading the register has no scene for gives none, also when one moved.
    #[test]
    fn a_heading_without_a_scene_gets_none() {
        let mut links = read(&[("INT. A", Some("11")), ("INT. B", Some("12"))]);
        links.scenes.remove(&1);
        let now = [
            ("INT. NEU", None),
            ("INT. A", Some("11")),
            ("INT. B", Some("12")),
        ];

        assert_eq!(links.pair(&now), [None, Some(0), None]);
    }
}
