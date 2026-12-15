//! The one error type of the crate.

use uuid::Uuid;

/// What can go wrong when reading, writing or changing the viewfinder's data.
#[derive(Debug, thiserror::Error)]
pub enum SucherError {
    #[error("still {0} not found")]
    NotFound(Uuid),
    #[error("device file has no schema number")]
    NoSchema,
    #[error("schema {found} is newer than this app reads ({max})")]
    SchemaTooNew { found: u64, max: u32 },
    #[error("Git conflict markers at line {line}")]
    Conflict { line: usize },
    #[error("focal length and format size must be above 0, the frame's ratio 0.2 to 10")]
    OutOfBounds,
    #[error(transparent)]
    Set(#[from] klappe_unterwegs::SetError),
    #[error("yaml: {0}")]
    Yaml(#[from] serde_norway::Error),
}
