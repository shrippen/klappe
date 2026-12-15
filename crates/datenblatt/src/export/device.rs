//! The device file in a Klappe project (FORMAT.md, "Daten vom Set"):
//!
//! ```text
//! <project>.klappe/unterwegs/vfx/<device>.yaml    schema: 9
//!                                                 sheets: [ … ]   with marks
//! ```
//! Each device writes only its own file; a reader joins all of them with `merge_sheets`. Up to
//! schema 8 the list is called `projects`, and a sheet holds the project's name, deletion and
//! joins too: they are skipped, the folder is the project.

use klappe_unterwegs::DeviceId;
use serde::{Deserialize, Serialize};

use crate::error::VfxError;
use crate::model::{Sheet, MIN_SCHEMA, SCHEMA};

/// The folder of the device files inside a Klappe project.
pub const DEVICE_FOLDER: &str = "unterwegs/vfx";
/// Git writes this at the start of a line where a merge left a conflict.
const CONFLICT_MARK: &str = "<<<<<<<";

#[derive(Serialize, Deserialize)]
struct Written {
    schema: u32,
    #[serde(alias = "projects")]
    sheets: Vec<Sheet>,
}

/// Refuses a schema outside `MIN_SCHEMA..=SCHEMA`: newer ones this app cannot read, and
/// older ones (nothing was released, so no migration further back). `None` is a document
/// without a schema number.
pub fn check_schema(found: Option<u64>) -> Result<(), VfxError> {
    let found = found.ok_or(VfxError::NoSchema)?;
    if found > u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooNew { found, max: SCHEMA });
    }
    if found < u64::from(MIN_SCHEMA) {
        return Err(VfxError::SchemaTooOld {
            found,
            min: MIN_SCHEMA,
        });
    }

    Ok(())
}

/// The name of a device's file in `DEVICE_FOLDER`: `<device>.yaml`.
pub fn device_file(device: DeviceId) -> String {
    format!("{device}.yaml")
}

/// The device file of `sheets`, those of one Klappe project.
pub fn device_yaml(sheets: &[Sheet]) -> Result<String, VfxError> {
    let file = Written {
        schema: SCHEMA,
        sheets: sheets.to_vec(),
    };

    Ok(serde_norway::to_string(&file)?)
}

/// Reads a device file. One with Git conflict markers or a newer schema is refused; the caller
/// must then leave it as it is.
pub fn read_device(yaml: &str) -> Result<Vec<Sheet>, VfxError> {
    let conflict = yaml.lines().position(|l| l.starts_with(CONFLICT_MARK));
    if let Some(index) = conflict {
        return Err(VfxError::Conflict { line: index + 1 });
    }

    let value: serde_norway::Value = serde_norway::from_str(yaml)?;
    check_schema(value.get("schema").and_then(serde_norway::Value::as_u64))?;

    let file: Written = serde_norway::from_value(value)?;
    file.sheets.into_iter().map(Sheet::read_up).collect()
}
