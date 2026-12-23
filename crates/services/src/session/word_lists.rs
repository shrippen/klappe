//! The project's own words (K-24): adding and removing them, and telling the reader of the
//! screenplay which ones hold.

use klappe_model::{Daylight, Project, WordList};

use super::Session;
use crate::error::ServiceError;
use crate::field::Field;
use crate::session::schedule::built_in_light;

/// What a writer types around a word that the list does not keep.
const PREFIX_MARK: char = '.';
const TRANSITION_MARK: char = '>';
const PARENTHESES: [char; 2] = ['(', ')'];

impl Session {
    /// Adds `word` to the project's `list`, one undo step; `light` counts for a time of day
    /// only. Refused: an empty word, a prefix of more than one word, and a word the list
    /// has, built in or added.
    pub fn add_word(
        &mut self,
        list: WordList,
        word: &str,
        light: Daylight,
    ) -> Result<(), ServiceError> {
        let word = listed(list, word);
        let split = list == WordList::Prefixes && word.contains(char::is_whitespace);
        if word.is_empty() || split {
            return Err(ServiceError::BadValue {
                field: Field::Name,
                value: word,
            });
        }

        // A built-in time of day without a strip colour may get one as an own word.
        let coloured = list == WordList::Times && built_in_light(&word).is_some();
        let built_in = klappe_script::is_built_in_word(list, &word);
        if coloured || built_in || self.project.words.holds(list, &word) {
            return Err(ServiceError::NameTaken(word));
        }

        let mut next = self.project.clone();
        next.words.add(list, word, light);
        self.commit_step(next, "AddWord");

        Ok(())
    }

    /// Takes `word`, in any spelling `add_word` accepts, off the project's `list`, one undo
    /// step. A heading that only its prefix made one is action again. Refused: a word the
    /// project did not add.
    pub fn remove_word(&mut self, list: WordList, word: &str) -> Result<(), ServiceError> {
        let wanted = listed(list, word).to_lowercase();
        let known = self.project.words.words(list);
        let Some(found) = known.iter().find(|w| w.to_lowercase() == wanted) else {
            return Err(ServiceError::BadValue {
                field: Field::Name,
                value: word.trim().to_owned(),
            });
        };
        let found = (*found).to_owned();

        let mut next = self.project.clone();
        next.words.remove(list, &found);
        self.commit_step(next, "RemoveWord");

        Ok(())
    }

    /// Makes this project's words the ones the screenplay is read and completed with: after
    /// another session was opened and not taken.
    pub fn activate_words(&self) {
        activate(&self.project);
    }

    /// The words changed (edit, undo, redo): the book may read differently now.
    pub(super) fn apply_words(&mut self) {
        self.activate_words();
        self.script = klappe_script::parse(self.script_text());
        self.layout = None;
        self.refresh_pending();
    }
}

/// `klappe_script::use_words` with the words and the screenplay language of `project`.
pub(super) fn activate(project: &Project) {
    klappe_script::use_words(&project.words, project.script.language);
}

