//! The generic value edit: a page's JSON into a field of an entity.

use klappe_unterwegs::Now;
use serde_json::Value as Json;
use uuid::Uuid;

use super::EntityKind;
use crate::error::VfxError;
use crate::model::Sheet;
use crate::template::{FieldId, Level, Values};
use crate::value::{FilterUse, Value};

impl EntityKind {
    /// The level whose fields the entity holds; `None` for lenses.
    fn level(&self) -> Option<Level> {
        match self {
            EntityKind::Day => Some(Level::Day),
            EntityKind::Take => Some(Level::Take),
            EntityKind::Setup => Some(Level::NewSetup),
            EntityKind::Splat => Some(Level::Splat),
            EntityKind::Lens | EntityKind::Filter => None,
        }
    }
}

impl Sheet {
    /// Sets (or, for null and empty text, clears) the value of `field` on an entity. A
    /// value of the wrong type, an unknown lens or a field of another level changes
    /// nothing.
    pub fn set_value(
        &mut self,
        kind: EntityKind,
        id: Uuid,
        field: &FieldId,
        json: &Json,
        now: Now,
    ) -> Result<(), VfxError> {
        let level = kind.level().ok_or(VfxError::NoValues)?;
        let template_field = self
            .template
            .field(field)
            .filter(|f| f.level == level)
            .ok_or_else(|| VfxError::UnknownField(field.0.clone()))?;
        let value = template_field.parse(json)?;
        match &value {
            Some(Value::Lens(lens)) => {
                self.lens(*lens)?;
            }
            Some(Value::Filters(list)) => {
                let stored = match self.values_mut(kind, id)?.get(field) {
                    Some(Value::Filters(old)) => old.clone(),
                    _ => Vec::new(),
                };
                self.check_filters(list, &stored, field)?;
            }
            _ => {}
        }

        self.values_mut(kind, id)?
            .set(field.clone(), value, now.mark);

        Ok(())
    }

    /// Every filter is one of the list, with one of its strengths, or none when it has none.
    /// A filter deleted since is still known: its value stays (LF-63). An entry that is
    /// already stored stays valid whatever the list says now (its strength may be gone).
    fn check_filters(
        &self,
        list: &[FilterUse],
        stored: &[FilterUse],
        field: &FieldId,
    ) -> Result<(), VfxError> {
        for used in list.iter().filter(|u| !stored.contains(u)) {
            let spec = &self
                .filter_any(used.filter)
                .ok_or_else(|| VfxError::BadValue(field.0.clone()))?
                .spec
                .v;
            let fits = match &used.strength {
                Some(strength) => spec.strengths.contains(strength),
                None => spec.strengths.is_empty(),
            };
            if !fits {
                return Err(VfxError::BadValue(field.0.clone()));
            }
        }

        Ok(())
    }

    fn values_mut(&mut self, kind: EntityKind, id: Uuid) -> Result<&mut Values, VfxError> {
        match kind {
            EntityKind::Day => Ok(&mut self.day_mut(id)?.values),
            EntityKind::Take => Ok(&mut self.take_mut(id)?.values),
            EntityKind::Setup => Ok(&mut self.setup_mut(id)?.values),
            EntityKind::Splat => Ok(&mut self.splat_mut(id)?.values),
            EntityKind::Lens | EntityKind::Filter => Err(VfxError::NoValues),
        }
    }
}
