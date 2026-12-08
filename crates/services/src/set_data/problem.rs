//! What can go wrong with the data from the set, and its words.

use crate::catalog::Language;
use crate::error::ServiceError;

/// A file of `unterwegs/vfx/` that is not read, or an edit the data sheet refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SetProblem {
    /// The file's schema is newer than this program reads: it is left as it is.
    #[error("{device}: schema {found} is newer than {max}")]
    Newer {
        device: String,
        found: u64,
        max: u32,
    },
    /// Git left conflict marks in the file: it is left as it is until they are resolved.
    #[error("{device}: Git conflict at line {line}")]
    Conflict { device: String, line: usize },
    #[error("{device}: {message}")]
    Unreadable { device: String, message: String },
    /// This machine's device id is not the 8 hex digits every mark carries.
    #[error("device id {0:?} is not 8 hex digits")]
    BadDevice(String),
    /// The data sheet's own rules say no (an empty name, a key that clashes …).
    #[error("{0}")]
    Refused(String),
    /// The set data does not say this point of the shot is done.
    #[error("the set data does not say {0} is done")]
    NotDone(String),
}

impl From<SetProblem> for ServiceError {
    fn from(problem: SetProblem) -> Self {
        ServiceError::SetData(problem)
    }
}

impl SetProblem {
    /// The device of the file the problem is about; empty for the others.
    pub(crate) fn device(&self) -> &str {
        match self {
            SetProblem::Newer { device, .. }
            | SetProblem::Conflict { device, .. }
            | SetProblem::Unreadable { device, .. } => device,
            _ => "",
        }
    }

    pub(crate) fn text(&self, language: Language) -> String {
        let with = |key: &str, pairs: &[(&str, &str)]| {
            let mut text = language.text(key);
            for (placeholder, value) in pairs {
                text = text.replace(placeholder, value);
            }

            text
        };

        match self {
            SetProblem::Newer { device, .. } => with("error.setNewer", &[("{device}", device)]),
            SetProblem::Conflict { device, line } => with(
                "error.setConflict",
                &[("{device}", device), ("{line}", &line.to_string())],
            ),
            SetProblem::Unreadable { device, message } => with(
                "error.setUnreadable",
                &[("{device}", device), ("{detail}", message)],
            ),
            SetProblem::BadDevice(id) => with("error.setDevice", &[("{detail}", id)]),
            SetProblem::Refused(why) => with("error.setRefused", &[("{detail}", why)]),
            SetProblem::NotDone(point) => with("error.setNotDone", &[("{detail}", point)]),
        }
    }
}
