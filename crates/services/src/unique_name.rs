//! Names a list holds once: plans, script versions, elements, looks, schedule versions. Only
//! an edit is checked; a project that holds a name twice loads and saves as it is.

use crate::error::ServiceError;

/// A copy of `Sommer` is named `Sommer (2)`, the next `Sommer (3)`.
const COPY_FIRST_NUMBER: usize = 2;

/// Names differ without regard to case: `Plan a` next to `Plan A` is no other name. The caller
/// trims what was typed.
pub(crate) fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Refused: `name` is one of `others`, the names without the entry being renamed.
pub(crate) fn check_unused<'a>(
    name: &str,
    others: impl IntoIterator<Item = &'a str>,
) -> Result<(), ServiceError> {
    if others.into_iter().any(|other| same_name(other, name)) {
        return Err(ServiceError::NameTaken(name.to_owned()));
    }

    Ok(())
}

/// `Plan A (2)` for a copy of `Plan A` or of `Plan A (2)`: the first number `is_free` takes.
pub(crate) fn numbered_name(source: &str, is_free: impl Fn(&str) -> bool) -> String {
    let base = strip_copy_number(source);

    (COPY_FIRST_NUMBER..)
        .map(|n| format!("{base} ({n})"))
        .find(|name| is_free(name))
        .unwrap_or_default()
}

/// `Plan A (2)` → `Plan A`; names without a trailing ` (n)` stay.
fn strip_copy_number(name: &str) -> &str {
    let Some(head) = name.strip_suffix(')') else {
        return name;
    };
    let Some((base, number)) = head.rsplit_once(" (") else {
        return name;
    };
    match !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
        true => base,
        false => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_numbers_are_stripped() {
        assert_eq!(strip_copy_number("Plan A (2)"), "Plan A");
        assert_eq!(strip_copy_number("Plan A"), "Plan A");
        assert_eq!(strip_copy_number("Plan (alt)"), "Plan (alt)");
        assert_eq!(strip_copy_number("Plan ()"), "Plan ()");
    }
}
