//! Offload manifests (one per target) and the project's device report.
//!
//! ```text
//! <target>/abzug-<YYYYMMDD-HHMMSS>.yaml                    manifest, per target
//! <project>/unterwegs/abzug/<geraet>.yaml                   runs of this device
//! ```

use crate::copy::create_fresh;
use crate::error::{io_at, AbzugError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Schema number of both file kinds.
pub(crate) const SCHEMA: u32 = 1;

const PART_SUFFIX: &str = ".abzug-teil";
const PROJECT_DIR: &[&str] = &["unterwegs", "abzug"];
const MAX_NAME_TRIES: u32 = 1000;

/// Outcome of a file, or the worst outcome of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileState {
    Ok,
    Conflict,
    Failed,
}

/// One file in a target's manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ManifestFile {
    /// Below the target folder.
    pub path: String,
    pub size: u64,
    pub algorithm: String,
    /// Empty when the card file could not be read.
    pub hash: String,
    pub modified: String,
    pub state: FileState,
}

/// The manifest written into each target.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Manifest {
    pub schema: u32,
    pub started: String,
    pub finished: String,
    pub card: String,
    pub source: String,
    pub files: Vec<ManifestFile>,
}

/// A file as the project report lists it: path at the target and hash.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ProjectFile {
    pub path: String,
    pub hash: String,
}

/// One offload run in the project report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ProjectRun {
    pub id: String,
    pub started: String,
    pub finished: String,
    pub card: String,
    pub targets: Vec<String>,
    pub file_count: u64,
    pub bytes: u64,
    pub state: FileState,
    /// Files that are `ok` at every target.
    pub files: Vec<ProjectFile>,
}

/// `unterwegs/abzug/<geraet>.yaml`: all runs of one device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ProjectReport {
    pub schema: u32,
    pub runs: Vec<ProjectRun>,
}

/// Writes `text` next to `path` first, then renames, so a reader never sees half a file.
pub(crate) fn write_atomic(path: &Path, text: &str) -> Result<(), AbzugError> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(PART_SUFFIX);
    let temp = path.with_file_name(name);
    let mut file = create_fresh(&temp).map_err(io_at(&temp))?;
    std::io::Write::write_all(&mut file, text.as_bytes()).map_err(io_at(&temp))?;
    drop(file);
    fs::rename(&temp, path).map_err(io_at(path))
}

fn yaml_error(path: &Path, err: impl std::fmt::Display) -> AbzugError {
    AbzugError::Report {
        path: path.to_path_buf(),
        reason: err.to_string(),
    }
}

/// The first `abzug-<stamp>[-n].yaml` in `dir` that does not exist yet.
fn free_name(dir: &Path, stamp: &str) -> Result<PathBuf, AbzugError> {
    for n in 1..=MAX_NAME_TRIES {
        let name = if n == 1 {
            format!("abzug-{stamp}.yaml")
        } else {
            format!("abzug-{stamp}-{n}.yaml")
        };
        let path = dir.join(name);
        if !path.exists() {
            return Ok(path);
        }
    }
    Err(yaml_error(dir, "no free manifest name"))
}

/// Writes the manifest into `dir` (created when missing); returns its path.
pub(crate) fn write_manifest(
    dir: &Path,
    stamp: &str,
    manifest: &Manifest,
) -> Result<PathBuf, AbzugError> {
    fs::create_dir_all(dir).map_err(io_at(dir))?;
    let path = free_name(dir, stamp)?;
    let text = serde_norway::to_string(manifest).map_err(|e| yaml_error(&path, e))?;
    write_atomic(&path, &text)?;
    Ok(path)
}

/// The folder of the project reports in `project`.
pub(crate) fn report_dir(project: &Path) -> PathBuf {
    PROJECT_DIR
        .iter()
        .fold(project.to_path_buf(), |p, s| p.join(s))
}

/// Adds `run` to this device's report in the project, keeping earlier runs. The file is
/// read again first and rewritten whole; an unreadable file is an error, never replaced.
pub(crate) fn merge_project(
    project: &Path,
    device: &str,
    run: ProjectRun,
) -> Result<PathBuf, AbzugError> {
    let dir = report_dir(project);
    let path = dir.join(format!("{device}.yaml"));
    let mut report = match fs::read_to_string(&path) {
        Ok(text) => {
            serde_norway::from_str::<ProjectReport>(&text).map_err(|e| yaml_error(&path, e))?
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => ProjectReport {
            schema: SCHEMA,
            runs: Vec::new(),
        },
        Err(err) => return Err(io_at(&path)(err)),
    };
    if report.schema != SCHEMA {
        return Err(yaml_error(
            &path,
            format!("unknown schema {}", report.schema),
        ));
    }
    report.runs.push(run);
    fs::create_dir_all(&dir).map_err(io_at(&dir))?;
    let text = serde_norway::to_string(&report).map_err(|e| yaml_error(&path, e))?;
    write_atomic(&path, &text)?;
    Ok(path)
}
