//! Who a screenplay goes to (K-16), and the files of one PDF per recipient:
//! `<title> - <name>.pdf`, safe on every system.
//!
//! ```text
//! names ─► trimmed, blank and repeated ones dropped ─► file names, colliding ones numbered
//! ```

use std::collections::HashSet;
use std::path::PathBuf;

use thiserror::Error;
use unicode_normalization::UnicodeNormalization;

use crate::catalog::Language;
use crate::error::ServiceError;
use crate::error_text::error_text;
use crate::placeholders::replaced;

/// Longest title and name in a file name, in bytes: with number and extension it stays
/// below the 255 of the file systems.
const TITLE_BYTES: usize = 80;
const NAME_BYTES: usize = 100;
/// What Windows refuses in a file name, and the path separators.
const FORBIDDEN: [char; 9] = ['/', '\\', ':', '"', '*', '<', '>', '?', '|'];
const REPLACEMENT: char = '-';
/// Names Windows opens as a device, with any extension; `COM` and `LPT` with a digit.
const DEVICES: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];
const NUMBERED_DEVICES: [&str; 2] = ["COM", "LPT"];
const DEVICE_DIGITS: &str = "123456789\u{b9}\u{b2}\u{b3}";

/// A person a dialog offers as recipient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipient {
    pub name: String,
    /// The role played, else the function; empty if the team names neither.
    pub note: String,
}

/// What happens to a file that is there already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Existing {
    /// Nothing is written; the error names the files.
    Keep,
    Overwrite,
}

/// Why one PDF per recipient was not written.
#[derive(Debug, Error)]
pub enum RecipientProblem {
    /// The list has no name.
    #[error("no recipient")]
    NoName,
    /// The PDF cannot print these names; nothing was written.
    #[error("{} name(s) cannot be printed", .0.len())]
    Unprintable(Vec<String>),
    /// Files are there already; nothing was written.
    #[error("{} file(s) exist already", .0.len())]
    Exist(Vec<PathBuf>),
    /// It stopped at a file it could not write.
    #[error("{source}; {} file(s) not written", unwritten.len())]
    Partly {
        written: Vec<PathBuf>,
        unwritten: Vec<PathBuf>,
        source: Box<ServiceError>,
    },
}

impl RecipientProblem {
    pub(crate) fn text(&self, language: Language) -> String {
        match self {
            RecipientProblem::NoName => language.text("error.noRecipients"),
            RecipientProblem::Unprintable(names) => language
                .text("error.namesUnprintable")
                .replace("{detail}", &names.join(", ")),
            RecipientProblem::Exist(found) => language
                .text("error.filesExist")
                .replace("{detail}", &file_list(language, found)),
            RecipientProblem::Partly {
                written,
                unwritten,
                source,
            } => replaced(&language.text("error.partlyWritten"), |word| match word {
                "why" => Some(error_text(language, source)),
                "written" => Some(file_list(language, written)),
                "unwritten" => Some(file_list(language, unwritten)),
                _ => None,
            }),
        }
    }
}

/// The names of `files`, without their folders; a word for none.
fn file_list(language: Language, files: &[PathBuf]) -> String {
    if files.is_empty() {
        return language.text("error.noFile");
    }

    files
        .iter()
        .map(|f| f.file_name().unwrap_or_default().to_string_lossy())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Refuses names the PDF would print as `????` (Cyrillic, Greek …).
pub(crate) fn check_printable(names: &[String]) -> Result<(), ServiceError> {
    let lost: Vec<String> = names
        .iter()
        .filter(|n| !klappe_export::pdf_prints(n))
        .cloned()
        .collect();
    if lost.is_empty() {
        return Ok(());
    }

    Err(ServiceError::Recipients(RecipientProblem::Unprintable(
        lost,
    )))
}

/// The names as printed: spaces joined, blank and repeated ones left out.
pub(crate) fn cleaned(names: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();

    names
        .iter()
        .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|n| !n.is_empty() && seen.insert(n.clone()))
        .collect()
}

/// One file name per name, in order. Names that make the same file (`A/B` and `A?B`, in other
/// case, or `é` composed and decomposed, as on macOS) get a number: `Film - A-B (2).pdf`.
pub(crate) fn file_names(title: &str, names: &[String]) -> Vec<String> {
    let title = cut(title.trim(), TITLE_BYTES);
    let mut taken = HashSet::new();

    names
        .iter()
        .map(|name| {
            let stem = safe_stem(&format!("{title} - {}", cut(name, NAME_BYTES)));
            let mut file = format!("{stem}.pdf");
            let mut number = 1;
            while !taken.insert(same_file(&file)) {
                number += 1;
                file = format!("{stem} ({number}).pdf");
            }

            file
        })
        .collect()
}

/// What two names share that a file system may take for one file.
fn same_file(file: &str) -> String {
    file.nfc().collect::<String>().to_lowercase()
}

/// At most `bytes` of `text`, whole characters.
fn cut(text: &str, bytes: usize) -> &str {
    let end = text
        .char_indices()
        .map(|(at, c)| at + c.len_utf8())
        .take_while(|end| *end <= bytes)
        .last()
        .unwrap_or_default();

    &text[..end]
}

/// `name` without what a file system refuses, before the extension.
fn safe_stem(name: &str) -> String {
    let kept: String = name
        .chars()
        .map(|c| match c.is_control() || FORBIDDEN.contains(&c) {
            true => REPLACEMENT,
            false => c,
        })
        .collect();
    // Not hidden; Windows drops dots and spaces at the end.
    let kept = kept
        .trim_start_matches(['.', ' '])
        .trim_end_matches(['.', ' ']);

    match is_device(kept) {
        true => format!("_{kept}"),
        false => kept.to_owned(),
    }
}

/// Whether what stands before the first dot is a device of Windows (`nul .txt`, `COM1`).
fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default();
    let stem = stem.trim_end_matches(' ').to_uppercase();
    let numbered = NUMBERED_DEVICES.iter().any(|prefix| {
        let mut rest = stem.strip_prefix(prefix).unwrap_or_default().chars();

        matches!((rest.next(), rest.next()), (Some(d), None) if DEVICE_DIGITS.contains(d))
    });

    numbered || DEVICES.contains(&stem.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file name is printed as it is, also where it looks like a placeholder.
    #[test]
    fn braces_in_a_file_name_stay_in_the_message() {
        let problem = RecipientProblem::Partly {
            written: vec!["Film - {unwritten}.pdf".into()],
            unwritten: vec!["Film - Bo.pdf".into()],
            source: Box::new(ServiceError::NoScript),
        };

        let text = problem.text(Language::English);

        assert!(text.contains("Film - {unwritten}.pdf"), "{text}");
    }

    /// macOS takes `é` as one letter and as `e` with accent for the same file.
    #[test]
    fn names_that_differ_in_composition_only_are_numbered() {
        let names = ["Jose\u{301}".to_owned(), "Jos\u{e9}".to_owned()];

        let files = file_names("Film", &names);

        assert_eq!(files[1], "Film - Jos\u{e9} (2).pdf");
    }

    #[test]
    fn windows_devices_are_no_file_names() {
        assert_eq!(safe_stem("nul .x"), "_nul .x");
        assert_eq!(safe_stem("COM\u{b9}"), "_COM\u{b9}");
        assert_eq!(safe_stem("COM10"), "COM10");
        assert_eq!(safe_stem(" .a. "), "a");
        assert_eq!(safe_stem("a\tb|c"), "a-b-c");
    }
}
