//! Moving the files of a source into other folders (D-68, M4), with a log to undo it.
//!
//! ```text
//! <project>/material/einsortiert/<source>-<time>.yaml   one log per run: old path, new path
//! <project>/material/einsortiert/vorlage.yaml            how the project sorts
//! <source folder>                                       files renamed, never overwritten
//! ```
//!
//! The log is written before the first file moves. A crash leaves it `running`, and `place`
//! tells for each of its moves where the file is, so the catalogue can follow the disk.

mod copy;

use std::collections::{BTreeSet, HashMap};
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

pub use copy::{
    copy_checked, folder_id, folders_overlap, free_bytes, holds_file, read_copy_logs,
    read_source_tree, remove_copy_log, write_copy_log, CopiedFile, CopyFault, CopyJob, CopyLog,
    CopyPlan, CopyState, FolderId, SourceTree, TreeFile,
};

use super::MATERIAL_DIR;
use crate::abgleich::unlinked;
use crate::error::StoreError;
use crate::files::{self, io_err};

const LOG_DIR: &str = "einsortiert";
const LOG_EXT: &str = "yaml";
/// The newest schema of a log this program reads.
const SCHEMA: u32 = 1;
/// The time in a log's name: in order of age, and fine enough for two runs in a row.
const NAME_TIME: &str = "%Y%m%dT%H%M%S%3f";
const NAME_SEPARATOR: char = '-';
/// In the machine's config folder: held while files move.
const LOCK_FILE: &str = "einsortieren.lock";
const HIDDEN_PREFIX: char = '.';
/// What splits or ends a path on Windows; elsewhere both are letters of a name.
#[cfg(windows)]
const FORBIDDEN: &[char] = &['\\', ':'];
#[cfg(not(windows))]
const FORBIDDEN: &[char] = &[];
const SETTINGS_FILE: &str = "vorlage.yaml";
/// The report `klappe-abzug` leaves in a target (`abzug/`).
const MANIFEST_PREFIX: &str = "abzug-";
const MANIFEST_SUFFIX: &str = ".yaml";

/// One file, by its old and its new path below the source folder (`/`-separated).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileMove {
    pub from: String,
    pub to: String,
}

/// How far a run got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MoveState {
    /// Files move, or the program ended while they did.
    Running,
    /// Files go back, or the program ended while they did.
    Undoing,
    Done,
}

/// One run: what was to move, and which machine did it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveLog {
    schema: u32,
    pub source: String,
    /// The device id (`this_device`): only this machine ends a run that was cut off.
    pub device: String,
    pub at: Timestamp,
    pub state: MoveState,
    pub moves: Vec<FileMove>,
}

/// Where the file of a move is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePlace {
    Old,
    New,
    /// A file is at both: one of them is another file.
    Both,
    /// At neither, e.g. because the drive is out.
    Gone,
}

impl MoveLog {
    /// The log of a run that starts now.
    pub fn new(source: &str, device: &str, moves: Vec<FileMove>) -> Self {
        MoveLog {
            schema: SCHEMA,
            source: source.to_string(),
            device: device.to_string(),
            at: Timestamp::now(),
            state: MoveState::Running,
            moves,
        }
    }

    fn file(&self, dir: &Path) -> Result<PathBuf, StoreError> {
        if !files::safe_name(&self.source) {
            return Err(StoreError::BadId {
                id: self.source.clone(),
            });
        }
        let time = self.at.strftime(NAME_TIME);
        let name = format!("{}{NAME_SEPARATOR}{time}.{LOG_EXT}", self.source);

        Ok(dir.join(MATERIAL_DIR).join(LOG_DIR).join(name))
    }
}

/// The logs of source `source` in the project `dir`, oldest first.
pub fn read_move_logs(dir: &Path, source: &str) -> Result<Vec<MoveLog>, StoreError> {
    let folder = dir.join(MATERIAL_DIR).join(LOG_DIR);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_err(&folder, e)),
    };

    let mut logs = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| io_err(&folder, e))?.path();
        let owner = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.rsplit_once(NAME_SEPARATOR));
        let right_ext = path.extension().is_some_and(|e| e == LOG_EXT);
        if !right_ext || owner.is_none_or(|(id, _)| id != source) {
            continue;
        }
        logs.push(read_log(&path)?);
    }
    logs.sort_by_key(|log| log.at);

    Ok(logs)
}

fn read_log(path: &Path) -> Result<MoveLog, StoreError> {
    let text = fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    let log: MoveLog = parse(path, &text)?;
    newer(path, log.schema)?;

    Ok(log)
}

/// Held while files move or their log is ended; let go when dropped.
#[derive(Debug)]
pub struct MoveLock(File);

