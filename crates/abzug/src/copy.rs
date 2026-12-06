//! Scanning the card and copying one file to all targets in a single read.
//!
//! ```text
//! card file --read once--> hash
//!                      |-> target A/<name>.abzug-teil -> rename
//!                      '-> target B/<name>.abzug-teil -> rename
//! ```

use crate::error::{io_at, AbzugError};
use crate::verify::{hash_on_disk, new_hasher, CHUNK};
use jiff::Timestamp;
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

/// Suffix of a file that is still being written.
const PART_SUFFIX: &str = ".abzug-teil";

/// A regular file on the card.
#[derive(Debug, Clone)]
pub(crate) struct SourceFile {
    pub(crate) abs: PathBuf,
    /// The folder on the card, `/`-separated, empty at the root.
    pub(crate) dir: String,
    pub(crate) name: String,
    pub(crate) size: u64,
    pub(crate) modified: Timestamp,
}

/// What happened to one file at one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TargetState {
    Written,
    /// Same size and hash was already there.
    Skipped,
    /// A different file is there; left alone.
    Conflict,
    Failed(String),
}

/// A file's result over all targets.
#[derive(Debug, Clone)]
pub(crate) struct FileOutcome {
    pub(crate) name: String,
    /// Path below a target.
    pub(crate) rel: PathBuf,
    pub(crate) size: u64,
    /// `None` when the card file could not be read.
    pub(crate) hash: Option<u128>,
    pub(crate) modified: Timestamp,
    /// One per target, in target order.
    pub(crate) targets: Vec<TargetState>,
}

/// All regular files below `root`, sorted. Links and special files are left out.
pub(crate) fn scan(root: &Path) -> Result<Vec<SourceFile>, AbzugError> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).map_err(io_at(&dir))? {
            let entry = entry.map_err(io_at(&dir))?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path).map_err(io_at(&path))?;
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            if meta.is_file() {
                files.push(source_file(root, path, &meta)?);
            }
        }
    }
    files.sort_by(|a, b| (&a.dir, &a.name).cmp(&(&b.dir, &b.name)));
    Ok(files)
}

fn source_file(root: &Path, abs: PathBuf, meta: &fs::Metadata) -> Result<SourceFile, AbzugError> {
    let utf8 = |p: &Path| {
        p.to_str()
            .map(str::to_string)
            .ok_or_else(|| AbzugError::Report {
                path: abs.clone(),
                reason: "name is not valid UTF-8".to_string(),
            })
    };
    let rel = abs.strip_prefix(root).unwrap_or(&abs);
    let name = utf8(Path::new(rel.file_name().unwrap_or_default()))?;
    let dir = utf8(rel.parent().unwrap_or(Path::new("")))?.replace('\\', "/");
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| Timestamp::try_from(t).ok())
        .unwrap_or(Timestamp::UNIX_EPOCH);
    Ok(SourceFile {
        abs,
        dir,
        name,
        size: meta.len(),
        modified,
    })
}

/// A target slot while a file streams.
enum Slot {
    Open {
        part: PathBuf,
        dest: PathBuf,
        out: File,
    },
    /// An equal-sized file exists; its hash is compared after the read.
    Same(PathBuf),
    Done(TargetState),
}

fn part_path(dest: &Path) -> PathBuf {
    let mut name = dest.file_name().unwrap_or_default().to_os_string();
    name.push(PART_SUFFIX);
    dest.with_file_name(name)
}

