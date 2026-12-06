/// Marks a conflict copy; such files are never synced.
pub(crate) const CONFLICT_MARK: &str = ".konflikt-";

/// A moment, in the caller's local time, for a conflict copy's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// `szenen/a.yaml` becomes `szenen/a.konflikt-2026-12-06-143005.yaml`; a name without an
/// extension (or only a leading dot) just gets the suffix.
pub fn conflict_name(path: &str, at: Stamp) -> String {
    let (dir, file) = match path.rfind('/') {
        Some(i) => path.split_at(i + 1),
        None => ("", path),
    };
    let (stem, ext) = match file.rfind('.') {
        Some(i) if i > 0 => file.split_at(i),
        _ => (file, ""),
    };

    format!(
        "{dir}{stem}{CONFLICT_MARK}{:04}-{:02}-{:02}-{:02}{:02}{:02}{ext}",
        at.year, at.month, at.day, at.hour, at.minute, at.second
    )
}
