//! The crate's error type.

use std::path::PathBuf;

/// What stops the window from reading or writing its settings.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FensterError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path}: {reason}")]
    Yaml { path: PathBuf, reason: String },
    #[error("no config folder: set XDG_CONFIG_HOME")]
    NoConfigDir,
}
