//! The one error type of the crate.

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
