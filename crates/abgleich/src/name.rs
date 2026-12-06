/// Starts a conflict copy's mark; such files are never synced.
const CONFLICT_MARK: &str = ".konflikt-";
/// `JJJJ-MM-TT-HHMMSS`: digits at the `0`, dashes at the `-`.
const STAMP_SHAPE: &[u8] = b"0000-00-00-000000";

/// Is `name` (no folder) made by `conflict_name`: the mark, a full stamp, then the end or the
/// extension? `notizen.konflikt-liste.md` is not.
pub(crate) fn is_conflict_copy(name: &str) -> bool {
    name.match_indices(CONFLICT_MARK).any(|(i, mark)| {
        let rest = &name.as_bytes()[i + mark.len()..];
        let Some(stamp) = rest.get(..STAMP_SHAPE.len()) else {
            return false;
        };
        let shaped = stamp.iter().zip(STAMP_SHAPE).all(|(c, shape)| match shape {
            b'0' => c.is_ascii_digit(),
            dash => c == dash,
        });

        shaped && matches!(rest.get(STAMP_SHAPE.len()), None | Some(b'.'))
    })
}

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
