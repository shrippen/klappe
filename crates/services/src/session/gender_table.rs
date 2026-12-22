//! Who is in the book by gender (K-62): characters, scenes, replies and words, and the scenes
//! with only women or only men. Funding bodies ask for it. Nothing is said about what is
//! talked about.
//!
//! A character is in a scene when it speaks there or the scene sheet names it.

use klappe_export::ReportTable;
use klappe_model::{Character, Gender};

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
const PAIR: usize = 2;

/// What one row of the table counts.
#[derive(Default, Clone, Copy)]
struct Count {
    figures: usize,
    scenes: usize,
    replies: usize,
    words: usize,
}

impl Session {
    /// The table by gender and the one of the scenes; none when no character in the book
    /// has a gender stated.
    pub(super) fn gender_tables(&self, language: Language) -> Vec<ReportTable> {
        let casts: Vec<Vec<&Character>> = self
            .book_scenes()
            .map(|(entry, scene)| self.scene_figures(entry, scene))
            .collect();
        let stated = |c: &&Character| c.profile.gender.is_some();
        if !casts.iter().flatten().any(stated) {
            return Vec::new();
        }

        vec![
            self.gender_table(&casts, language),
            gender_scene_table(&casts, language),
        ]
    }

    /// A row per gender with a character in the book: each figure with its share. A scene
    /// with several genders counts for each, so the shares of the scenes add up to more.
    fn gender_table(&self, casts: &[Vec<&Character>], language: Language) -> ReportTable {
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
    casts: &[Vec<&Character>],
    replies: &[Reply],
) -> Count {
    let is_one = |c: &Character| c.profile.gender == gender;
    let in_book = |c: &&Character| casts.iter().flatten().any(|f| f.id == c.id);
    let spoken = || replies.iter().filter(|r| is_one(r.character));

    Count {
        figures: characters
            .iter()
            .filter(|c| is_one(c))
            .filter(in_book)
            .count(),
        scenes: casts
            .iter()
            .filter(|cast| cast.iter().any(|c| is_one(c)))
            .count(),
        replies: spoken().count(),
        words: spoken().map(Reply::words).sum(),
    }
}

/// The scenes with two or more women and no man, and the other way round. A scene with a
/// character of no stated gender is neither, as nobody knows; those get a row of their own.
/// Diverse characters count as neither woman nor man.
fn gender_scene_table(casts: &[Vec<&Character>], language: Language) -> ReportTable {
    let t = |k: &str| language.text(k);
    let number_of = |cast: &[&Character], gender: Option<Gender>| {
        cast.iter().filter(|c| c.profile.gender == gender).count()
    };
    let pairs = |one: Gender, other: Gender| {
        casts
            .iter()
            .filter(|cast| number_of(cast, None) == 0)
            .filter(|cast| number_of(cast, Some(one)) >= PAIR)
            .filter(|cast| number_of(cast, Some(other)) == 0)
            .count()
    };
    let unknown = casts
        .iter()
        .filter(|cast| number_of(cast, None) > 0)
        .count();

    let mut rows = vec![
        ("report.scenesWomen", pairs(Gender::Female, Gender::Male)),
        ("report.scenesMen", pairs(Gender::Male, Gender::Female)),
    ];
    if unknown > 0 {
        rows.push(("report.scenesNoGender", unknown));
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
