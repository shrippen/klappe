//! The crate's one error type.

/// What can go wrong with a catalog.
#[derive(Debug, thiserror::Error)]
pub enum MaterialError {
    /// The file was written by a newer Klappe.
    #[error("catalog schema {found} is newer than the supported {known}")]
    NewerSchema { found: u32, known: u32 },
    /// The text is not a catalog.
    #[error("invalid catalog YAML: {0}")]
    Yaml(#[from] serde_norway::Error),
    /// The proposal names things only the caller can resolve to ids.
    #[error("proposal needs ids resolved by the caller")]
    NeedsResolve,
    /// No recording with this id.
    #[error("no recording {0}")]
    NoRecording(String),
}
