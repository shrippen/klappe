//! The one error type of the crate.

use klappe_unterwegs::FileError;
use uuid::Uuid;

/// What can go wrong in the sheet's rules, exports and device file.
#[derive(Debug, thiserror::Error)]
pub enum VfxError {
    #[error("{kind} {id} not found")]
    NotFound { kind: &'static str, id: Uuid },
    #[error("{}", FileError::SchemaTooNew { found: *found, max: *max })]
    SchemaTooNew { found: u64, max: u32 },
    #[error("schema {found} is older than this app reads ({min})")]
    SchemaTooOld { found: u64, min: u32 },
    #[error("the span must be a number of hours of 0 or more")]
    BadSpan,
    #[error("the first day's name must end in a digit")]
    BadDayName,
    #[error("{}", FileError::NoSchema)]
    NoSchema,
    #[error("{}", FileError::Conflict { line: *line })]
    Conflict { line: usize },
    #[error("{0:?} is no id")]
    BadId(String),
    #[error("no field {0:?} for this entity")]
    UnknownField(String),
    #[error("the picture takes letters and digits, the setup digits only")]
    BadSlate,
    #[error("the value does not fit field {0:?}")]
    BadValue(String),
    #[error("this kind of entity holds no field values")]
    NoValues,
    #[error("the kind {0:?} is not offered for a field of one's own yet")]
    KindNotOffered(&'static str),
    #[error("standard field {0:?} can only be switched off")]
    StandardField(String),
    #[error("export key {0:?} is empty, or clashes with another key")]
    BadKey(String),
    #[error("condition of field {0:?} must be another check field of its level")]
    BadCondition(String),
    #[error("filter name or strength {0:?} is empty, `-` as a name, or has `=` or `|`")]
    BadFilter(String),
    #[error("a voice note belongs to a take, not a splat")]
    VoiceOnSplat,
    #[error("the day has takes already")]
    DayHasTakes,
    #[error("field {0:?} is not asked with a new take")]
    NotAnAnswer(String),
    #[error("these two cannot be joined: the same entry, or already one")]
    NotJoinable,
    #[error(transparent)]
    Set(#[from] klappe_unterwegs::SetError),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("yaml: {0}")]
    Yaml(#[from] serde_norway::Error),
    #[error("the ZIP would pass the format's limits")]
    ZipTooBig,
}

impl From<klappe_zip::ZipTooBig> for VfxError {
    fn from(_: klappe_zip::ZipTooBig) -> Self {
        Self::ZipTooBig
    }
}

impl From<FileError> for VfxError {
    fn from(error: FileError) -> Self {
        match error {
            FileError::NoSchema => Self::NoSchema,
            FileError::SchemaTooNew { found, max } => Self::SchemaTooNew { found, max },
            FileError::Conflict { line } => Self::Conflict { line },
        }
    }
}
