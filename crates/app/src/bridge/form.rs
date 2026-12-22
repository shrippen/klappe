//! What a form of the window sends as text, read: empty is none, anything else that does not
//! fit is refused with the field it stands in.

use cxx_qt_lib::QString;
use klappe_services::{Field, ServiceError};

/// The number as typed, the blanks at its ends aside.
pub(super) fn number_of(text: &QString, field: Field) -> Result<Option<u32>, ServiceError> {
    let text = text.to_string();
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }

    text.parse().map(Some).map_err(|_| ServiceError::BadValue {
        field,
        value: text.to_owned(),
    })
}

/// The value `name` names, as `from_name` reads it.
pub(super) fn choice_of<T>(
    name: &QString,
    from_name: impl FnOnce(&str) -> Option<T>,
) -> Result<Option<T>, ServiceError> {
    let name = name.to_string();
    if name.is_empty() {
        return Ok(None);
    }

    from_name(&name).map(Some).ok_or(ServiceError::BadValue {
        field: Field::Kind,
        value: name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_typed_or_empty() {
        let read = |text: &str| number_of(&QString::from(text), Field::Age);

        assert!(matches!(read(" 12 "), Ok(Some(12))));
        assert!(matches!(read("  "), Ok(None)));
        assert!(matches!(
            read(" -1 "),
            Err(ServiceError::BadValue { field: Field::Age, value }) if value == "-1"
        ));
    }

    #[test]
    fn a_choice_is_named_or_empty() {
        let read = |name: &str| choice_of(&QString::from(name), |n| (n == "a").then_some(1));

        assert!(matches!(read("a"), Ok(Some(1))));
        assert!(matches!(read(""), Ok(None)));
        assert!(matches!(
            read("b"),
            Err(ServiceError::BadValue { field: Field::Kind, value }) if value == "b"
        ));
    }
}
