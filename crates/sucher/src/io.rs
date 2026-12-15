//! Reading and writing the device file.

use klappe_unterwegs::DeviceId;

use crate::error::SucherError;
use crate::model::{Sheet, SCHEMA};

/// Git writes this at the start of a line where a merge left a conflict.
const CONFLICT_MARK: &str = "<<<<<<<";

/// The name of a device's file in `DEVICE_FOLDER`: `<device>.yaml`.
pub fn device_file(device: DeviceId) -> String {
    format!("{device}.yaml")
}

/// The whole file of `sheet`.
pub fn device_yaml(sheet: &Sheet) -> Result<String, SucherError> {
    Ok(serde_norway::to_string(sheet)?)
}

/// Reads a device file. One with Git conflict markers or a newer schema is refused; the
/// caller must then leave it as it is. A still out of bounds is skipped, and a project
/// format out of bounds counts as missing.
pub fn read_device(yaml: &str) -> Result<Sheet, SucherError> {
    let conflict = yaml.lines().position(|l| l.starts_with(CONFLICT_MARK));
    if let Some(index) = conflict {
        return Err(SucherError::Conflict { line: index + 1 });
    }

    let value: serde_norway::Value = serde_norway::from_str(yaml)?;
    let found = value
        .get("schema")
        .and_then(serde_norway::Value::as_u64)
        .ok_or(SucherError::NoSchema)?;
    if found > u64::from(SCHEMA) {
        return Err(SucherError::SchemaTooNew { found, max: SCHEMA });
    }

    let mut sheet: Sheet = serde_norway::from_value(value)?;
    sheet.format = sheet.format.filter(|f| f.v.is_valid());
    sheet.stills.retain(|s| s.is_valid());

    Ok(sheet)
}
