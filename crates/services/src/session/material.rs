//! The material of the open project (D-68).

use super::Session;
use crate::error::ServiceError;
use crate::material::Materials;

impl Session {
    /// The project's material on this machine, with the machine's `quellen.yaml` of the
    /// user's config folder. Material is not part of the project: it has no undo and no
    /// `save`; the project's scenes and shots only serve to resolve a slate.
    pub fn materials(&self) -> Result<Materials, ServiceError> {
        let sources = klappe_store::sources_file()?;

        Ok(Materials::new(&self.dir, &sources, &self.project))
    }
}
