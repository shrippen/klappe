//! Copying a source's folder onto another drive (D-80, 6): the files, and the log of the change
//! from the old folder to the new one. The source is only ever read.
//!
//! ```text
//! source file ──read once, hashed──► <target>/dir/.klappe-<hash of path>.teil
//!                                    sync, read again from the disk, compare
//!                                    rename, only onto a free name
//! <project>/material/einsortiert/kopie-<source>-<time>.yaml   the change of folder
//! ```
//!
//! The log has a name `read_move_logs` passes over, so a Klappe without copying ignores it.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use twox_hash::xxhash3_128::Hasher;

use super::{FileMove, LOG_DIR, LOG_EXT, NAME_SEPARATOR, NAME_TIME, SCHEMA};
use crate::abgleich::unlinked;
use crate::error::StoreError;
use crate::files::{self, io_err};
use crate::material::MATERIAL_DIR;

const COPY_PREFIX: &str = "kopie-";
/// The newest schema of a copy log this program reads.
const COPY_SCHEMA: u32 = 1;
/// A file being written: hidden, so no scan takes it for material.
const PART_PREFIX: &str = ".klappe-";
const PART_SUFFIX: &str = ".teil";
const CHUNK: usize = 1 << 20;

/// One regular file below the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeFile {
    /// Below the source, `/`-separated.
    pub path: String,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// Everything below a source folder.
#[derive(Debug, Default)]
pub struct SourceTree {
    /// Every regular file, hidden ones and checksum lists too, sorted by path.
    pub files: Vec<TreeFile>,
    /// Links and special files: not followed and not copied.
    pub left_out: Vec<String>,
}

/// Why one file was not copied.
#[derive(Debug, thiserror::Error)]
pub enum CopyFault {
    #[error("cancelled")]
    Cancelled,
    /// The target folder itself is not there any more.
    #[error("the target folder is gone")]
    TargetGone,
    /// Another file is at its place in the target.
    #[error("another file is there")]
    Taken,
    /// The copy, read back, is not what was read from the source.
    #[error("the copy differs from the source")]
    Differs,
    /// The source is not what the checksum list says.
    #[error("the source differs from its checksum list")]
    Unlisted,
    /// No room left at the target, or a quota is reached: no other file fares better.
    #[error("no room at the target")]
    Full,
    #[error("{0}")]
    Io(io::Error),
}

impl From<io::Error> for CopyFault {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => CopyFault::Full,
            _ => CopyFault::Io(error),
        }
    }
}

/// What one file is copied by.
pub struct CopyJob<'a> {
    pub source: &'a Path,
    pub target: &'a Path,
    /// Its path below `source` and below `target`.
    pub step: &'a FileMove,
    /// The hash the source's checksum list has for it.
    pub listed: Option<u128>,
    pub cancel: &'a AtomicBool,
}

impl std::fmt::Debug for CopyJob<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CopyJob")
            .field("step", self.step)
            .finish_non_exhaustive()
    }
}

/// Lists everything below `root`.
pub fn read_source_tree(root: &Path) -> Result<SourceTree, StoreError> {
    let mut tree = SourceTree::default();
    walk_all(root, "", &mut tree)?;
    tree.files.sort_by(|a, b| a.path.cmp(&b.path));
    tree.left_out.sort();

    Ok(tree)
}

fn walk_all(dir: &Path, prefix: &str, tree: &mut SourceTree) -> Result<(), StoreError> {
    for entry in fs::read_dir(dir).map_err(|e| io_err(dir, e))? {
        let entry = entry.map_err(|e| io_err(dir, e))?;
        let path = entry.path();
        // A name that is not UTF-8 is listed as it shows; copying it then fails by name.
        let relative = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let meta = fs::symlink_metadata(&path).map_err(|e| io_err(&path, e))?;

        if meta.is_dir() {
            walk_all(&path, &format!("{relative}/"), tree)?;
            continue;
        }
        if !meta.is_file() {
            tree.left_out.push(relative);
            continue;
        }
        tree.files.push(TreeFile {
            path: relative,
            size: meta.len(),
            modified: meta.modified().ok(),
        });
    }

    Ok(())
}

