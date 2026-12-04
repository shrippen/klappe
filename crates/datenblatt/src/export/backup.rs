//! Backup of the whole sheet as JSON and reading it back (LF-61), and the device file in a
//! Klappe project (FORMAT.md, "Daten vom Set"), the same document as YAML:
//!
//! ```text
//! <project>.klappe/unterwegs/vfx/<device>.yaml    schema: 4
//!                                                 projects: [ … ]   a sheet each, with marks
//! ```
//! Each device writes only its own file; a reader joins all of them with `merge_projects`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::VfxError;
use crate::mark::DeviceId;
use crate::model::{Sheet, MIN_SCHEMA, SCHEMA};

/// The folder of the device files inside a Klappe project.
pub const DEVICE_FOLDER: &str = "unterwegs/vfx";
/// Git writes this at the start of a line where a merge left a conflict.
const CONFLICT_MARK: &str = "<<<<<<<";

/// All projects of the device as JSON text, `{schema, projects: [...]}`, with the marks and
/// the list of what is deleted: what a merge needs (LF-61, 6.3).
pub fn backup_json(sheets: &[Sheet]) -> Result<String, VfxError> {
    let backup = Backup {
        schema: SCHEMA,
        projects: sheets.to_vec(),
    };

    Ok(serde_json::to_string_pretty(&backup)?)
}

#[derive(Serialize, Deserialize)]
struct Backup {
    schema: u32,
    projects: Vec<Sheet>,
}

/// Refuses a schema outside `MIN_SCHEMA..=SCHEMA`: newer ones this app cannot read, and
/// older ones (nothing was released, so no migration further back). `None` is a document
/// without a schema number. Used for backups, device files and the app's own file.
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

/// Reads a backup: its schema is checked first, then each project's schema and settings.
pub fn restore(json: &str) -> Result<Vec<Sheet>, VfxError> {
    let value: Value = serde_json::from_str(json)?;
    check_schema(value.get("schema").and_then(Value::as_u64))?;

    let backup: Backup = serde_json::from_value(value)?;
    checked(backup.projects)
}

/// The name of a device's file in `DEVICE_FOLDER`: `<device>.yaml`.
pub fn device_file(device: DeviceId) -> String {
    format!("{device}.yaml")
}

/// The device file of `sheets`: this device's projects of one Klappe project.
pub fn device_yaml(sheets: &[Sheet]) -> Result<String, VfxError> {
    let file = Backup {
        schema: SCHEMA,
        projects: sheets.to_vec(),
    };

    Ok(serde_yaml_ng::to_string(&file)?)
}

/// Reads a device file. One with Git conflict markers or a newer schema is refused; the caller
/// must then leave it as it is.
pub fn read_device(yaml: &str) -> Result<Vec<Sheet>, VfxError> {
    let conflict = yaml.lines().position(|l| l.starts_with(CONFLICT_MARK));
    if let Some(index) = conflict {
        return Err(VfxError::Conflict { line: index + 1 });
    }

    let value: serde_yaml_ng::Value = serde_yaml_ng::from_str(yaml)?;
    check_schema(value.get("schema").and_then(serde_yaml_ng::Value::as_u64))?;

    let file: Backup = serde_yaml_ng::from_value(value)?;
    checked(file.projects)
}

/// Each project's schema and settings checked, its template put in order.
fn checked(mut sheets: Vec<Sheet>) -> Result<Vec<Sheet>, VfxError> {
    for sheet in &mut sheets {
        check_schema(Some(u64::from(sheet.schema)))?;
        // Read is read up: what is written next is the current schema.
        sheet.schema = SCHEMA;
        sheet.settings.v.validate()?;
        sheet.template.normalize();
    }

    Ok(sheets)
}
