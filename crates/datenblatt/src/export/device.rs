//! The device file in a Klappe project (FORMAT.md, "Daten vom Set"):
//!
//! ```text
//! <project>.klappe/unterwegs/vfx/<device>.yaml    schema: 9
//!                                                 sheets: [ … ]   with marks
//! ```
//! Each device writes only its own file; a reader joins all of them with `merge_sheets`. Up to
//! schema 8 the list is called `projects`, and a sheet holds the project's name, deletion and
//! joins too: they are skipped, the folder is the project.

use klappe_unterwegs::check_conflicts;
use serde::{Deserialize, Serialize};

use crate::error::VfxError;
use crate::model::{Sheet, MIN_SCHEMA, SCHEMA};

/// The folder of the device files inside a Klappe project.
pub const DEVICE_FOLDER: &str = "unterwegs/vfx";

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
    let found = klappe_unterwegs::check_schema(found, SCHEMA)?;
    if found < u64::from(MIN_SCHEMA) {
        return Err(VfxError::SchemaTooOld {
            found,
            min: MIN_SCHEMA,
        });
    }

    Ok(())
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
    check_conflicts(yaml)?;

    let value: serde_norway::Value = serde_norway::from_str(yaml)?;
    check_schema(value.get("schema").and_then(serde_norway::Value::as_u64))?;

    let file: Written = serde_norway::from_value(value)?;
    file.sheets.into_iter().map(Sheet::read_up).collect()
}