/// Whether one folder is the other or lies in it, also by way of links or a second mount.
/// A folder that is not there overlaps only by its path.
pub fn folders_overlap(a: &Path, b: &Path) -> bool {
    let resolved = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let (a, b) = (resolved(a), resolved(b));

    lies_in(&a, &b) || lies_in(&b, &a)
}

fn lies_in(inner: &Path, outer: &Path) -> bool {
    inner
        .ancestors()
        .any(|folder| folder == outer || same_folder(folder, outer))
}

#[cfg(unix)]
fn same_folder(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    let id = |path: &Path| fs::metadata(path).ok().map(|m| (m.dev(), m.ino()));
    id(a).is_some_and(|found| id(b) == Some(found))
}

#[cfg(not(unix))]
fn same_folder(_a: &Path, _b: &Path) -> bool {
    false
}

/// Whether a plain file of `size` bytes is at `path` below `root`, with no link on the way.
pub fn holds_file(root: &Path, path: &str, size: u64) -> bool {
    let found = unlinked(root, path)
        .ok()
        .and_then(|file| fs::symlink_metadata(file).ok());

    found.is_some_and(|meta| meta.is_file() && meta.len() == size)
}

/// Which folder is at a path, to tell it from another put there later. Where the system
/// cannot say (not Unix), any folder is the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderId(u64, u64);

/// `None` when no folder is at `path`.
pub fn folder_id(path: &Path) -> Option<FolderId> {
    let meta = fs::metadata(path).ok().filter(fs::Metadata::is_dir)?;

    Some(id_of(&meta))
}

#[cfg(unix)]
fn id_of(meta: &fs::Metadata) -> FolderId {
    use std::os::unix::fs::MetadataExt;

    FolderId(meta.dev(), meta.ino())
}

#[cfg(not(unix))]
fn id_of(_meta: &fs::Metadata) -> FolderId {
    FolderId(0, 0)
}

/// Free bytes on the volume of `path`; `None` where this cannot be told without `unsafe`.
#[cfg(target_os = "linux")]
pub fn free_bytes(path: &Path) -> Option<u64> {
    let stat = rustix::fs::statvfs(path).ok()?;

    Some(stat.f_bavail.saturating_mul(stat.f_frsize))
}

#[cfg(not(target_os = "linux"))]
pub fn free_bytes(_path: &Path) -> Option<u64> {
    None
}

/// Copies one file and proves the copy: written beside its place, synced, read back, compared
/// and only then given its name, which must be free. A file of the same content that is there
/// already counts as copied. `on_bytes` gets the size of each piece read.
pub fn copy_checked(job: &CopyJob, on_bytes: &mut dyn FnMut(u64)) -> Result<(), CopyFault> {
    let done = copy_below(job, on_bytes);
    // Whatever failed: with the target gone, no other file fares better.
    if done.is_err() && !job.target.is_dir() {
        return Err(CopyFault::TargetGone);
    }

    done
}

