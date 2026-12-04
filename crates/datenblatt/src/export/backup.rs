//! Backup of the whole sheet as JSON and reading it back (LF-61).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::VfxError;
use crate::model::{Sheet, SCHEMA};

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

/// Refuses a schema other than `SCHEMA`: newer ones this app cannot read, and older ones
/// (nothing was released, so no migration). `None`
/// is a document without a schema number. Used for backups and the app's own file.
pub fn check_schema(found: Option<u64>) -> Result<(), VfxError> {
    let found = found.ok_or(VfxError::NoSchema)?;
    if found > u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooNew { found, max: SCHEMA });
    }
    if found < u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooOld { found, min: SCHEMA });
    }

    Ok(())
}

/// Reads a backup: its schema is checked first, then each project's schema and settings.
pub fn restore(json: &str) -> Result<Vec<Sheet>, VfxError> {
    let value: Value = serde_json::from_str(json)?;
    check_schema(value.get("schema").and_then(Value::as_u64))?;

    let backup: Backup = serde_json::from_value(value)?;
    let mut sheets = backup.projects;
    for sheet in &mut sheets {
        check_schema(Some(u64::from(sheet.schema)))?;
        sheet.settings.v.validate()?;
        sheet.template.normalize();
    }

    Ok(sheets)
}
