//! The words that are offered beside the ones the book uses (K-24): the built-in transitions
//! and prefixes, and the project's own of every list (`words.rs`).

use klappe_model::{ScriptLanguage, WordList};

use super::{chars_before, matching, ranked, Stage, Suggestions, Vocabulary, EXTENSIONS, PREFIXES};
use crate::parse::{builtin_prefix, FORCE_HEADING, FORCE_TRANSITION};
use crate::text::in_capitals;
use crate::words;

const TRANSITIONS_DE: [&str; 6] = [
    "SCHNITT AUF:",
    "HARTER SCHNITT AUF:",
    "ÜBERBLENDUNG ZU:",
    "ABBLENDE.",
    "AUFBLENDE.",
    "SCHWARZBLENDE.",
];
const TRANSITIONS_EN: [&str; 8] = [
    "CUT TO:",
    "SMASH CUT TO:",
    "MATCH CUT TO:",
    "DISSOLVE TO:",
    "FADE TO:",
    "FADE IN:",
    "FADE OUT.",
    "FADE TO BLACK.",
];
/// Fountain reads a line in capitals that ends so as a transition without the `>`.
const PLAIN_END: &str = "TO:";
/// Capitals typed before a plain line counts as the start of a transition.
const MIN_TYPED: usize = 4;

/// The built-in transitions of the project's language; of both while it has none.
fn built_in_transitions() -> Vec<&'static str> {
    match words::language() {
        Some(ScriptLanguage::De) => TRANSITIONS_DE.to_vec(),
        Some(ScriptLanguage::En) => TRANSITIONS_EN.to_vec(),
        None => [&TRANSITIONS_DE[..], &TRANSITIONS_EN[..]].concat(),
    }
}

/// Whether `word` of `list` is offered or read without the project adding it. Times of day
/// are not asked: an own one may give a built-in word its light.
pub fn is_built_in_word(list: WordList, word: &str) -> bool {
    let word = word.to_lowercase();
    let among = |pool: &[&str]| pool.iter().any(|w| w.to_lowercase() == word);

    match list {
        WordList::Prefixes => builtin_prefix(&format!("{word}.")).is_some(),
        WordList::Extensions => among(&EXTENSIONS),
        WordList::Transitions => among(&TRANSITIONS_DE) || among(&TRANSITIONS_EN),
        WordList::Times | WordList::StoryDays => false,
    }
}

/// `used`, then `built_in`, then the project's own of `list`; `matching` drops repeats.
pub(super) fn with_own(used: Vec<String>, built_in: &[&str], list: WordList) -> Vec<String> {
    let built_in = built_in.iter().map(|w| (*w).to_owned());

    used.into_iter()
        .chain(built_in)
        .chain(words::own(list))
        .collect()
}

/// A prefix without the forcing dot and the dot behind it, as two spellings compare.
fn bare(prefix: &str) -> String {
    prefix.trim_matches(FORCE_HEADING).to_lowercase()
}

/// Prefixes for the start of a heading, those the book uses most first. An own one is
/// forced with `.` as the German ones are, so every Fountain program reads the heading, and
/// found without typing the dot.
pub(super) fn prefix_stage(
    vocab: &Vocabulary,
    line: &str,
    line_no: usize,
    lead: usize,
) -> Suggestions {
    let used = ranked(&vocab.prefixes, Some(line_no), |a, b| bare(a) == bare(b));
    let used: Vec<String> = used.iter().map(|p| bare(p)).collect();
    let rank = |p: &str| {
        used.iter()
            .position(|u| *u == bare(p))
            .unwrap_or(used.len())
    };

    let typed = line[lead..].trim_end().to_lowercase();
    let dotted = typed.starts_with(FORCE_HEADING);
    let own = words::own(WordList::Prefixes).into_iter().map(|word| {
        let shown = format!("{FORCE_HEADING}{word}");
        let found_as = if dotted { shown.clone() } else { word };

        (shown, found_as)
    });
    let built_in = PREFIXES.iter().map(|p| ((*p).to_owned(), (*p).to_owned()));
    let mut pool: Vec<(String, String)> = built_in.chain(own).collect();
    pool.sort_by_key(|(shown, _)| rank(shown));

    // An exact hit means the writer is done.
    let done = pool.iter().any(|(_, found)| found.to_lowercase() == typed);
    let options = pool
        .into_iter()
        .filter(|(_, found)| !done && found.to_lowercase().starts_with(&typed))
        .map(|(shown, _)| format!("{shown} "))
        .collect();

    Suggestions {
        stage: Stage::Prefix,
        from: chars_before(line, lead),
        options,
    }
}

/// Whether the line in capitals is the start of a transition: `SCHNI`, `ABBL`.
pub(super) fn begins_transition(typed: &str) -> bool {
    if typed.chars().count() < MIN_TYPED || !in_capitals(typed) {
        return false;
    }

    let own = words::own(WordList::Transitions);
    built_in_transitions()
        .into_iter()
        .chain(own.iter().map(String::as_str))
        .any(|word| word.len() > typed.len() && word.starts_with(typed))
}

/// Transitions in place of the line, forced with `>` where Fountain would not read them.
pub(super) fn transition_stage(
    vocab: &Vocabulary,
    line: &str,
    line_no: usize,
) -> Option<Suggestions> {
    let lead = line.len() - line.trim_start().len();
    let typed = line[lead..].trim_end();
    let forced = typed.starts_with(FORCE_TRANSITION);
    let word = typed.trim_start_matches(FORCE_TRANSITION).trim_start();

    // `HART` may be the figure about to speak.
    let figure = vocab
        .cues
        .iter()
        .any(|(at, name)| *at != line_no && super::same_lower(name, word));
    if !forced && figure {
        return None;
    }

    let used = ranked(&vocab.transitions, Some(line_no), super::same_lower);
    let pool = with_own(used, &built_in_transitions(), WordList::Transitions);
    let options = matching(pool.iter().map(String::as_str), word)
        .into_iter()
        .map(|found| {
            if !forced && found.ends_with(PLAIN_END) && in_capitals(&found) {
                return found;
            }
            format!("{FORCE_TRANSITION}{found}")
        })
        .collect();

    Some(Suggestions {
        stage: Stage::Transition,
        from: chars_before(line, lead),
        options,
    })
}
