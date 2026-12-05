//! Catalog as YAML text.

use serde::Deserialize;

use crate::catalog::{Catalog, SCHEMA};
use crate::error::MaterialError;

/// Just the schema number, read first so a newer file is refused before its shape matters.
#[derive(Deserialize)]
struct Head {
    schema: u32,
}

impl Catalog {
    /// The catalog as YAML; an error rather than an empty text, which would wipe the file.
    pub fn to_yaml(&self) -> Result<String, MaterialError> {
        Ok(serde_norway::to_string(self)?)
    }

    pub fn from_yaml(text: &str) -> Result<Catalog, MaterialError> {
        let head: Head = serde_norway::from_str(text)?;
        if head.schema > SCHEMA {
            return Err(MaterialError::NewerSchema {
                found: head.schema,
                known: SCHEMA,
            });
        }
        Ok(serde_norway::from_str(text)?)
    }
}
