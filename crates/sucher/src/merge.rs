//! The union of several device files: per id one still, per register the later mark.
//! Independent of order and repetition.

use std::collections::BTreeMap;

use klappe_unterwegs::Reg;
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
        for still in &sheet.stills {
            let joined = match stills.remove(&still.id) {
                Some(old) => join_still(old, still),
                None => still.clone(),
            };
            stills.insert(still.id, joined);
        }
    }

    Sheet {
        schema: SCHEMA,
        format,
        stills: stills.into_values().collect(),
    }
}

/// Two copies of one still. What it was taken with never changes; if the copies differ
/// anyway (a bug), the earlier birth wins, then the smaller text, so both devices agree.
fn join_still(a: Still, b: &Still) -> Still {
    let key = |s: &Still| (s.born, serde_norway::to_string(s).unwrap_or_default());
    let mut base = if key(&a) <= key(b) {
        a.clone()
    } else {
        b.clone()
    };

    base.deleted = a.deleted.join(&b.deleted);
    base.place = a.place.join(&b.place);
    base.name = a.name.join(&b.name);
    base.note = a.note.join(&b.note);

    base
}
