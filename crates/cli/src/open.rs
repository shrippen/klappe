//! Opening the project for a command: the one place that words the error and prints what the
//! load noticed.

use std::path::Path;

use klappe_services::{error_text, load_notes_text, Language, Session};

/// Opens `project`; the error is in words. The load notes go to stderr, the command goes on.
pub(crate) fn open_project(project: &Path, language: Language) -> Result<Session, String> {
    let session = Session::open(project).map_err(|e| error_text(language, &e))?;
    let text = load_notes_text(language, session.load_notes());
    if !text.is_empty() {
        eprintln!("{text}");
    }

    Ok(session)
}