fn copy_below(job: &CopyJob, on_bytes: &mut dyn FnMut(u64)) -> Result<(), CopyFault> {
    let from = job.source.join(&job.step.from);
    // No link in the target leads the copy elsewhere, least of all into the source.
    let to = unlinked(job.target, &job.step.to).map_err(|error| match error {
        StoreError::Io { source, .. } => source.into(),
        _ => CopyFault::Taken,
    })?;

    match fs::symlink_metadata(&to) {
        Ok(meta) if meta.is_file() => return same_already(job, &from, &to, on_bytes),
        Ok(_) => return Err(CopyFault::Taken),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    make_folders(job.target, &job.step.to)?;
    let parent = to.parent().ok_or(CopyFault::Taken)?;

    let mut name = Hasher::new();
    name.write(job.step.to.as_bytes());
    let part = parent.join(format!(
        "{PART_PREFIX}{:032x}{PART_SUFFIX}",
        name.finish_128()
    ));
    let done = write_part(job, &from, &part, on_bytes).and_then(|()| {
        files::rename_new(&part, &to).map_err(|error| match error {
            StoreError::Io { source, .. } if source.kind() != io::ErrorKind::AlreadyExists => {
                source.into()
            }
            _ => CopyFault::Taken,
        })?;
        files::sync_dir(parent);
        Ok(())
    });
    if done.is_err() {
        let _ = fs::remove_file(&part);
    }

    done
}

/// Makes the folders above `path` below `root`, one by one: never `root` itself, as with the
/// drive out no folder is to be made where it was.
fn make_folders(root: &Path, path: &str) -> io::Result<()> {
    let Some((folders, _)) = path.rsplit_once('/') else {
        return Ok(());
    };

    let mut folder = root.to_path_buf();
    for part in folders.split('/') {
        folder.push(part);
        match fs::create_dir(&folder) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
            _ => {}
        }
    }

    Ok(())
}

fn same_already(
    job: &CopyJob,
    from: &Path,
    to: &Path,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(), CopyFault> {
    let source = hash_file(from, job.cancel, on_bytes)?;
    if job.listed.is_some_and(|hash| hash != source) {
        return Err(CopyFault::Unlisted);
    }
    if hash_file(to, job.cancel, &mut |_| {})? != source {
        return Err(CopyFault::Taken);
    }

    Ok(())
}

/// Writes the part file with the source's time and compares it, read from the disk.
fn write_part(
    job: &CopyJob,
    from: &Path,
    part: &Path,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(), CopyFault> {
    let mut input = File::open(from)?;
    let modified = input.metadata()?.modified().ok();
    // What a stopped run left, or a link: removed, never written through.
    if fs::symlink_metadata(part).is_ok() {
        fs::remove_file(part)?;
    }
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(part)?;

    let source = stream(&mut input, &mut out, job.cancel, on_bytes)?;
    if let Some(modified) = modified {
        out.set_modified(modified)?;
    }
    out.sync_all()?;
    drop(out);

    if job.listed.is_some_and(|hash| hash != source) {
        return Err(CopyFault::Unlisted);
    }
    if hash_file(part, job.cancel, &mut |_| {})? != source {
        return Err(CopyFault::Differs);
    }

    Ok(())
}

/// Writes `input` to `out` in pieces and returns the XXH3-128 of what was read.
fn stream(
    input: &mut File,
    out: &mut File,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<u128, CopyFault> {
    let mut hasher = Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(CopyFault::Cancelled);
        }
        let n = input.read(&mut buf)?;
        if n == 0 {
            return Ok(hasher.finish_128());
        }
        hasher.write(&buf[..n]);
        out.write_all(&buf[..n])?;
        on_bytes(n as u64);
    }
}

/// The XXH3-128 of a file, from the medium where the system allows it (Linux).
fn hash_file(
    path: &Path,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<u128, CopyFault> {
    let mut file = File::open(path)?;
    forget_cached(&file);

    let mut hasher = Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(CopyFault::Cancelled);
        }
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hasher.finish_128());
        }
        hasher.write(&buf[..n]);
        on_bytes(n as u64);
    }
}

#[cfg(target_os = "linux")]
fn forget_cached(file: &File) {
    // Only advice: when the kernel ignores it, the check still compares the bytes.
    let _ = rustix::fs::fadvise(file, 0, None, rustix::fs::Advice::DontNeed);
}

#[cfg(not(target_os = "linux"))]
fn forget_cached(_file: &File) {}

