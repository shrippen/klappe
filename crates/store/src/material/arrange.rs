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

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::MATERIAL_DIR;
use crate::abgleich::checked;
use crate::error::StoreError;
use crate::files::{self, io_err};

const LOG_DIR: &str = "einsortiert";
const LOG_EXT: &str = "yaml";
/// The newest schema of a log this program reads.
const SCHEMA: u32 = 1;
/// The time in a log's name: in order of age, and fine enough for two runs in a row.
const NAME_TIME: &str = "%Y%m%dT%H%M%S%3f";
const NAME_SEPARATOR: char = '-';
const SETTINGS_FILE: &str = "vorlage.yaml";
/// What `klappe-abzug` leaves in a target (`abzug/`): its manifests and the ASC MHL history.
const MANIFEST_PREFIX: &str = "abzug-";
const MANIFEST_SUFFIX: &str = ".yaml";
const MHL_DIR: &str = "ascmhl";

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
    /// At neither path, or at both.
    Unclear,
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

/// Writes the log whole; a log of the same source and time is replaced.
pub fn write_move_log(dir: &Path, log: &MoveLog) -> Result<(), StoreError> {
    let file = log.file(dir)?;
    files::require_dir(dir)?;

    write_yaml(&file, log)
}

/// Deletes the log; one that is not there is fine.
pub fn remove_move_log(dir: &Path, log: &MoveLog) -> Result<(), StoreError> {
    files::remove_file(&log.file(dir)?)
}

/// Renames the file below `root`. Refuses a new path that is taken, a path that is not plain
/// or runs through a symbolic link, and another file system (`CrossesDevices`).
pub fn move_file(root: &Path, step: &FileMove) -> Result<(), StoreError> {
    let from = checked(root, &step.from)?;
    let to = checked(root, &step.to)?;
    // A rename replaces what is there, so it is asked first.
    if files::exists(&to)? {
        return Err(io_err(&to, io::ErrorKind::AlreadyExists.into()));
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
    }

    let moved = files::rename(&from, &to);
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
        _ => FilePlace::Unclear,
    })
}

/// Whether a file is at `path`. Never one at a path `move_file` refuses, such as a link: it
/// cannot have moved there.
fn is_at(root: &Path, path: &str) -> Result<bool, StoreError> {
    match checked(root, path) {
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

/// Whether `klappe-abzug` left its lists in `root`: they name the files by their paths.
pub fn has_offload_lists(root: &Path) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };

    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let manifest = name.starts_with(MANIFEST_PREFIX) && name.ends_with(MANIFEST_SUFFIX);

        manifest || name == MHL_DIR
    })
}
