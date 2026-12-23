//! The project's own words (K-24) on the command line: shown, added and removed, as on the
//! project form's tab in the window.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::Args;
use klappe_services::{
    error_text, Daylight, Language, OnOutside, Saved, ServiceError, Session, WordList,
};

use crate::open::open_project;
use crate::{language_of, refuse, LanguageArg};

/// How the light of a time of day is written on the command line and in the output.
const DAY: &str = "day";
const NIGHT: &str = "night";

/// The flags of `words`; without a word to add or remove it only shows the lists.
#[derive(Debug, Args)]
pub(crate) struct WordsArgs {
    /// The project folder.
    #[arg(long)]
    project: PathBuf,
    /// The list to change.
    #[arg(long, value_parser = list_arg())]
    list: Option<WordList>,
    /// The word to add to --list.
    #[arg(long, requires = "list", conflicts_with = "remove")]
    add: Option<String>,
    /// The word to take off --list, as the list shows it.
    #[arg(long, requires = "list")]
    remove: Option<String>,
    /// Whether the added time of day counts as day or night on the stripboard.
    #[arg(long, requires = "add", value_parser = light_arg(), default_value = DAY)]
    light: Option<Daylight>,
    /// Language of the messages; the system's if left out.
    #[arg(long, value_enum)]
    language: Option<LanguageArg>,
}

fn list_arg() -> impl TypedValueParser<Value = WordList> {
    PossibleValuesParser::new(WordList::ALL.map(WordList::name))
        .map(|name| WordList::from_name(&name).unwrap_or(WordList::Times))
}

fn light_arg() -> impl TypedValueParser<Value = Daylight> {
    PossibleValuesParser::new([DAY, NIGHT]).map(|light| match light == NIGHT {
        true => Daylight::Night,
        false => Daylight::Day,
    })
}

impl WordsArgs {
    pub(crate) fn run(self) -> ExitCode {
        let language = language_of(self.language);
        match self.apply(language) {
            Ok(lines) => {
                for line in lines {
                    println!("{line}");
                }

                ExitCode::SUCCESS
            }
            Err(message) => refuse(message),
        }
    }

    /// Changes what the flags ask for, saves, and returns the lists as lines.
    fn apply(&self, language: Language) -> Result<Vec<String>, String> {
        let mut session = open_project(&self.project, language)?;
        let changes = self.add.is_some() || self.remove.is_some();
        if changes {
            self.change(&mut session)
                .map_err(|e| error_text(language, &e))?;
            let saved = session
                .save(OnOutside::Ask)
                .map_err(|e| error_text(language, &e))?;
            if saved != Saved::Done {
                return Err(language.text("cli.wordsConflict"));
            }
        }

        Ok(shown(&session))
    }

    fn change(&self, session: &mut Session) -> Result<(), ServiceError> {
        let Some(list) = self.list else {
            return Ok(());
        };
        if let Some(word) = &self.remove {
            session.remove_word(list, word)?;
        }
        if let Some(word) = &self.add {
            session.add_word(list, word, self.light.unwrap_or_default())?;
        }

        Ok(())
    }
}

/// One line per list: `times: DÄMMERUNG (night), VORABEND (day)`.
fn shown(session: &Session) -> Vec<String> {
    let words = &session.project().words;

    WordList::ALL
        .map(|list| {
            let entries: Vec<String> = match list {
                WordList::Times => words
                    .times
                    .iter()
                    .map(|t| {
                        let light = match t.light {
                            Daylight::Day => DAY,
                            Daylight::Night => NIGHT,
                        };
                        format!("{} ({light})", t.word)
                    })
                    .collect(),
                _ => words.words(list).into_iter().map(str::to_owned).collect(),
            };

            format!("{}: {}", list.name(), entries.join(", "))
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(project: PathBuf, add: Option<&str>, remove: Option<&str>) -> WordsArgs {
        WordsArgs {
            project,
            list: Some(WordList::Times),
            add: add.map(str::to_owned),
            remove: remove.map(str::to_owned),
            light: Some(Daylight::Night),
            language: None,
        }
    }

    #[test]
    fn a_word_is_added_shown_and_removed() {
        let project = std::env::temp_dir().join(format!("klappe-cli-words-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&project);
        Session::create(&project, "Film", Language::German).unwrap();

        let added = args(project.clone(), Some("vorabend"), None)
            .apply(Language::German)
            .unwrap();
        let again = args(project.clone(), Some("VORABEND"), None).apply(Language::German);
        // Review #668: a word the list does not have is an error, the spelling does not count.
        let unknown = args(project.clone(), None, Some("MORGENGRAUEN")).apply(Language::German);
        let removed = args(project.clone(), None, Some("vorabend"))
            .apply(Language::German)
            .unwrap();
        std::fs::remove_dir_all(&project).unwrap();

        assert_eq!(added[0], "times: VORABEND (night)");
        assert!(again.is_err());
        assert!(unknown.is_err());
        assert_eq!(removed[0], "times: ");
    }
}
