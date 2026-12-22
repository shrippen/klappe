//! The union of several device files: per id one still, per register the later mark.
//! Independent of order and repetition.

use std::collections::BTreeMap;

use klappe_unterwegs::{base_first, union_into, Entity, Reg};
use uuid::Uuid;

use crate::model::{Sheet, Still, SCHEMA};

/// The union of `sheets`. The format is the one with the latest mark, none if no file has it.
pub fn merge(sheets: &[Sheet]) -> Sheet {
    let mut format: Option<Reg<_>> = None;
    let mut stills: BTreeMap<Uuid, Still> = BTreeMap::new();

    for sheet in sheets {
        format = match (format, &sheet.format) {
            (Some(a), Some(b)) => Some(a.join(b)),
            (a, b) => a.or_else(|| b.clone()),
        };
        union_into(&mut stills, &sheet.stills, Still::id, join_still);
    }

    Sheet {
        schema: SCHEMA,
        format,
        stills: stills.into_values().collect(),
    }
}

/// Two copies of one still. What it was taken with never changes; if the copies differ
/// anyway (a bug), `base_first` picks by their YAML.
fn join_still(a: &Still, b: &Still) -> Still {
    let (base, _) = base_first(a, b, |s| serde_norway::to_string(s).unwrap_or_default());

    Still {
        deleted: a.deleted.join(&b.deleted),
        place: a.place.join(&b.place),
        name: a.name.join(&b.name),
        note: a.note.join(&b.note),
        ..base.clone()
    }
}
