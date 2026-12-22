//! Reading and writing the device file.

use klappe_unterwegs::{check_conflicts, check_schema};

use crate::error::SucherError;
use crate::model::{Sheet, SCHEMA};

/// The whole file of `sheet`.
pub fn device_yaml(sheet: &Sheet) -> Result<String, SucherError> {
    Ok(serde_norway::to_string(sheet)?)
}

/// Reads a device file. One with Git conflict markers or a newer schema is refused; the
/// caller must then leave it as it is. A still out of bounds is skipped, and a project
/// format out of bounds counts as missing.
pub fn read_device(yaml: &str) -> Result<Sheet, SucherError> {
    check_conflicts(yaml)?;

    let value: serde_norway::Value = serde_norway::from_str(yaml)?;
    check_schema(
        value.get("schema").and_then(serde_norway::Value::as_u64),
        SCHEMA,
    )?;

    let mut sheet: Sheet = serde_norway::from_value(value)?;
    sheet.format = sheet.format.filter(|f| f.v.is_valid());
    sheet.stills.retain(|s| s.is_valid());

    Ok(sheet)
}
