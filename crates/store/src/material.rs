//! The files of the material management (D-68): the catalogue of each source as bytes, where
//! the sources lie on this machine, and a scan of a source folder.
//!
//! ```text
//! <project>/material/<source-id>.yaml   one catalogue per source, bytes (services parses them)
//! ~/.config/klappe/quellen.yaml         source id -> folder on this machine; not in the project
//! <project>/material/einsortiert/       logs of files moved (arrange.rs)
//! <source folder>                       scanned and probed (probe.rs); files in it are only moved,
//!                                       on request (arrange.rs), or copied to another folder
//!                                       (arrange/copy.rs)
//! ```

mod arrange;
mod klecks;
pub(crate) mod offload;
mod probe;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;

use crate::error::StoreError;
use crate::files::{self, io_err};

pub use arrange::{
    copy_checked, file_place, folder_id, folders_overlap, free_bytes, has_offload_lists,
    holds_file, lock_moves, move_file, read_copy_logs, read_move_logs, read_sort_settings,
    read_source_tree, remove_copy_log, remove_move_log, sync_moves, write_copy_log, write_move_log,
    write_sort_settings, CopiedFile, CopyFault, CopyJob, CopyLog, CopyPlan, CopyState, FileMove,
    FilePlace, FolderId, MoveLock, MoveLog, MoveState, SortSettings, SourceTree, Spelling,
    TreeFile,
};
pub use klecks::{read_klecks_runs, remove_klecks_run, KlecksRun};
pub use offload::{
    offload_stamp, read_offload_runs, read_taken_runs, write_taken_runs, OffloadRun, RunState,
};
pub use probe::{probe_folder, FileProbe, Probe, Tool};

const MATERIAL_DIR: &str = "material";
const CATALOG_EXT: &str = "yaml";
const SOURCES_FILE: &str = "quellen.yaml";
const APP_DIR: &str = "klappe";
const CONFIG_DIR: &str = ".config";
const ENV_CONFIG: &str = "XDG_CONFIG_HOME";
const ENV_HOME: &str = "HOME";
const ENV_APPDATA: &str = "APPDATA";
const MAC_CONFIG_DIR: &str = "Library/Application Support";
/// What a copy in progress is called; it is not material yet.
const PARTIAL_SUFFIX: &str = ".abzug-teil";
const HIDDEN_PREFIX: char = '.';
/// The folder of a checksum list (ASC MHL).
const CHECKSUM_FOLDER: &str = "ascmhl";

/// Where the sources lie on this machine: source id to absolute folder.
pub type SourcePaths = BTreeMap<String, PathBuf>;

/// One file of a source folder as the file system tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scanned {
    /// Relative to the source folder, `/`-separated.
    pub path: String,
    pub size: u64,
    pub modified: Option<Timestamp>,
}

/// `(source id, bytes)` of every catalogue of the project folder `dir`, sorted by id. No
/// `material/` folder means no sources.
pub fn read_catalogs(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
    let folder = dir.join(MATERIAL_DIR);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_err(&folder, e)),
    };

    let mut found = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| io_err(&folder, e))?.path();
        let Some(id) = catalog_id(&path) else {
            continue;
        };
        let bytes = fs::read(&path).map_err(|e| io_err(&path, e))?;
        found.push((id, bytes));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));

    Ok(found)
}

/// The source id a catalogue file is named for; `None` for hidden files and other types.
fn catalog_id(path: &Path) -> Option<String> {
    let id = path.file_stem()?.to_str()?;
    let right_ext = path.extension().is_some_and(|e| e == CATALOG_EXT);
    if !right_ext || id.starts_with(HIDDEN_PREFIX) {
        return None;
    }

    Some(id.to_string())
}

/// Writes the catalogue of source `id` whole (temp file, then rename).
pub fn write_catalog(dir: &Path, id: &str, bytes: &[u8]) -> Result<(), StoreError> {
    if !files::safe_name(id) {
        return Err(StoreError::BadId { id: id.to_string() });
    }
    let path = dir.join(MATERIAL_DIR).join(format!("{id}.{CATALOG_EXT}"));

    files::write_atomic(&path, bytes)
}

