//! The one error type of the crate.

use klappe_unterwegs::FileError;
use uuid::Uuid;

/// What can go wrong when reading, writing or changing the viewfinder's data.
#[derive(Debug, thiserror::Error)]
pub enum SucherError {
    #[error("still {0} not found")]
    NotFound(Uuid),
    #[error("{}", FileError::NoSchema)]
    NoSchema,
    #[error("{}", FileError::SchemaTooNew { found: *found, max: *max })]
    SchemaTooNew { found: u64, max: u32 },
    #[error("{}", FileError::Conflict { line: *line })]
    Conflict { line: usize },
    #[error("focal length and format size must be above 0, the frame's ratio 0.2 to 10")]
    OutOfBounds,
    #[error("yaml: {0}")]
    Yaml(#[from] serde_norway::Error),
}

impl From<FileError> for SucherError {
    fn from(error: FileError) -> Self {
        match error {
            FileError::NoSchema => Self::NoSchema,
            FileError::SchemaTooNew { found, max } => Self::SchemaTooNew { found, max },
            FileError::Conflict { line } => Self::Conflict { line },
        }
    }
}
