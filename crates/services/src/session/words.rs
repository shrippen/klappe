//! The most frequent words of the book (K-77): the text of the scenes cut into words, without
//! filler words, names of characters, numbers and single letters.
//!
//! ```text
//! text ─► words (edge marks off) ─► not filler, name, number ─► count per lower case ─► top 50
//!
//! Fillers and names are compared in lower case, so `schön` is no `schon`; the order of a tie
//! folds the umlauts.
//! ```

use std::collections::{HashMap, HashSet};

use klappe_model::Character;

use super::team::fold_name;
use crate::Language;

/// Filler words of stopwords-iso (MIT), see `data/stopwords/LICENSE`.
const FILLER_DE: &str = include_str!("../../data/stopwords/de.txt");
const FILLER_EN: &str = include_str!("../../data/stopwords/en.txt");

/// How many words the table lists.
const LIST_LENGTH: usize = 50;
const MIN_LETTERS: usize = 2;
const APOSTROPHE: char = '\'';
const TYPOGRAPHIC_APOSTROPHE: char = '’';
/// What follows a name in its genitive: `Bob's`, `Bobs`.
const GENITIVES: [&str; 2] = ["'s", "s"];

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

    list.lines().map(str::to_owned).collect()
}

/// `word` in lower case with ß as ss, as a cue in capitals writes it: `Strauß` and `STRAUSS`
/// are both `strauss`.
fn name_key(word: &str) -> String {
    word.to_lowercase().replace('ß', "ss")
}

/// The keys of the words of a name or alias: `Dr. Weber` is `dr` and `weber`.
fn name_words(character: &Character) -> impl Iterator<Item = String> + '_ {
    std::iter::once(&character.name)
        .chain(&character.aliases)
        .flat_map(|n| n.split_whitespace())
        .filter_map(|w| clean(w).map(|w| name_key(&w)))
}

/// Whether the lower case `word` is a name, or a name with a genitive.
fn is_name(word: &str, names: &HashSet<String>) -> bool {
    let word = name_key(word);
    let word = word.as_str();
    let stem = GENITIVES.iter().find_map(|g| word.strip_suffix(g));

    names.contains(word) || stem.is_some_and(|s| names.contains(s))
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
    let skipped = fillers(language);
    let names: HashSet<String> = characters.iter().flat_map(name_words).collect();
    let mut counted: HashMap<String, Counted> = HashMap::new();
    let mut order: Vec<String> = Vec::new();

    for word in texts.iter().flat_map(|t| t.split_whitespace()) {
        let Some(word) = clean(word) else {
            continue;
        };
        let key = word.to_lowercase();
        if word.chars().count() < MIN_LETTERS || skipped.contains(&key) || is_name(&key, &names) {
            continue;
        }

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
