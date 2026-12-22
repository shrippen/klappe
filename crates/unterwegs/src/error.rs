//! The error types of the crate.

/// What can go wrong when reading a mark, a stamp or a name.
#[derive(Debug, thiserror::Error)]
pub enum SetError {
    #[error("invalid time {0:?}")]
    Time(String),
    #[error("invalid mark {0:?}")]
    Mark(String),
    #[error("a name cannot be empty")]
    EmptyName,
}

/// Why a device file is not read. The modules pass these on as their own errors.
#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error("device file has no schema number")]
    NoSchema,
    #[error("schema {found} is newer than this app reads ({max})")]
    SchemaTooNew { found: u64, max: u32 },
    #[error("Git conflict markers at line {line}")]
    Conflict { line: usize },
}
