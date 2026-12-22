//! What the device files of every module share, `unterwegs/<module>/<device>.yaml` (E-19): the
//! name and the checks before a file is read. Parsing stays in the modules.

use crate::error::FileError;
use crate::mark::DeviceId;

/// Git writes this at the start of a line where a merge left a conflict.
const CONFLICT_MARK: &str = "<<<<<<<";

/// The name of a device's file in its module's folder: `<device>.yaml`.
pub fn device_file(device: DeviceId) -> String {
    format!("{device}.yaml")
}

/// Refuses a text with Git conflict markers.
pub fn check_conflicts(text: &str) -> Result<(), FileError> {
    let conflict = text.lines().position(|l| l.starts_with(CONFLICT_MARK));
    if let Some(index) = conflict {
        return Err(FileError::Conflict { line: index + 1 });
    }

    Ok(())
}

/// The file's schema number, refused if missing or newer than `max`.
pub fn check_schema(found: Option<u64>, max: u32) -> Result<u64, FileError> {
    let found = found.ok_or(FileError::NoSchema)?;
    if found > u64::from(max) {
        return Err(FileError::SchemaTooNew { found, max });
    }

    Ok(found)
}