/// `quellen.yaml` in `klappe/` of this machine's config folder.
pub fn sources_file() -> Result<PathBuf, StoreError> {
    Ok(config_dir()?.join(SOURCES_FILE))
}

/// `klappe/` in this machine's config folder, where the program keeps what belongs to this
/// machine and not to a project.
pub fn config_dir() -> Result<PathBuf, StoreError> {
    // The system's config folder unless XDG_CONFIG_HOME names one: `%APPDATA%` on Windows,
    // `~/Library/Application Support` on macOS, `~/.config` elsewhere.
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let missing = |name: &str| {
        let source = io::Error::new(io::ErrorKind::NotFound, format!("{name} is not set"));
        io_err(Path::new(APP_DIR), source)
    };
    let config = if let Some(config) = var(ENV_CONFIG) {
        PathBuf::from(config)
    } else if cfg!(windows) {
        PathBuf::from(var(ENV_APPDATA).ok_or_else(|| missing(ENV_APPDATA))?)
    } else {
        let home = PathBuf::from(var(ENV_HOME).ok_or_else(|| missing(ENV_HOME))?);
        if cfg!(target_os = "macos") {
            home.join(MAC_CONFIG_DIR)
        } else {
            home.join(CONFIG_DIR)
        }
    };

    Ok(config.join(APP_DIR))
}

/// The folders of the sources on this machine; a missing file is an empty map.
pub fn read_source_paths(file: &Path) -> Result<SourcePaths, StoreError> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(SourcePaths::new()),
        Err(e) => return Err(io_err(file, e)),
    };

    serde_norway::from_str(&text).map_err(|e| StoreError::Parse {
        path: file.to_path_buf(),
        message: e.to_string(),
    })
}

pub fn write_source_paths(file: &Path, paths: &SourcePaths) -> Result<(), StoreError> {
    let text = serde_norway::to_string(paths).map_err(|e| StoreError::Encode {
        path: file.to_path_buf(),
        message: e.to_string(),
    })?;

    files::write_atomic(file, text.as_bytes())
}

/// Every regular file below `root`, sorted by path. Symlinks are not followed, hidden files and
/// folders, unfinished copies (`.abzug-teil`) and what an offload writes about the files
/// (`ascmhl/`, `abzug-….yaml`) are left out.
pub fn scan_folder(root: &Path) -> Result<Vec<Scanned>, StoreError> {
    let mut found = Vec::new();
    walk(root, "", &mut found)?;
    found.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(found)
}

/// Whether a file or folder of this name can be material, see `scan_folder`.
fn is_material(name: &str) -> bool {
    let is_list = name == CHECKSUM_FOLDER || arrange::is_offload_list(name);

    !is_list && !name.starts_with(HIDDEN_PREFIX) && !name.ends_with(PARTIAL_SUFFIX)
}

/// Adds the files of `dir` (`prefix` is its path below the root) and of its folders.
fn walk(dir: &Path, prefix: &str, found: &mut Vec<Scanned>) -> Result<(), StoreError> {
    for entry in fs::read_dir(dir).map_err(|e| io_err(dir, e))? {
        let entry = entry.map_err(|e| io_err(dir, e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_material(&name) {
            continue;
        }
        let path = entry.path();
        let relative = format!("{prefix}{name}");
        let kind = entry.file_type().map_err(|e| io_err(&path, e))?;

        if kind.is_dir() {
            walk(&path, &format!("{relative}/"), found)?;
            continue;
        }
        if !kind.is_file() {
            continue;
        }

        let meta = entry.metadata().map_err(|e| io_err(&path, e))?;
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| Timestamp::try_from(t).ok());
        found.push(Scanned {
            path: relative,
            size: meta.len(),
            modified,
        });
    }

    Ok(())
}
