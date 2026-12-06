//! The one error type of the crate.

use uuid::Uuid;

/// What can go wrong in the sheet's rules, exports and backup.
#[derive(Debug, thiserror::Error)]
pub enum VfxError {
    #[error("{kind} {id} not found")]
    NotFound { kind: &'static str, id: Uuid },
    #[error("schema {found} is newer than this app reads ({max})")]
    SchemaTooNew { found: u64, max: u32 },
    #[error("schema {found} is older than this app reads ({min})")]
    SchemaTooOld { found: u64, min: u32 },
    #[error("the span must be a number of hours of 0 or more")]
    BadSpan,
    #[error("the first day's name must end in a digit")]
    BadDayName,
    #[error("backup has no schema number")]
    NoSchema,
    #[error("Git conflict markers at line {line}")]
    Conflict { line: usize },
    #[error("invalid time {0:?}")]
    Time(String),
    #[error("{0:?} is no id")]
    BadId(String),
    #[error("invalid mark {0:?}")]
    Mark(String),
    #[error("no field {0:?} for this entity")]
    UnknownField(String),
    #[error("a name cannot be empty")]
    EmptyName,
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
