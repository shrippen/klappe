//! The project's own words (K-24), offered beside the built-in ones; `[words]` in
//! `projekt.toml`. Own times of day and prefixes are also read as such.

use serde::{Deserialize, Serialize};

use crate::place::capitals;

/// How a time of day counts on the stripboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Daylight {
    #[default]
    Day,
    Night,
}

/// One of the project's own times of day, as `DÄMMERUNG`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeWord {
    pub word: String,
    #[serde(default)]
    pub light: Daylight,
}

/// The five lists, each in the order the words were added.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WordLists {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prefixes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub story_days: Vec<String>,
    /// Last: TOML writes tables after the keys.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub times: Vec<TimeWord>,
}

/// Which of the five lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordList {
    Times,
    Prefixes,
    Extensions,
    Transitions,
    StoryDays,
}

impl WordList {
    pub const ALL: [WordList; 5] = [
        WordList::Times,
        WordList::Prefixes,
        WordList::Extensions,
        WordList::Transitions,
        WordList::StoryDays,
    ];

    /// The name surfaces call it by, the key of `[words]`.
    pub fn name(self) -> &'static str {
        match self {
            WordList::Times => "times",
            WordList::Prefixes => "prefixes",
            WordList::Extensions => "extensions",
            WordList::Transitions => "transitions",
            WordList::StoryDays => "story_days",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.name() == name)
    }
}

impl WordLists {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The words of `list` as written.
    pub fn words(&self, list: WordList) -> Vec<&str> {
        let plain = match list {
            WordList::Times => return self.times.iter().map(|t| t.word.as_str()).collect(),
            WordList::Prefixes => &self.prefixes,
            WordList::Extensions => &self.extensions,
            WordList::Transitions => &self.transitions,
            WordList::StoryDays => &self.story_days,
        };

        plain.iter().map(String::as_str).collect()
    }

    /// Whether `list` holds `word`, in any case.
    pub fn holds(&self, list: WordList, word: &str) -> bool {
        let word = capitals(word);

        self.words(list).iter().any(|w| capitals(w) == word)
    }

    /// Adds `word` at the end of `list`; `light` counts for a time of day only.
    pub fn add(&mut self, list: WordList, word: String, light: Daylight) {
        let plain = match list {
            WordList::Times => return self.times.push(TimeWord { word, light }),
            WordList::Prefixes => &mut self.prefixes,
            WordList::Extensions => &mut self.extensions,
            WordList::Transitions => &mut self.transitions,
            WordList::StoryDays => &mut self.story_days,
        };

        plain.push(word);
    }

    pub fn remove(&mut self, list: WordList, word: &str) {
        let plain = match list {
            WordList::Times => return self.times.retain(|t| t.word != word),
            WordList::Prefixes => &mut self.prefixes,
            WordList::Extensions => &mut self.extensions,
            WordList::Transitions => &mut self.transitions,
            WordList::StoryDays => &mut self.story_days,
        };

        plain.retain(|w| w != word);
    }

    /// How the project's own time of day `time` counts; `None` for any other word.
    pub fn daylight(&self, time: &str) -> Option<Daylight> {
        let time = capitals(time);

        self.times
            .iter()
            .find(|t| capitals(&t.word) == time)
            .map(|t| t.light)
    }
}
