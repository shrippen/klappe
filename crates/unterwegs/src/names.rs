//! The rule for names of projects and days (LF-04): `same_name` trims, then compares without
//! case ("DT05 " is "dt05").

use crate::error::SetError;

/// Two names are the same when they differ only in the spaces at the edge or in case
/// (LF-04). The one comparison for days and projects.
pub fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// A day's or project's name as stored: trimmed; empty is refused, as the ZIP of the day
/// would be named after it.
pub fn clean_name(name: &str) -> Result<String, SetError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(SetError::EmptyName);
    }

    Ok(name.to_string())
}
