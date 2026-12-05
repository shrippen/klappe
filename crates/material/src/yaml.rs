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
    pub fn to_yaml(&self) -> String {
        // These types always serialise; an empty string would only follow a serde bug.
        serde_norway::to_string(self).unwrap_or_default()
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
