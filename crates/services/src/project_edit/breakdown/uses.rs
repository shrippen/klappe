//! How many of an element a scene needs and what to know about them (K-66).

use klappe_model::{ElementUse, Sheet};

use crate::error::ServiceError;
use crate::field::Field;

/// The sheet says `count` (as typed) and `note` about the element it lists; with neither it
/// says nothing about it.
pub(super) fn set(
    sheet: &mut Sheet,
    element: &str,
    (count, note): (&str, &str),
) -> Result<(), ServiceError> {
    if !sheet.elements.iter().any(|e| e == element) {
        return Err(ServiceError::NoElement(element.to_owned()));
    }
    let used = ElementUse {
        element: element.to_owned(),
        count: read_count(count)?,
        note: note.trim().to_owned(),
    };
    let at = sheet.uses.iter().position(|u| u.element == element);

    match (at, used.count.is_some() || !used.note.is_empty()) {
        (Some(at), true) => sheet.uses[at] = used,
        (Some(at), false) => drop(sheet.uses.remove(at)),
        (None, true) => sheet.uses.push(used),
        (None, false) => {}
    }

    Ok(())
}

/// A whole number from 1, or nothing, e.g. `6`.
fn read_count(typed: &str) -> Result<Option<u32>, ServiceError> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Ok(None);
    }

    match typed.parse() {
        Ok(count) if count > 0 => Ok(Some(count)),
        _ => Err(ServiceError::BadValue {
            field: Field::Count,
            value: typed.to_owned(),
        }),
    }
}
