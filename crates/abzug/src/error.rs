//! The crate's error type.

use std::path::{Path, PathBuf};

/// Everything that stops an offload or one step of it.
#[derive(Debug, thiserror::Error)]
pub enum AbzugError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("template: {0}")]
    Template(String),
    #[error("at least two targets are needed (one with --nur-ein-ziel ja), got {0}")]
    TooFewTargets(usize),
    #[error("target is the card, inside it, another target's folder (upper and lower case count as one), or has `..`: {0}")]
    BadTarget(PathBuf),
    #[error("a folder in a target leads onto the card through a link; remove the link: {0}")]
    LinkOntoCard(PathBuf),
    #[error("no Klappe project (projekt.toml), or it lies on the card: {0}")]
    BadProject(PathBuf),
    #[error("source is not a folder: {0}")]
    BadSource(PathBuf),
    #[error("{path}: cannot use the report: {reason}")]
    Report { path: PathBuf, reason: String },
    #[error("{path}: ASC MHL: {reason}")]
    Mhl { path: PathBuf, reason: String },
    #[error("no config folder: set XDG_CONFIG_HOME")]
    NoConfigDir,
}

/// Attaches the path to an I/O error.
pub(crate) fn io_at(path: &Path) -> impl FnOnce(std::io::Error) -> AbzugError + '_ {
    move |source| AbzugError::Io {
        path: path.to_path_buf(),
        source,
    }
}