/// Unlocks by hand: closing the file is not enough while a program just started (`ffprobe`)
/// still holds a copy of it.
impl Drop for MoveLock {
    fn drop(&mut self) {
        // The only error left is one closing the file settles as well.
        let _ = self.0.unlock();
    }
}

/// Takes the lock of this machine (`config` is the `klappe/` folder of the config dir);
/// `None` while another window or program holds it.
pub fn lock_moves(config: &Path) -> Result<Option<MoveLock>, StoreError> {
    fs::create_dir_all(config).map_err(|e| io_err(config, e))?;
    let path = config.join(LOCK_FILE);
    let file = File::create(&path).map_err(|e| io_err(&path, e))?;

    match file.try_lock() {
        Ok(()) => Ok(Some(MoveLock(file))),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(io_err(&path, e)),
    }
}

/// Writes the log whole; a log of the same source and time is replaced.
pub fn write_move_log(dir: &Path, log: &MoveLog) -> Result<(), StoreError> {
    let file = log.file(dir)?;
    files::require_dir(dir)?;
    write_yaml(&file, log)?;

    // The files may lie on another disk: the log must not be the one thing a power cut takes.
    let material = dir.join(MATERIAL_DIR);
    for folder in [&material.join(LOG_DIR), &material, dir] {
        files::sync_dir(folder);
    }
    Ok(())
}

/// Deletes the log; one that is not there is fine.
pub fn remove_move_log(dir: &Path, log: &MoveLog) -> Result<(), StoreError> {
    files::remove_file(&log.file(dir)?)
}

/// Renames the file below `root`. Refuses a new path that is taken, a path that is not plain
/// or runs through a symbolic link, and another file system (`CrossesDevices`).
pub fn move_file(root: &Path, step: &FileMove) -> Result<(), StoreError> {
    let from = plain(root, &step.from)?;
    let to = plain(root, &step.to)?;
    // Asked first: with the drive out, no folder is to be made where it was.
    if !files::exists(&from)? {
        return Err(io_err(&from, io::ErrorKind::NotFound.into()));
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
    }

    let moved = files::rename_new(&from, &to);
    // The folder that is empty now: the old one, or after a refusal the one just made.
    let left = if moved.is_ok() { &step.from } else { &step.to };
    drop_empty_dirs(root, left);
    moved
}

/// Removes the folders above `path` that are empty, up to `root`, which stays.
fn drop_empty_dirs(root: &Path, path: &str) {
    let mut folder = path;
    while let Some((parent, _)) = folder.rsplit_once('/') {
        // `remove_dir` takes empty folders only; a folder still in use ends the way up.
        if fs::remove_dir(root.join(parent)).is_err() {
            return;
        }
        folder = parent;
    }
}

/// Where the file of `step` is now.
pub fn file_place(root: &Path, step: &FileMove) -> Result<FilePlace, StoreError> {
    Ok(match (is_at(root, &step.from)?, is_at(root, &step.to)?) {
        (true, false) => FilePlace::Old,
        (false, true) => FilePlace::New,
        (true, true) => FilePlace::Both,
        (false, false) => FilePlace::Gone,
    })
}

/// Has the disk keep the moves before their log is ended: the folders they left and came to.
pub fn sync_moves(root: &Path, moves: &[FileMove]) {
    let folders: BTreeSet<&str> = moves
        .iter()
        .flat_map(|step| [step.from.as_str(), step.to.as_str()])
        .flat_map(|path| path.match_indices('/').map(|(at, _)| &path[..at]))
        .collect();

    files::sync_dir(root);
    for folder in folders {
        files::sync_dir(&root.join(folder));
    }
}

/// `root` joined with `path`, if every part is a plain name, none hidden (the scan passes
/// those over), and none is a symbolic link.
fn plain(root: &Path, path: &str) -> Result<PathBuf, StoreError> {
    let fit = |part: &str| !part.is_empty() && !part.starts_with(HIDDEN_PREFIX);
    if path.contains(FORBIDDEN) || !path.split('/').all(fit) {
        return Err(StoreError::BadPath {
            path: path.to_string(),
        });
    }

    unlinked(root, path)
}

/// How the disk spells paths below the source. Where `Ton` and `ton` are one folder (exFAT,
/// NTFS), a file moved to `Ton/T1.WAV` lies in the `ton` that was there.
#[derive(Debug)]
pub struct Spelling<'a> {
    root: &'a Path,
    /// The names in each folder asked for so far.
    names: HashMap<String, Vec<String>>,
}

impl<'a> Spelling<'a> {
    pub fn new(root: &'a Path) -> Self {
        Spelling {
            root,
            names: HashMap::new(),
        }
    }

