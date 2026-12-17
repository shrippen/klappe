//! Which recordings Klecks is reading (D-68, M4): they must not move meanwhile.
//!
//! ```text
//! <project>/unterwegs/klecks/lauf-<device>.yaml   one per machine: Klecks writes it when a run
//!                                                 starts, renews `lebenszeichen` and deletes it
//! ```

use std::path::Path;

use jiff::Timestamp;
use serde::Deserialize;

use crate::error::StoreError;
use crate::files;
use crate::unterwegs::{module_dir, read_device_files, EXT};

const MODULE: &str = "klecks";
const RUN_PREFIX: &str = "lauf-";

/// A run of Klecks on one machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KlecksRun {
    pub device: String,
    /// When Klecks last said it is running; `None` in a file that cannot be read.
    pub alive: Option<Timestamp>,
    /// Ids of the recordings it reads; `None` in a file that cannot be read: it could be any.
    pub recordings: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct RunFile {
    lebenszeichen: Timestamp,
    #[serde(default)]
    aufnahmen: Vec<String>,
}

/// The runs of Klecks on the project `dir`, by device.
pub fn read_klecks_runs(dir: &Path) -> Result<Vec<KlecksRun>, StoreError> {
    let runs = read_device_files(dir, MODULE)?
        .into_iter()
        .filter_map(|(name, bytes)| {
            let device = name.strip_prefix(RUN_PREFIX)?.to_string();
            let file: Option<RunFile> = serde_norway::from_slice(&bytes).ok();

            Some(KlecksRun {
                device,
                alive: file.as_ref().map(|f| f.lebenszeichen),
                recordings: file.map(|f| f.aufnahmen),
            })
        });

    Ok(runs.collect())
}

/// Deletes the file of a run that ended without doing so; none there is fine.
pub fn remove_klecks_run(dir: &Path, device: &str) -> Result<(), StoreError> {
    let name = format!("{RUN_PREFIX}{device}");
    if !files::safe_name(&name) {
        return Err(StoreError::BadId {
            id: device.to_string(),
        });
    }

    files::remove_file(&module_dir(dir, MODULE).join(format!("{name}.{EXT}")))
}
