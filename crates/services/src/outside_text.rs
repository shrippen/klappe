//! The words for the files that changed outside: what was taken over and what is asked about.

use crate::catalog::Language;
use crate::session::{OutsideChange, OutsideFile};

/// The kinds of `files` as words, each once, in the order they first come ("Drehbuch, Pläne").
pub fn outside_files_text(language: Language, files: &[OutsideFile]) -> String {
    let mut words: Vec<String> = Vec::new();
    for file in files {
        let key = match file.kind {
            klappe_store::FileKind::Project => "outside.file.project",
            klappe_store::FileKind::Figures => "outside.file.figures",
            klappe_store::FileKind::Library => "outside.file.library",
            klappe_store::FileKind::Templates => "outside.file.templates",
            klappe_store::FileKind::Location => "outside.file.location",
            klappe_store::FileKind::Register => "outside.file.register",
            klappe_store::FileKind::Scene => "outside.file.scene",
            klappe_store::FileKind::Breakdown => "outside.file.breakdown",
            klappe_store::FileKind::Team => "outside.file.team",
            klappe_store::FileKind::Contacts => "outside.file.contacts",
            klappe_store::FileKind::Schedule => "outside.file.schedule",
            klappe_store::FileKind::Script => "outside.file.script",
            klappe_store::FileKind::Versions => "outside.file.versions",
        };
        let word = language.text(key);
        if !words.contains(&word) {
            words.push(word);
        }
    }

    words.join(", ")
}

/// What the folder holds against the session, as sentences: the files changed on both sides,
/// or, with a deletion among them, the deleted ones and those held along with them.
pub fn outside_held_text(language: Language, files: &[OutsideFile]) -> String {
    let (deleted, others): (Vec<OutsideFile>, Vec<OutsideFile>) = files
        .iter()
        .cloned()
        .partition(|f| f.change == OutsideChange::Deleted);
    let sentence = |key: &str, files: &[OutsideFile]| {
        language
            .text(key)
            .replace("{files}", &outside_files_text(language, files))
    };

    match (deleted.is_empty(), others.is_empty()) {
        (true, true) => String::new(),
        (true, false) => sentence("outside.both", &others),
        (false, true) => sentence("outside.gone", &deleted),
        (false, false) => format!(
            "{} {}",
            sentence("outside.gone", &deleted),
            sentence("outside.along", &others)
        ),
    }
}
