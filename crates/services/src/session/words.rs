//! The most frequent words of the book (K-77): the text of the scenes cut into words, without
//! filler words, names of characters, numbers and single letters.
//!
//! ```text
//! text ─► words (edge marks off) ─► not filler, name, number ─► count per lower case ─► top 50
//! ```

use std::collections::{HashMap, HashSet};

use klappe_model::Character;

use super::team::fold_name;
use crate::Language;

/// Filler words of stopwords-iso (MIT), see `data/stopwords/LICENSE`.
const FILLER_DE: &str = include_str!("../../data/stopwords/de.txt");
const FILLER_EN: &str = include_str!("../../data/stopwords/en.txt");

/// How many words the table lists.
pub(super) const LIST_LENGTH: usize = 50;
const MIN_LETTERS: usize = 2;
const APOSTROPHE: char = '\'';
const TYPOGRAPHIC_APOSTROPHE: char = '’';

/// A word as it stands in the book, and how often.
struct Counted {
    /// Every spelling with its count, in the order of first appearance.
    spellings: Vec<(String, usize)>,
    total: usize,
}

impl Counted {
    /// The spelling that came most often; the first one wins a tie.
    fn shown(&self) -> &str {
        let mut best = &self.spellings[0];
        for spelling in &self.spellings {
            if spelling.1 > best.1 {
                best = spelling;
            }
        }

        &best.0
    }
}

fn fillers(language: Language) -> HashSet<String> {
    let list = match language {
        Language::German => FILLER_DE,
        Language::English => FILLER_EN,
    };

    list.lines().map(fold_name).collect()
}

/// The words of a name or alias, folded: `Dr. Weber` is `dr` and `weber`.
fn name_words(character: &Character) -> impl Iterator<Item = String> + '_ {
    std::iter::once(&character.name)
        .chain(&character.aliases)
        .flat_map(|n| n.split_whitespace())
        .filter_map(|w| clean(w).map(|w| fold_name(&w)))
}

/// `word` without marks at its edges; a hyphen or apostrophe inside stays. `None` if nothing
/// is left, or it has no letter (a number).
fn clean(word: &str) -> Option<String> {
    let word = word
        .replace(TYPOGRAPHIC_APOSTROPHE, &APOSTROPHE.to_string())
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_owned();

    word.chars().any(char::is_alphabetic).then_some(word)
}

/// The words of `texts` with their counts, most first; the same count in the order of the
/// folded words. The names of `characters` and the filler words of `language` do not count.
pub(super) fn most_frequent(
    texts: &[&str],
    characters: &[Character],
    language: Language,
) -> Vec<(String, usize)> {
    let mut skipped = fillers(language);
    skipped.extend(characters.iter().flat_map(name_words));
    let mut counted: HashMap<String, Counted> = HashMap::new();
    let mut order: Vec<String> = Vec::new();

    for word in texts.iter().flat_map(|t| t.split_whitespace()) {
        let Some(word) = clean(word) else {
            continue;
        };
        if word.chars().count() < MIN_LETTERS || skipped.contains(&fold_name(&word)) {
            continue;
        }

        let key = word.to_lowercase();
        let entry = counted.entry(key.clone()).or_insert_with(|| {
            order.push(key);

            Counted {
                spellings: Vec::new(),
                total: 0,
            }
        });
        entry.total += 1;
        match entry.spellings.iter_mut().find(|s| s.0 == word) {
            Some(spelling) => spelling.1 += 1,
            None => entry.spellings.push((word, 1)),
        }
    }

    let mut words: Vec<(String, usize)> = order
        .iter()
        .map(|key| (counted[key].shown().to_owned(), counted[key].total))
        .collect();
    words.sort_by_cached_key(|(word, total)| (std::cmp::Reverse(*total), fold_name(word)));
    words.truncate(LIST_LENGTH);

    words
}
