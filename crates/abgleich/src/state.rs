use std::collections::BTreeMap;

use percent_encoding::{percent_decode_str, percent_encode, AsciiSet, NON_ALPHANUMERIC};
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
    /// No file remembered yet for the server folder `ziel`, stored in one form: no trailing
    /// `/`, scheme and host in lower case, percent escapes decoded and re-encoded in capitals,
    /// except `%2F` (`HTTPS://Cloud/dav/%66ilm/` is `https://cloud/dav/film`).
    pub fn new(ziel: &str) -> State {
        State {
            ziel: norm_ziel(ziel),
            files: BTreeMap::new(),
        }
    }

    pub fn ziel(&self) -> &str {
        &self.ziel
    }

    /// The server folder below `account` (an address as `address` takes it) this state is
    /// for, as it was given to `address`; `None` if there is none, or it is for another account.
    pub fn folder(&self, account: &str) -> Option<String> {
        let rest = self
            .ziel
            .strip_prefix(&norm_ziel(account))?
            .strip_prefix('/')
            .filter(|rest| !rest.is_empty())?;

        Some(percent_decode_str(rest).decode_utf8_lossy().into_owned())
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
            ziel: norm_ziel(&body.ziel),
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

/// The address of server folder `folder` below `account` (`https://cloud/dav/files/anna/`),
/// to make a `State` for. A `%` in a name is written `%25`, so the normal form (which decodes
/// `%XX`) cannot turn `a%20b` into `a b`; `State::folder` reads it back.
pub fn address(account: &str, folder: &str) -> String {
    let folder = folder.replace('%', "%25");

    format!("{}/{folder}", account.trim_end_matches('/'))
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
    let ziel = norm_ziel(ziel);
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

    State { ziel, files }
}

/// What a segment of a path keeps unescaped: unreserved characters and `:@`.
const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b':')
    .remove(b'@');

/// The one form of a folder address, see `State::new`.
pub(crate) fn norm_ziel(ziel: &str) -> String {
    let ziel = ziel.trim_end_matches('/');
    let (head, rest) = match ziel.split_once("://") {
        Some((scheme, rest)) => (format!("{}://", scheme.to_lowercase()), rest),
        None => (String::new(), ziel),
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => rest.split_at(i),
        None => (rest, ""),
    };
    let authority = match authority.rsplit_once('@') {
        Some((user, host)) => format!("{user}@{}", host.to_lowercase()),
        None => authority.to_lowercase(),
    };

    format!("{head}{authority}{}", recode(path))
}

/// Decodes `%XX` and encodes again: everything but `SEGMENT` as `%` and two capitals. Segment
/// by segment, so an escaped `/` (`%2F`) stays escaped and `a%2Fb` and `a/b` remain two folders.
fn recode(path: &str) -> String {
    let segments: Vec<String> = path
        .split('/')
        .map(|segment| {
            let bytes: Vec<u8> = percent_decode_str(segment).collect();

            percent_encode(&bytes, SEGMENT).to_string()
        })
        .collect();

    segments.join("/")
}
