//! The files of the WebDAV sync (D-73): the project's files as the sync sees them, one file
//! by a checked relative path, and what the sync keeps on this machine.
//!
//! ```text
//! <project>/...                          sync_files, read/write/remove_sync_file
//! <config>/klappe/abgleich/<key>.yaml        the state of one project (key: sync_key of its folder)
//! <config>/klappe/abgleich/<key>.konto.yaml  its account: address and user, never the password
//! ```
//! Nothing hidden (a name starting with `.`: `.git`, `.sicherung`, locks) and no symbolic
//! link is listed. A path handed in by the sync, which comes from a server, is checked again
//! before anything is read or written.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use twox_hash::xxhash3_128::Hasher;

use crate::error::StoreError;
use crate::files::{self, io_err};
use crate::material::config_dir;

const KONTO_SUFFIX: &str = "konto";
const STATE_DIR: &str = "abgleich";
const STATE_EXT: &str = "yaml";
const HIDDEN_PREFIX: char = '.';
const SEPARATOR: char = '/';
/// Not allowed in a path: a Windows separator or drive.
const FORBIDDEN: [char; 2] = ['\\', ':'];

/// One file of a project folder as the sync compares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncFile {
    /// Relative to the project folder, `/`-separated.
    pub path: String,
    pub size: u64,
    /// XXH3-128 of the content, 32 lower-case hex digits.
    pub hash: String,
}

/// The hash of `bytes` as `SyncFile::hash` has it.
pub fn sync_hash(bytes: &[u8]) -> String {
    format!("{:032x}", Hasher::oneshot(bytes))
}

/// The account file of project `dir` (D-73: an account per project, kept on this machine):
/// beside its state, `<key>.konto.yaml`.
pub fn konto_file(dir: &Path) -> Result<PathBuf, StoreError> {
    Ok(config_dir()?
        .join(STATE_DIR)
        .join(format!("{}.{KONTO_SUFFIX}.{STATE_EXT}", sync_key(dir)?)))
}

/// Removes the account file; gone already is fine.
pub fn remove_konto(file: &Path) -> Result<(), StoreError> {
    remove_if_there(file)
}

/// Renames the state and account files of the project whose key was `from` to those of its
/// folder `to`, after the folder moved or was renamed; files not there are left out.
pub fn move_sync_files(from: &str, to: &Path) -> Result<(), StoreError> {
    let dir = config_dir()?.join(STATE_DIR);
    let key = sync_key(to)?;

    for suffix in [STATE_EXT.to_string(), format!("{KONTO_SUFFIX}.{STATE_EXT}")] {
        let old = dir.join(format!("{from}.{suffix}"));
        let new = dir.join(format!("{key}.{suffix}"));
        match fs::rename(&old, &new) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_err(&old, e)),
        }
    }

    Ok(())
}

/// The name of project `dir` in this machine's sync files: the hash of its canonical path, so
/// two spellings of one folder share it. A moved folder takes its files along
/// (`move_sync_files`).
pub fn sync_key(dir: &Path) -> Result<String, StoreError> {
    let canonical = fs::canonicalize(dir).map_err(|e| io_err(dir, e))?;
    Ok(sync_hash(canonical.to_string_lossy().as_bytes()))
}

/// The bytes of the account file; `None` if there is none.
pub fn read_konto(file: &Path) -> Result<Option<Vec<u8>>, StoreError> {
    match fs::read(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_err(file, e)),
    }
}

pub fn write_konto(file: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    files::write_atomic(file, bytes)
}

/// The file holding the sync state of project `dir`: named by the hash of its canonical path,
/// so two spellings of one folder share it. The state lies outside the project.
pub fn state_file(dir: &Path) -> Result<PathBuf, StoreError> {
    let name = sync_key(dir)?;

    Ok(config_dir()?
        .join(STATE_DIR)
        .join(format!("{name}.{STATE_EXT}")))
}

