//! The files of Klappe Companion's modules in a project (E-19), as bytes:
//!
//! ```text
//! <project>/unterwegs/<module>/<device>.yaml   one file per device; Klappe writes only its own
//! <config>/klappe/geraet                       this machine's device id (8 hex digits)
//! <config>/klappe/geraet.unbrauchbar           the copy of an unusable one that was replaced
//! ```
//!
//! Never parsed here (`datenblatt/` does that, through `services/`). The media files in
//! `unterwegs/<module>/medien/` are not read.

use std::collections::hash_map::RandomState;
use std::collections::BTreeSet;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::StoreError;
use crate::files::{self, io_err};
use crate::material::offload::DEVICE_FILE;

const DIR: &str = "unterwegs";
pub(crate) const EXT: &str = "yaml";
const DEVICE_DIGITS: usize = 8;
const KEPT_FILE: &str = "geraet.unbrauchbar";

/// Config folders whose unusable device id was replaced and nobody was told of yet.
static REPLACED: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// `(device, bytes)` of every `unterwegs/<module>/<device>.yaml` of the project `dir`, sorted
/// by device. No folder means no files. Hidden files, other types and sub folders are left out.
pub fn read_device_files(dir: &Path, module: &str) -> Result<Vec<(String, Vec<u8>)>, StoreError> {
    let folder = module_dir(dir, module);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_err(&folder, e)),
    };

    let mut found = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| io_err(&folder, e))?.path();
        let Some(device) = device_of(&path) else {
            continue;
        };
        let bytes = fs::read(&path).map_err(|e| io_err(&path, e))?;
        found.push((device, bytes));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));

    Ok(found)
}

/// Writes this machine's file `unterwegs/<module>/<device>.yaml` whole (temp file, then
/// renamed). The project folder must be there.
pub fn write_device_file(
    dir: &Path,
    module: &str,
    device: &str,
    bytes: &[u8],
) -> Result<(), StoreError> {
    if !files::safe_name(device) {
        return Err(StoreError::BadId {
            id: device.to_string(),
        });
    }
    files::require_dir(dir)?;

    files::write_atomic(
        &module_dir(dir, module).join(format!("{device}.{EXT}")),
        bytes,
    )
}

/// This machine's device id from `<config>/geraet` (`config` is the `klappe/` folder of the
/// config dir, see `config_dir`); made once, in the Companion's format, when it is not there.
/// An unusable file is replaced, kept beside and remembered for `take_replaced_device`; one
/// that cannot be read is an error, as the id in it may be good. `klappe-abzug` does the same.
pub fn this_device(config: &Path) -> Result<String, StoreError> {
    let file = config.join(DEVICE_FILE);
    let found = match fs::read(&file) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(io_err(&file, e)),
    };
    let text = found.as_deref().and_then(|b| std::str::from_utf8(b).ok());
    if let Some(id) = text.map(str::trim).filter(|id| is_device_id(id)) {
        return Ok(id.to_string());
    }

    if let Some(bytes) = &found {
        files::write_atomic(&config.join(KEPT_FILE), bytes)?;
    }
    let id = new_device_id();
    files::write_atomic(&file, id.as_bytes())?;
    if found.is_some() {
        replaced().insert(config.to_path_buf());
    }

    Ok(id)
}

/// Where the copy of the unusable device file is, once after `this_device` replaced it.
pub fn take_replaced_device(config: &Path) -> Option<PathBuf> {
    replaced().remove(config).then(|| config.join(KEPT_FILE))
}

fn replaced() -> std::sync::MutexGuard<'static, BTreeSet<PathBuf>> {
    REPLACED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 8 hex digits from the system's random hash seed and the clock; never all zeros, which is
/// the mark of the standard template.
fn new_device_id() -> String {
    let mut hasher = RandomState::new().build_hasher();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    hasher.write_u128(nanos);
    let raw = (hasher.finish() & u64::from(u32::MAX)) as u32;

    format!("{:0width$x}", raw.max(1), width = DEVICE_DIGITS)
}

/// 8 lowercase hex digits, the rule of `klappe-abzug` (`abzug/src/device.rs` `valid`).
fn is_device_id(id: &str) -> bool {
    id.len() == DEVICE_DIGITS && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(crate) fn module_dir(dir: &Path, module: &str) -> PathBuf {
    dir.join(DIR).join(module)
}

/// The device a file is named for: `<device>.yaml`, not hidden, a name that is safe.
fn device_of(path: &Path) -> Option<String> {
    let is_yaml = path.extension().is_some_and(|e| e == EXT);
    let stem = path.file_stem()?.to_str()?;
    let plain = !stem.contains('.') && files::safe_name(stem);

    (is_yaml && plain && path.is_file()).then(|| stem.to_string())
}