/// A new, empty file at `path`. Whatever stands there (a part file left by a stopped run, or a
/// link that would lead onto the card) is removed first, not followed: `create_new` never opens
/// through a link.
pub(crate) fn create_fresh(path: &Path) -> std::io::Result<File> {
    if fs::symlink_metadata(path).is_ok() {
        fs::remove_file(path)?;
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
}

fn open_slot(dest: PathBuf, size: u64) -> Slot {
    match fs::symlink_metadata(&dest) {
        Ok(meta) if meta.is_file() && meta.len() == size => return Slot::Same(dest),
        Ok(_) => return Slot::Done(TargetState::Conflict),
        Err(err) if err.kind() != ErrorKind::NotFound => {
            return Slot::Done(TargetState::Failed(err.to_string()));
        }
        Err(_) => {}
    }
    let part = part_path(&dest);
    let created = dest
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| create_fresh(&part));
    match created {
        Ok(out) => Slot::Open { part, dest, out },
        Err(err) => Slot::Done(TargetState::Failed(format!("{}: {err}", part.display()))),
    }
}

/// Writes `chunk` to every open slot; a slot that fails drops out alone.
fn write_chunk(slots: &mut [Slot], chunk: &[u8]) {
    for slot in slots.iter_mut() {
        let Slot::Open { part, out, .. } = slot else {
            continue;
        };
        let Err(err) = out.write_all(chunk) else {
            continue;
        };
        let state = TargetState::Failed(format!("{}: {err}", part.display()));
        let _ = fs::remove_file(&*part);
        *slot = Slot::Done(state);
    }
}

fn discard(slots: &[Slot]) {
    for slot in slots {
        if let Slot::Open { part, .. } = slot {
            let _ = fs::remove_file(part);
        }
    }
}

/// Syncs and renames a finished part file, or compares an existing file's hash.
fn finish_slot(slot: Slot, hash: u128) -> TargetState {
    match slot {
        Slot::Done(state) => state,
        // From the disk, as the check reads: a copy left unchecked by an aborted run must not
        // pass from the cache.
        Slot::Same(dest) => match hash_on_disk(&dest) {
            Ok(existing) if existing == hash => TargetState::Skipped,
            Ok(_) => TargetState::Conflict,
            Err(err) => TargetState::Failed(err.to_string()),
        },
        Slot::Open { part, dest, out } => {
            let done = out
                .sync_all()
                .and_then(|()| fs::rename(&part, &dest))
                .and_then(|()| sync_folder(&dest));
            match done {
                Ok(()) => TargetState::Written,
                Err(err) => {
                    let _ = fs::remove_file(&part);
                    TargetState::Failed(format!("{}: {err}", dest.display()))
                }
            }
        }
    }
}

/// Writes the folder entry of a renamed copy to the disk, so a power loss right after an `ok`
/// run cannot lose the name (Unix; Windows has no folder handle to sync).
fn sync_folder(dest: &Path) -> std::io::Result<()> {
    if cfg!(unix) {
        if let Some(folder) = dest.parent() {
            File::open(folder)?.sync_all()?;
        }
    }
    Ok(())
}

/// Reads `file` once, writes it to all `dests`, returns its hash and the state per
/// target. `on_bytes` gets the size of every chunk read. An unreadable card file is
/// an `Err`; a failing target only marks its own slot.
pub(crate) fn copy_file(
    file: &SourceFile,
    dests: Vec<PathBuf>,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(u128, Vec<TargetState>), AbzugError> {
    let mut slots: Vec<Slot> = dests.into_iter().map(|d| open_slot(d, file.size)).collect();
    match stream(file, &mut slots, on_bytes) {
        Ok(hash) => {
            let states = slots.into_iter().map(|s| finish_slot(s, hash)).collect();
            Ok((hash, states))
        }
        Err(err) => {
            discard(&slots);
            Err(err)
        }
    }
}

fn stream(
    file: &SourceFile,
    slots: &mut [Slot],
    on_bytes: &mut dyn FnMut(u64),
) -> Result<u128, AbzugError> {
    let mut input = File::open(&file.abs).map_err(io_at(&file.abs))?;
    let mut hasher = new_hasher();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = input.read(&mut buf).map_err(io_at(&file.abs))?;
        if n == 0 {
            return Ok(hasher.finish_128());
        }
        hasher.write(&buf[..n]);
        write_chunk(slots, &buf[..n]);
        on_bytes(n as u64);
    }
}
