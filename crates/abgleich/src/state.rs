use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const SCHEMA: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum AbgleichError {
    #[error("sync state is not valid YAML: {0}")]
    Yaml(String),
    #[error("sync state has schema {found}, this program knows up to {SCHEMA}")]
    Newer { found: u32 },
}

/// A path as both sides had it at the last sync.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub hash: String,
    pub etag: String,
    /// The server file's size and last-modified at the sync, for servers without ETags.
    pub size: u64,
    pub modified: String,
}

/// What the last sync left: per path (NFC), what both sides had, and the server folder
/// (`ziel`) it was made against. A state for another folder counts as none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    ziel: String,
    files: BTreeMap<String, Seen>,
}

#[derive(Serialize)]
struct Doc<'a> {
    schema: u32,
    ziel: &'a str,
    files: &'a BTreeMap<String, Seen>,
}

#[derive(Deserialize)]
struct Head {
    schema: u32,
}

#[derive(Deserialize)]
struct Body {
    #[serde(default)]
    ziel: String,
    #[serde(default)]
    files: BTreeMap<String, Seen>,
}

impl State {
    /// No file remembered yet for the server folder `ziel`.
    pub fn new(ziel: &str) -> State {
        State {
            ziel: ziel.to_string(),
            files: BTreeMap::new(),
        }
    }

    pub fn ziel(&self) -> &str {
        &self.ziel
    }

    /// `path` must be NFC, as `Step::path` is.
    pub fn get(&self, path: &str) -> Option<&Seen> {
        self.files.get(path)
    }

    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// Parses YAML text; a newer schema than this program's is refused before anything else
    /// is read, so a later format never gets half understood.
    pub fn parse(text: &str) -> Result<State, AbgleichError> {
        let head: Head = serde_norway::from_str(text).map_err(yaml_error)?;
        if head.schema > SCHEMA {
            return Err(AbgleichError::Newer { found: head.schema });
        }
        let body: Body = serde_norway::from_str(text).map_err(yaml_error)?;

        Ok(State {
            ziel: body.ziel,
            files: body.files,
        })
    }

    pub fn write(&self) -> Result<String, AbgleichError> {
        let doc = Doc {
            schema: SCHEMA,
            ziel: &self.ziel,
            files: &self.files,
        };

        serde_norway::to_string(&doc).map_err(yaml_error)
    }
}

fn yaml_error(e: serde_norway::Error) -> AbgleichError {
    AbgleichError::Yaml(e.to_string())
}

/// What applying one step left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Both sides now hold this: the local hash and the server's ETag after the step.
    Synced(Seen),
    /// The path is gone on both sides.
    Gone,
}

/// The state after a run against `ziel`: `old` with each applied path (`Step::path`) replaced
/// or dropped. Paths without an outcome (unresolved conflicts, failed steps, skipped files)
/// keep their old entry; an `old` made for another folder is forgotten first.
pub fn next_state(old: &State, ziel: &str, applied: &[(String, Outcome)]) -> State {
    let mut files = if old.ziel == ziel {
        old.files.clone()
    } else {
        BTreeMap::new()
    };
    for (path, outcome) in applied {
        match outcome {
            Outcome::Synced(seen) => {
                files.insert(path.clone(), seen.clone());
            }
            Outcome::Gone => {
                files.remove(path);
            }
        }
    }

    State {
        ziel: ziel.to_string(),
        files,
    }
}