/// The state text; `None` if there is none (or it cannot be read: then there is no state).
pub fn read_state(file: &Path) -> Option<String> {
    fs::read_to_string(file).ok()
}

pub fn write_state(file: &Path, text: &str) -> Result<(), StoreError> {
    files::write_atomic(file, text.as_bytes())
}

/// Removes the state; none there is fine.
pub fn remove_state(file: &Path) -> Result<(), StoreError> {
    remove_if_there(file)
}

/// Every file below `dir`, sorted by path: not what starts with `.`, no symbolic link (not
/// followed), no name that is not UTF-8.
pub fn sync_files(dir: &Path) -> Result<Vec<SyncFile>, StoreError> {
    let mut found = Vec::new();
    // A work list, not recursion: no depth of folders can overflow the stack.
    let mut levels = vec![(dir.to_path_buf(), String::new())];
    while let Some((folder, prefix)) = levels.pop() {
        for entry in fs::read_dir(&folder).map_err(|e| io_err(&folder, e))? {
            let entry = entry.map_err(|e| io_err(&folder, e))?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            // Only for cost (no hashing of `.git`); `klappe_abgleich::plan` is the rule.
            if name.starts_with(HIDDEN_PREFIX) {
                continue;
            }

            let path = entry.path();
            let kind = entry.file_type().map_err(|e| io_err(&path, e))?;
            let relative = format!("{prefix}{name}");
            if kind.is_dir() {
                levels.push((path, format!("{relative}{SEPARATOR}")));
                continue;
            }
            if !kind.is_file() {
                continue;
            }

            let bytes = fs::read(&path).map_err(|e| io_err(&path, e))?;
            found.push(SyncFile {
                path: relative,
                size: bytes.len() as u64,
                hash: sync_hash(&bytes),
            });
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(found)
}

/// The bytes of `path` below `dir`; `None` if the file is not there.
pub fn read_sync_file(dir: &Path, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
    let target = checked(dir, path)?;
    match fs::read(&target) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_err(&target, e)),
    }
}

/// Writes `path` below `dir` whole (temp file, then rename), making missing folders.
pub fn write_sync_file(dir: &Path, path: &str, bytes: &[u8]) -> Result<(), StoreError> {
    let target = checked(dir, path)?;
    files::require_dir(dir)?;

    files::write_atomic(&target, bytes)
}

/// Removes `path` below `dir`; none there is fine, emptied folders stay.
pub fn remove_sync_file(dir: &Path, path: &str) -> Result<(), StoreError> {
    let target = checked(dir, path)?;

    remove_if_there(&target)
}

fn remove_if_there(file: &Path) -> Result<(), StoreError> {
    match fs::remove_file(file) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_err(file, e)),
    }
}

/// Is `path` made of plain parts only: not empty, no empty, `.` or `..` part, nothing hidden,
/// no `\` or `:`, no control character, not absolute?
fn is_simple(path: &str) -> bool {
    if path.contains(FORBIDDEN) || path.contains(char::is_control) {
        return false;
    }

    path.split(SEPARATOR)
        .all(|part| !part.is_empty() && !part.starts_with(HIDDEN_PREFIX))
}

/// `dir` joined with `path`, if `path` is simple and no part of it that is there is a
/// symbolic link: a write can then never land outside `dir`.
fn checked(dir: &Path, path: &str) -> Result<PathBuf, StoreError> {
    if !is_simple(path) {
        return Err(StoreError::BadPath {
            path: path.to_string(),
        });
    }

    unlinked(dir, path)
}

/// `dir` joined with `path` (parts with `/` between), if no part that is there is a symbolic
/// link.
pub(crate) fn unlinked(dir: &Path, path: &str) -> Result<PathBuf, StoreError> {
    let bad = || StoreError::BadPath {
        path: path.to_string(),
    };

    let mut target = dir.to_path_buf();
    for part in path.split(SEPARATOR) {
        target.push(part);
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.file_type().is_symlink() => return Err(bad()),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => return Err(io_err(&target, e)),
        }
    }

    Ok(dir.join(path))
}
