//! What can go wrong with the material, and its words.

use klappe_material::{MaterialError, TemplateError};

use super::{CopyMiss, WaitingChange};
use crate::catalog::Language;
use crate::error::ServiceError;

/// A refusal of the material management (D-68).
#[derive(Debug, thiserror::Error)]
pub enum MaterialProblem {
    /// A catalogue that cannot be read.
    #[error(transparent)]
    Catalog(MaterialError),
    #[error("no material source {0}")]
    NoSource(String),
    /// The source's folder is not known on this machine (`quellen.yaml`).
    #[error("material source {0} is not on this machine")]
    SourceNotHere(String),
    /// The suggestion is gone: the recording changed, or the user turned it down.
    #[error("no suggestion {0}")]
    NoSuggestion(String),
    #[error("no role {0}")]
    NoRole(String),
    /// The slate names a scene or shot the project does not have; the suggestion stays.
    #[error("the project has no scene {scene} with a shot {shot}")]
    SlateNotFound { scene: String, shot: String },
    /// Only a file the scan did not find can be given up.
    #[error("the file {0} is not missing")]
    NotMissing(String),
    #[error(transparent)]
    Template(TemplateError),
    /// The source changed after the preview the user agreed to.
    #[error("the source changed since the preview")]
    PlanChanged,
    #[error("nothing was sorted here that could be undone")]
    NothingSorted,
    /// Another sorting is the last by now than the one to undo.
    #[error("another sorting was done since")]
    UndoChanged,
    /// Another window or program holds the lock.
    #[error("files are being moved by another window")]
    MovingElsewhere,
    /// None of the sorted files is there: the drive is out.
    #[error("none of the sorted files was found")]
    SortedGone,
    /// None of the sorted files is there, the source's other files are: they were deleted.
    #[error("the sorted files were deleted")]
    SortedDeleted,
    /// A sorted file could not go back.
    #[error("another file is at the old place {0}")]
    PlaceTaken(String),
    /// The target of a copy is not a folder that is there.
    #[error("the target is no folder")]
    TargetNoFolder,
    /// The target lies in the source, or the source in it.
    #[error("the target and the source lie in each other")]
    TargetInSource,
    #[error("the target and another source, {0}, lie in each other")]
    TargetIsSource(String),
    #[error("the source holds no file")]
    NothingToCopy,
    /// Some files are not proven copies: the source did not change.
    #[error("{} file(s) were not copied", .0.len())]
    CopyFailed(Vec<CopyMiss>),
    #[error("the copy was cancelled")]
    CopyCancelled,
    /// The folder the source was copied from lacks files: no way back.
    #[error("the old folder lacks {0}")]
    OldFolderGone(String),
    /// A change of the source's folder waits: it is not read, sorted or copied meanwhile.
    #[error("a change to {} waits", .0.new_folder.display())]
    ChangeWaits(Box<WaitingChange>),
    /// The target folder went away, or another is at its path.
    #[error("the target folder is gone or another one")]
    TargetGone,
    #[error("no room left at the target")]
    TargetFull,
    /// Klecks reads recordings of the source.
    #[error("Klecks is reading recordings of this source")]
    InUse,
}

impl From<MaterialError> for ServiceError {
    fn from(error: MaterialError) -> Self {
        ServiceError::Material(MaterialProblem::Catalog(error))
    }
}

impl From<MaterialProblem> for ServiceError {
    fn from(problem: MaterialProblem) -> Self {
        ServiceError::Material(problem)
    }
}

impl MaterialProblem {
    /// The problem in `language`, with what it names.
    pub(crate) fn text(&self, language: Language) -> String {
        let named = |key: &str, detail: &str| language.text(key).replace("{detail}", detail);

        match self {
            MaterialProblem::Catalog(e) => named("error.material", &e.to_string()),
            MaterialProblem::NoSource(id) => named("error.noSource", id),
            MaterialProblem::SourceNotHere(id) => named("error.sourceNotHere", id),
            MaterialProblem::NoSuggestion(key) => named("error.noSuggestion", key),
            MaterialProblem::NoRole(id) => named("error.noRole", id),
            MaterialProblem::NotMissing(path) => named("error.notMissing", path),
            MaterialProblem::SlateNotFound { scene, shot } => language
                .text("error.slateNotFound")
                .replace("{scene}", scene)
                .replace("{shot}", shot),
            other => other.sort_text(language).unwrap_or_default(),
        }
    }
}
