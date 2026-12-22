//! The report of `klappe-abzug` (D-70) as far as the material management reads it, and the
//! list of the runs it took.
//!
//! ```text
//! <config>/klappe/geraet                                    this machine's device id
//! <project>/unterwegs/abzug/<device>.yaml                   runs of this machine (klappe-abzug)
//! <project>/unterwegs/abzug/<device>.genommen.yaml          ids of the runs taken (this module)
//! ```
//!
//! Only the report of this machine counts: its runs name folders of this machine. `klappe-abzug`
//! is not a dependency; the files are the contract (`FORMAT.md`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::error::StoreError;
use crate::files::{self, io_err};

pub(crate) const DEVICE_FILE: &str = "geraet";
const REPORT_DIR: [&str; 2] = ["unterwegs", "abzug"];
const REPORT_EXT: &str = "yaml";
const TAKEN_EXT: &str = "genommen.yaml";
/// The newest schema of both files this program reads.
const SCHEMA: u32 = 1;

/// How a run ended: the worst state of one of its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunState {
    Ok,
    Conflict,
    Failed,
}

/// One offload run of the report, without its file list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OffloadRun {
    pub id: String,
    /// The name of the card.
    pub card: String,
    /// Absolute folders of this machine, the first is the main one.
    pub targets: Vec<PathBuf>,
    pub file_count: u64,
    pub state: RunState,
}

#[derive(Deserialize)]
struct Report {
    schema: u32,
    runs: Vec<OffloadRun>,
}

#[derive(Serialize, Deserialize)]
struct Taken {
    schema: u32,
    runs: Vec<String>,
}

/// The runs of this machine's report of the project `dir`, in the order written. No device id,
/// no report: no runs. `sources_file` is the machine's `quellen.yaml`; the device id lies beside.
pub fn read_offload_runs(dir: &Path, sources_file: &Path) -> Result<Vec<OffloadRun>, StoreError> {
    let Some(file) = file_of(dir, sources_file, REPORT_EXT)? else {
        return Ok(Vec::new());
    };
    let Some(report) = read_yaml::<Report>(&file)? else {
        return Ok(Vec::new());
    };
    if report.schema > SCHEMA {
        return Err(StoreError::NewerFormat {
            path: file,
            found: report.schema,
            supported: SCHEMA,
        });
    }

    Ok(report.runs)
}

/// When this machine's report of the project was written; `None` if there is none.
pub fn offload_stamp(dir: &Path, sources_file: &Path) -> Option<SystemTime> {
    let file = file_of(dir, sources_file, REPORT_EXT).ok()??;

    fs::metadata(file).ok()?.modified().ok()
}

/// The ids of the runs already taken into the material, for this project and machine.
pub fn read_taken_runs(dir: &Path, sources_file: &Path) -> Result<Vec<String>, StoreError> {
    let Some(file) = file_of(dir, sources_file, TAKEN_EXT)? else {
        return Ok(Vec::new());
    };

    Ok(read_yaml::<Taken>(&file)?
        .map(|t| t.runs)
        .unwrap_or_default())
}

/// Writes the ids of the runs taken whole. Without a device id there is nothing to write.
pub fn write_taken_runs(dir: &Path, sources_file: &Path, ids: &[String]) -> Result<(), StoreError> {
    let Some(file) = file_of(dir, sources_file, TAKEN_EXT)? else {
        return Ok(());
    };
    let taken = Taken {
        schema: SCHEMA,
        runs: ids.to_vec(),
    };
    let text = serde_norway::to_string(&taken).map_err(|e| StoreError::Encode {
        path: file.clone(),
        message: e.to_string(),
    })?;

    files::write_atomic(&file, text.as_bytes())
}

/// `unterwegs/abzug/<device>.<ext>` of the project; `None` while this machine has no device id.
fn file_of(dir: &Path, sources_file: &Path, ext: &str) -> Result<Option<PathBuf>, StoreError> {
    let Some(device) = device_id(&sources_file.with_file_name(DEVICE_FILE))? else {
        return Ok(None);
    };
    let folder = REPORT_DIR.iter().fold(dir.to_path_buf(), |p, s| p.join(s));

    Ok(Some(folder.join(format!("{device}.{ext}"))))
}

/// The id in the file, which becomes a file name: a bad one is no id.
pub(crate) fn device_id(file: &Path) -> Result<Option<String>, StoreError> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        // Not text is a bad id too; `this_device` replaces it.
        Err(e) if e.kind() == io::ErrorKind::InvalidData => return Ok(None),
        Err(e) => return Err(io_err(file, e)),
    };
    let id = text.trim();

    Ok(files::safe_name(id).then(|| id.to_string()))
}

/// The file parsed; `None` when it is not there.
fn read_yaml<T: for<'de> Deserialize<'de>>(file: &Path) -> Result<Option<T>, StoreError> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_err(file, e)),
    };

    serde_norway::from_str(&text)
        .map(Some)
        .map_err(|e| StoreError::Parse {
            path: file.to_path_buf(),
            message: e.to_string(),
        })
}
