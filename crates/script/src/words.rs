//! The project's own words (K-24) as the reader and the suggestions know them. A process
//! shows one project per thread, and reading a screenplay happens all over the crates, so
//! the session sets them once here instead of every call handing them on.
//!
//! ```text
//! session: open, edit, undo ─► use_words ─► parse (headings), suggest, force_line
//! ```

use std::cell::RefCell;

use klappe_model::{ScriptLanguage, WordList, WordLists};

use crate::kinds::forget_kinds;
use crate::text::in_capitals;

thread_local! {
    static WORDS: RefCell<(WordLists, Option<ScriptLanguage>)> = RefCell::default();
}

/// From now on this thread reads and suggests with the words `lists` and the built-in
/// transitions of `language` (`None`: of every language).
pub fn use_words(lists: &WordLists, language: Option<ScriptLanguage>) {
    WORDS.with_borrow_mut(|words| *words = (lists.clone(), language));
    forget_kinds();
}

/// The thread's words as `keep_words` found them; dropping it puts them back.
#[derive(Debug)]
pub struct KeptWords(WordLists, Option<ScriptLanguage>);

/// For reading a project that is not taken: hold the result while it is read.
pub fn keep_words() -> KeptWords {
    WORDS.with_borrow(|(lists, language)| KeptWords(lists.clone(), *language))
}

impl Drop for KeptWords {
    fn drop(&mut self) {
        use_words(&self.0, self.1);
    }
}

/// The project's words of `list`.
pub(crate) fn own(list: WordList) -> Vec<String> {
    WORDS.with_borrow(|(lists, _)| lists.words(list).into_iter().map(str::to_owned).collect())
}

/// The language of the built-in transitions.
pub(crate) fn language() -> Option<ScriptLanguage> {
    WORDS.with_borrow(|(_, language)| *language)
}

/// How many characters of `line` the longest own prefix takes that it starts with, followed
/// by `.` or a space. Before a space it counts only in capitals, as a German one does:
/// "TRAUM HOF" is a heading, "Traum und Wirklichkeit." is action.
pub(crate) fn own_prefix(line: &str) -> Option<usize> {
    WORDS.with_borrow(|(lists, _)| {
        if lists.prefixes.is_empty() {
            return None;
        }

        let lower = line.to_lowercase();
        lists
            .prefixes
            .iter()
            .filter(|prefix| {
                let Some(rest) = lower.strip_prefix(&prefix.to_lowercase()) else {
                    return false;
                };
                let typed: String = line.chars().take(prefix.chars().count()).collect();

                rest.starts_with('.') || rest.starts_with(' ') && in_capitals(&typed)
            })
            .map(|prefix| prefix.chars().count())
            .max()
    })
}