/// How far the change of folder got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CopyState {
    /// All files are copied and proven; the source is becoming the new folder.
    Switching,
    /// Source and catalogue name the new folder, only the checksum list is owed: never taken
    /// back from here.
    Listing,
    /// The source is becoming the old folder again.
    Undoing,
    Done,
}

/// The change of a source from one folder to a proven copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyLog {
    schema: u32,
    pub source: String,
    /// The device id: the folders are this machine's.
    pub device: String,
    pub at: Timestamp,
    pub state: CopyState,
    pub old_folder: PathBuf,
    pub new_folder: PathBuf,
    /// The files that have another path in the new folder.
    pub moves: Vec<FileMove>,
    /// Every file that was copied.
    pub files: Vec<CopiedFile>,
}

/// A copied file by its old path, with what tells it from another of that name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopiedFile {
    pub path: String,
    pub size: u64,
}

/// What a copy log is made of.
#[derive(Debug)]
pub struct CopyPlan {
    pub old_folder: PathBuf,
    pub new_folder: PathBuf,
    pub moves: Vec<FileMove>,
    pub files: Vec<CopiedFile>,
}

impl CopyLog {
    /// The log of a change that starts now.
    pub fn new(source: &str, device: &str, plan: CopyPlan) -> Self {
        CopyLog {
            schema: COPY_SCHEMA,
            source: source.to_string(),
            device: device.to_string(),
            at: Timestamp::now(),
            state: CopyState::Switching,
            old_folder: plan.old_folder,
            new_folder: plan.new_folder,
            moves: plan.moves,
            files: plan.files,
        }
    }

    fn file(&self, dir: &Path) -> Result<PathBuf, StoreError> {
        if !files::safe_name(&self.source) {
            return Err(StoreError::BadId {
                id: self.source.clone(),
            });
        }
        let time = self.at.strftime(NAME_TIME);
        let name = format!(
            "{COPY_PREFIX}{}{NAME_SEPARATOR}{time}.{LOG_EXT}",
            self.source
        );

        Ok(dir.join(MATERIAL_DIR).join(LOG_DIR).join(name))
    }
}

/// The copies of source `source` in the project `dir`, oldest first.
pub fn read_copy_logs(dir: &Path, source: &str) -> Result<Vec<CopyLog>, StoreError> {
    let folder = dir.join(MATERIAL_DIR).join(LOG_DIR);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_err(&folder, e)),
    };

    let prefix = format!("{COPY_PREFIX}{source}{NAME_SEPARATOR}");
    let mut logs = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| io_err(&folder, e))?.path();
        let ours = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(&prefix));
        if !ours || path.extension().is_none_or(|e| e != LOG_EXT) {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| io_err(&path, e))?;
        let log: CopyLog = files::parse_yaml(&path, &text)?;
        files::check_schema(&path, log.schema, SCHEMA)?;
        logs.push(log);
    }
    logs.sort_by_key(|log| log.at);

    Ok(logs)
}

/// Writes the log whole and has the disk keep it.
pub fn write_copy_log(dir: &Path, log: &CopyLog) -> Result<(), StoreError> {
    let file = log.file(dir)?;
    files::require_dir(dir)?;
    files::write_yaml(&file, log)?;

    let material = dir.join(MATERIAL_DIR);
    for folder in [&material.join(LOG_DIR), &material, dir] {
        files::sync_dir(folder);
    }
    Ok(())
}

/// Deletes the log; one that is not there is fine.
pub fn remove_copy_log(dir: &Path, log: &CopyLog) -> Result<(), StoreError> {
    files::remove_file(&log.file(dir)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_and_a_quota_are_told_apart() {
        for kind in [io::ErrorKind::StorageFull, io::ErrorKind::QuotaExceeded] {
            assert!(matches!(
                CopyFault::from(io::Error::from(kind)),
                CopyFault::Full
            ));
        }
        let denied = io::Error::from(io::ErrorKind::PermissionDenied);
        assert!(matches!(CopyFault::from(denied), CopyFault::Io(_)));
    }
}