/// `word` as `list` keeps it: in capitals as the screenplay writes it, without the marks
/// around it (`traum.` is `TRAUM`, `(voice)` is `VOICE`). A story day stays as typed.
fn listed(list: WordList, word: &str) -> String {
    let word = word.trim();
    let bare = match list {
        WordList::StoryDays => return word.to_owned(),
        WordList::Times => word,
        WordList::Prefixes => word.trim_matches(PREFIX_MARK),
        WordList::Extensions => word.trim_matches(PARENTHESES),
        WordList::Transitions => word.trim_start_matches(TRANSITION_MARK),
    };

    klappe_script::upper(bare.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Language;
    use klappe_model::Daylight;

    const BOOK: &str = "INT. SAAL - TAG\n\nA.\n\nTRAUM HOF - VORABEND\n\nB.\n";

    /// A fresh folder for one test.
    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("klappe-words-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        dir
    }

    fn session(dir: &std::path::Path) -> Session {
        let mut s = Session::create(dir, "Film", Language::German).unwrap();
        s.set_script_text(BOOK);

        s
    }

    fn headings(s: &Session) -> usize {
        s.script.scenes().len()
    }

    #[test]
    fn a_word_is_one_undo_step_and_rereads_the_book() {
        let dir = folder("undo");
        let mut s = session(&dir);
        assert_eq!(headings(&s), 1);

        s.add_word(WordList::Prefixes, " traum. ", Daylight::Day)
            .unwrap();
        assert_eq!(s.project().words.prefixes, ["TRAUM"]);
        assert_eq!(headings(&s), 2);
        assert_eq!(s.undo_step(), Some("AddWord"));

        s.undo();
        assert_eq!(headings(&s), 1);
        s.redo();
        assert_eq!(headings(&s), 2);
        s.remove_word(WordList::Prefixes, "traum.").unwrap();
        assert_eq!(headings(&s), 1);
    }

    #[test]
    fn empty_double_and_built_in_words_are_refused() {
        let dir = folder("refused");
        let mut s = session(&dir);
        s.add_word(WordList::StoryDays, "N1", Daylight::Day)
            .unwrap();

        for (list, word) in [
            (WordList::StoryDays, "n1"),
            (WordList::Prefixes, "int."),
            (WordList::Prefixes, "IM TRAUM"),
            (WordList::Times, "nacht"),
            (WordList::Extensions, "(v.o.)"),
            (WordList::Transitions, "> "),
        ] {
            assert!(s.add_word(list, word, Daylight::Day).is_err(), "{word}");
        }

        // A built-in time without a strip colour may get one.
        s.add_word(WordList::Times, "Dämmerung", Daylight::Night)
            .unwrap();
    }

    // Review #668: words that change only on disk (sync, Git, an editor) lay the pages out
    // again.
    #[test]
    fn words_changed_outside_lay_the_pages_out_again() {
        let dir = folder("outside");
        let mut s = session(&dir);
        s.save(crate::OnOutside::Overwrite).unwrap();
        s.paginate(Language::German);
        assert_eq!(s.script_pages().unwrap().scenes.len(), 1);

        // Another program adds the word; the screenplay's file stays as it is.
        let file = dir.join("projekt.toml");
        let header = std::fs::read_to_string(&file).unwrap();
        let words = "\n[words]\nprefixes = [\"TRAUM\"]\n";
        std::fs::write(&file, format!("{header}{words}")).unwrap();
        s.check().unwrap();

        assert_eq!(s.paginate_if_changed(Language::German), crate::Laid::Anew);
        assert_eq!(s.script_pages().unwrap().scenes.len(), 2);
    }

    // Review #668: a card of the recent projects reads a project and does not take it.
    #[test]
    fn a_card_leaves_the_words_as_they_are() {
        let dir = folder("card");
        let other = folder("card-other");
        Session::create(&other, "Film", Language::German).unwrap();
        let mut s = session(&dir);
        s.add_word(WordList::Prefixes, "TRAUM", Daylight::Day)
            .unwrap();

        crate::project_card(&other, &folder("card-cache"), Language::German);
        s.paginate(Language::German);

        assert_eq!(s.script_pages().unwrap().scenes.len(), 2);
    }

    #[test]
    fn words_are_saved_and_read_when_opening() {
        let path = folder("saved");
        let mut s = session(&path);
        s.add_word(WordList::Prefixes, "TRAUM", Daylight::Day)
            .unwrap();
        s.add_word(WordList::Times, "VORABEND", Daylight::Night)
            .unwrap();
        s.save(crate::OnOutside::Overwrite).unwrap();
        klappe_script::use_words(&Default::default(), None);

        let s = Session::open(&path).unwrap();

        assert_eq!(
            s.project().words.daylight("vorabend"),
            Some(Daylight::Night)
        );
        assert_eq!(headings(&s), 2);
    }
}