    /// `path` as the disk spells it; a part that is not there stays as given.
    pub fn of(&mut self, path: &str) -> String {
        let mut spelled = String::new();
        for part in path.split('/') {
            let names = self
                .names
                .entry(spelled.clone())
                .or_insert_with(|| names_in(&self.root.join(&spelled)));
            let name = spelled_in(names, part);
            if !spelled.is_empty() {
                spelled.push('/');
            }
            spelled.push_str(name);
        }

        spelled
    }
}

fn names_in(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

/// The one of `names` that is `part`: as given, else in another case.
fn spelled_in<'a>(names: &'a [String], part: &'a str) -> &'a str {
    if names.iter().any(|name| name == part) {
        return part;
    }

    let lower = part.to_lowercase();
    names
        .iter()
        .find(|name| name.to_lowercase() == lower)
        .map_or(part, String::as_str)
}

/// Whether a file is at `path`. Never one at a path `move_file` refuses, such as a link: it
/// cannot have moved there.
fn is_at(root: &Path, path: &str) -> Result<bool, StoreError> {
    match plain(root, path) {
        Ok(path) => files::exists(&path),
        Err(StoreError::BadPath { .. }) => Ok(false),
        Err(error) => Err(error),
    }
}

/// How the project sorts: the template as typed and whether proxies get their folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortSettings {
    schema: u32,
    pub template: String,
    pub proxy_folder: bool,
}

impl SortSettings {
    pub fn new(template: &str, proxy_folder: bool) -> Self {
        SortSettings {
            schema: SCHEMA,
            template: template.to_string(),
            proxy_folder,
        }
    }
}

/// The project's settings for sorting; `None` before the first run.
pub fn read_sort_settings(dir: &Path) -> Result<Option<SortSettings>, StoreError> {
    let file = settings_file(dir);
    let Some(text) = files::read_optional(&file)? else {
        return Ok(None);
    };

    let settings: SortSettings = parse(&file, &text)?;
    newer(&file, settings.schema)?;
    Ok(Some(settings))
}

pub fn write_sort_settings(dir: &Path, settings: &SortSettings) -> Result<(), StoreError> {
    files::require_dir(dir)?;

    write_yaml(&settings_file(dir), settings)
}

fn settings_file(dir: &Path) -> PathBuf {
    dir.join(MATERIAL_DIR).join(LOG_DIR).join(SETTINGS_FILE)
}

fn parse<T: for<'de> Deserialize<'de>>(file: &Path, text: &str) -> Result<T, StoreError> {
    serde_norway::from_str(text).map_err(|e| StoreError::Parse {
        path: file.to_path_buf(),
        message: e.to_string(),
    })
}

/// Refuses a file a newer Klappe wrote.
fn newer(file: &Path, found: u32) -> Result<(), StoreError> {
    if found <= SCHEMA {
        return Ok(());
    }

    Err(StoreError::NewerFormat {
        path: file.to_path_buf(),
        found,
        supported: SCHEMA,
    })
}

fn write_yaml<T: Serialize>(file: &Path, value: &T) -> Result<(), StoreError> {
    let text = serde_norway::to_string(value).map_err(|e| StoreError::Encode {
        path: file.to_path_buf(),
        message: e.to_string(),
    })?;

    files::write_atomic(file, text.as_bytes())
}

/// Whether `klappe-abzug` left its reports in `root`: they name the files by their paths.
pub fn has_offload_lists(root: &Path) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };

    entries
        .flatten()
        .any(|entry| is_offload_list(&entry.file_name().to_string_lossy()))
}

/// Whether `name` is a report of `klappe-abzug`, `abzug-<time>.yaml`.
pub(super) fn is_offload_list(name: &str) -> bool {
    name.starts_with(MANIFEST_PREFIX) && name.ends_with(MANIFEST_SUFFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program started meanwhile (`ffprobe`) holds a copy of the open file for a moment.
    #[test]
    fn the_lock_ends_with_a_copy_open() {
        let config = std::env::temp_dir().join(format!("klappe-lock-{}", std::process::id()));
        let lock = lock_moves(&config).unwrap().unwrap();
        let _copy = lock.0.try_clone().unwrap();

        drop(lock);
        let again = lock_moves(&config).unwrap();
        fs::remove_dir_all(&config).unwrap();

        assert!(again.is_some());
    }

    /// A disk that tells `Ton` from `ton` holds the folder as it was made; the other kind
    /// holds only the spelling that was there.
    #[test]
    fn a_name_is_spelled_as_the_disk_does() {
        let names = |found: &[&str]| found.iter().map(|n| n.to_string()).collect::<Vec<_>>();

        assert_eq!(spelled_in(&names(&["ton", "Ton"]), "Ton"), "Ton");
        assert_eq!(spelled_in(&names(&["ton", "Bild"]), "Ton"), "ton");
        assert_eq!(spelled_in(&names(&["Bild"]), "Ton"), "Ton");
    }
}
