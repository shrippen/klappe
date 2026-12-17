//! What can go wrong with the material, and its words.

use klappe_material::{MaterialError, TemplateError};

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
