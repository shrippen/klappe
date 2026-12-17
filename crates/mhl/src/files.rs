//! Writing a file whole or not at all.

use crate::error::{io_at, MhlError};
use std::fs::{self, File};
use std::path::Path;

/// The end of a name while the file is being written.
pub const PART_SUFFIX: &str = ".abzug-teil";

/// A new, empty file at `path`. Whatever stands there (a part file left by a stopped run, or a
/// link that would lead onto the card) is removed first, not followed: `create_new` never opens
/// through a link.
pub fn create_fresh(path: &Path) -> std::io::Result<File> {
    if fs::symlink_metadata(path).is_ok() {
        fs::remove_file(path)?;
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
}

/// Writes `text` next to `path` first, then renames, so a reader never sees half a file.
pub fn write_atomic(path: &Path, text: &str) -> Result<(), MhlError> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(PART_SUFFIX);
    let temp = path.with_file_name(name);
    let mut file = create_fresh(&temp).map_err(io_at(&temp))?;
    std::io::Write::write_all(&mut file, text.as_bytes()).map_err(io_at(&temp))?;
    drop(file);
    fs::rename(&temp, path).map_err(io_at(path))
}
