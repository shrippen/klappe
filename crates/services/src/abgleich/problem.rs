//! What can go wrong with the WebDAV sync, and its words.

use klappe_abgleich::AbgleichError;
use klappe_remote::RemoteError;

use crate::catalog::Language;
use crate::error::ServiceError;

#[derive(Debug, thiserror::Error)]
pub enum SyncProblem {
    /// The project has no server folder yet.
    #[error("the project is not linked to a server folder")]
    NotLinked,
    #[error("no server folder given")]
    NoFolder,
    /// What `resolve` was asked for is no conflict (any more).
    #[error("no conflict at {0}")]
    NoConflict(String),
    /// Paths that differ only in case cannot be told apart on every system.
    #[error("{0} differs only in case from another file")]
    CaseClash(String),
    #[error(transparent)]
    Server(RemoteError),
    #[error(transparent)]
    State(AbgleichError),
    /// The account file is not what this program wrote.
    #[error("the account file is not valid: {0}")]
    Konto(String),
}

impl ServiceError {
    /// Whether this is a sync that could not reach its server (no network, timed out): the
    /// window shows "offline" and tries again later instead of reporting an error.
    pub fn is_offline(&self) -> bool {
        matches!(self, ServiceError::Sync(SyncProblem::Server(e)) if e.is_offline())
    }
}

impl From<RemoteError> for ServiceError {
    fn from(error: RemoteError) -> Self {
        ServiceError::Sync(SyncProblem::Server(error))
    }
}

impl From<AbgleichError> for ServiceError {
    fn from(error: AbgleichError) -> Self {
        ServiceError::Sync(SyncProblem::State(error))
    }
}

impl From<SyncProblem> for ServiceError {
    fn from(problem: SyncProblem) -> Self {
        ServiceError::Sync(problem)
    }
}

/// Does the failure hit every step (no network, login refused), so a run stops at it?
pub(super) fn is_fatal(error: &ServiceError) -> bool {
    matches!(
        error,
        ServiceError::Sync(SyncProblem::Server(
            RemoteError::Login | RemoteError::Network(_) | RemoteError::NoCertificates
        ))
    )
}

/// Was the file changed on the server since it was listed?
pub(super) fn is_changed(error: &ServiceError) -> bool {
    matches!(
        error,
        ServiceError::Sync(SyncProblem::Server(RemoteError::Changed { .. }))
    )
}

impl SyncProblem {
    /// The problem in `language`, with what it names. No text holds a password.
    pub(crate) fn text(&self, language: Language) -> String {
        let named = |key: &str, detail: &str| language.text(key).replace("{detail}", detail);

        match self {
            SyncProblem::NotLinked => language.text("error.syncNotLinked"),
            SyncProblem::NoFolder => language.text("error.syncNoFolder"),
            SyncProblem::NoConflict(path) => named("error.syncNoConflict", path),
            SyncProblem::CaseClash(path) => named("error.syncCaseClash", path),
            SyncProblem::State(e) => named("error.syncState", &e.to_string()),
            SyncProblem::Konto(why) => named("error.syncKonto", why),
            SyncProblem::Server(e) => server_text(language, e),
        }
    }
}

fn server_text(language: Language, error: &RemoteError) -> String {
    let named = |key: &str, detail: &str| language.text(key).replace("{detail}", detail);

    match error {
        RemoteError::Login => language.text("error.syncLogin"),
        RemoteError::NoCertificates => language.text("error.syncCerts"),
        RemoteError::Address(url) => named("error.syncAddress", url),
        RemoteError::Changed { path } => named("error.syncChanged", path),
        RemoteError::Network(e) => named("error.syncNetwork", &e.to_string()),
        RemoteError::Status {
            method,
            path,
            status,
        } => named("error.syncStatus", &format!("{method} {path}: {status}")),
        other => named("error.sync", &other.to_string()),
    }
}
