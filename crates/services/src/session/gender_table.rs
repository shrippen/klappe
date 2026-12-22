//! Who is in the book by gender (K-62): characters, scenes, replies and words, and the scenes
//! with only women or only men. Funding bodies ask for it. Nothing is said about what is
//! talked about.
//!
//! A character is in a scene when it speaks there or the scene sheet names it.

use klappe_export::ReportTable;
use klappe_model::{same_character_name, Character, Gender};
use klappe_script::Element;

use super::{share_text, Reply, Session};
use crate::Language;

/// The rows in their order; `None` is a character without a stated gender.
const ROWS: [Option<Gender>; 4] = [
    Some(Gender::Female),
    Some(Gender::Male),
    Some(Gender::Diverse),
    None,
];

/// A scene counts for women (or men) with at least this many of them and none of the other.
const PAIR: u32 = 2;

/// What one row of the table counts.
#[derive(Default, Clone, Copy)]
struct Count {
    figures: usize,
    scenes: usize,
    replies: usize,
    words: usize,
}

/// Who is in one scene.
struct Cast<'a> {
    figures: Vec<&'a Character>,
    /// A cue names nobody the project knows: the question about the name is still open.
    open_name: bool,
}

impl Cast<'_> {
    /// The people of `gender`; a group is as many as it counts.
    fn people(&self, gender: Gender) -> u32 {
        self.figures
            .iter()
            .filter(|c| c.profile.gender == Some(gender))
            .map(|c| c.group.unwrap_or(1))
            .sum()
    }

    /// Someone is in the scene whose gender nobody stated.
    fn is_unclear(&self) -> bool {
        self.open_name || self.figures.iter().any(|c| c.profile.gender.is_none())
    }
}

impl Session {
    /// The table by gender and the one of the scenes; none when no character in the book
    /// has a gender stated.
    pub(super) fn gender_tables(&self, language: Language) -> Vec<ReportTable> {
        let casts: Vec<Cast> = self
            .book_scenes()
            .map(|(entry, scene)| Cast {
                figures: self.scene_figures(entry, scene),
                open_name: self.has_open_name(entry),
            })
            .collect();
        let stated = |c: &&Character| c.profile.gender.is_some();
        if !casts.iter().flat_map(|c| &c.figures).any(stated) {
            return Vec::new();
        }

        vec![
            self.gender_table(&casts, language),
            gender_scene_table(&casts, language),
        ]
    }

    /// Whether a cue in the scene at `entry` is neither a character nor marked as none.
    fn has_open_name(&self, entry: usize) -> bool {
        let scenes = self.script.scenes();
        let Some(view) = self.book_scene_of(entry).and_then(|b| scenes.get(b)) else {
            return false;
        };
        let is_known = |cue: &str| {
            let project = &self.project;
            let not_figures = &project.not_figures;

            project.characters.iter().any(|c| c.is_called(cue))
                || not_figures.iter().any(|n| same_character_name(n, cue))
        };

        view.elements
            .iter()
            .any(|e| matches!(e, Element::Character { name, .. } if !is_known(name)))
    }

    /// A row per gender with a character in the book: each figure with its share. A scene
    /// with several genders counts for each, so the shares of the scenes add up to more.
    fn gender_table(&self, casts: &[Cast], language: Language) -> ReportTable {
        let t = |k: &str| language.text(k);
        let replies = self.replies();
        let counts = ROWS.map(|gender| count_of(gender, &self.project.characters, casts, &replies));
        let figures = counts.iter().map(|c| c.figures).sum();
        let words = counts.iter().map(|c| c.words).sum();

        let rows = ROWS
            .iter()
            .zip(counts)
            .filter(|(_, count)| count.figures > 0)
            .map(|(gender, count)| {
                let name = match gender {
                    Some(g) => t(&format!("role.gender.{}", g.name())),
                    None => t("report.noGender"),
                };
                let cells = [
                    (count.figures, figures),
                    (count.scenes, casts.len()),
                    (count.replies, replies.len()),
                    (count.words, words),
                ]
                .into_iter()
                .flat_map(|(part, whole)| [part.to_string(), share_text(part, whole, language)]);

                std::iter::once(name).chain(cells).collect()
            })
            .collect();

        let columns = [
            "report.figures",
            "report.scenes",
            "report.replies",
            "report.words",
        ]
        .into_iter()
        .flat_map(|key| [t(key), t("report.shareOf").replace("{what}", &t(key))]);

        ReportTable {
            title: t("report.statGender"),
            head: std::iter::once(t("role.gender")).chain(columns).collect(),
            rows,
        }
    }
}

/// The figures of the characters of one gender. Characters that are in no scene of the book
/// do not count.
fn count_of(
    gender: Option<Gender>,
    characters: &[Character],
    casts: &[Cast],
    replies: &[Reply],
) -> Count {
    let is_one = |c: &Character| c.profile.gender == gender;
    let in_book = |c: &&Character| casts.iter().flat_map(|k| &k.figures).any(|f| f.id == c.id);
    let spoken = || replies.iter().filter(|r| is_one(r.character));

    Count {
        figures: characters
            .iter()
            .filter(|c| is_one(c))
            .filter(in_book)
            .count(),
        scenes: casts
            .iter()
            .filter(|cast| cast.figures.iter().any(|c| is_one(c)))
            .count(),
        replies: spoken().count(),
        words: spoken().map(Reply::words).sum(),
    }
}

/// The scenes with two or more women and no man, and the other way round. A scene with a
/// character of no stated gender, or a name that is no character yet, is neither, as nobody
/// knows; those get a row of their own. Diverse characters count as neither woman nor man.
fn gender_scene_table(casts: &[Cast], language: Language) -> ReportTable {
    let t = |k: &str| language.text(k);
    let pairs = |one: Gender, other: Gender| {
        casts
            .iter()
            .filter(|cast| !cast.is_unclear())
            .filter(|cast| cast.people(one) >= PAIR && cast.people(other) == 0)
            .count()
    };
    let unclear = casts.iter().filter(|cast| cast.is_unclear()).count();

    let mut rows = vec![
        ("report.scenesWomen", pairs(Gender::Female, Gender::Male)),
        ("report.scenesMen", pairs(Gender::Male, Gender::Female)),
    ];
    if unclear > 0 {
        rows.push(("report.scenesNoGender", unclear));
    }

    ReportTable {
        title: t("report.statGenderScenes"),
        head: vec![t("report.measure"), t("report.value")],
        rows: rows
            .into_iter()
            .map(|(key, count)| vec![t(key), count.to_string()])
            .collect(),
    }
}
