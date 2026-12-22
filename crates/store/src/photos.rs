//! Photos of the project folder (`fotos/`, FORMAT.md), of a location and later of a role. The
//! project owns them: the caller hands in a JPEG it wrote anew, the name is the hash of the
//! content, and a file nobody names any more is removed.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use klappe_imagehead::jpeg_frame;

use crate::abgleich::sync_hash;
use crate::error::StoreError;
use crate::files::{self, io_err};

const PHOTOS_DIR: &str = "fotos";
const PHOTO_EXT: &str = ".jpg";
/// Hex digits of `sync_hash`: the names `add_photo` gives.
const HASH_LEN: usize = 32;

/// Writes the JPEG `bytes` to `fotos/<hash>.jpg` of `dir` and returns that path; the same
/// photo is one file.
pub fn add_photo(dir: &Path, bytes: &[u8]) -> Result<String, StoreError> {
    let file = format!("{PHOTOS_DIR}/{}{PHOTO_EXT}", sync_hash(bytes));
    let target = dir.join(&file);
    if jpeg_frame(bytes).is_none() {
        return Err(StoreError::BadImage {
            path: target,
            message: "not a JPEG image".to_owned(),
        });
    }

    files::require_dir(dir)?;
    if !files::exists(&target)? {
        files::write_atomic(&target, bytes)?;
    }

    Ok(file)
}

/// Whether `file` names a JPEG directly in `fotos/`.
pub fn is_photo_path(file: &str) -> bool {
    file.strip_prefix(PHOTOS_DIR)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|name| name.ends_with(PHOTO_EXT) && files::safe_name(name))
}

/// The photos of `dir` that `add_photo` named, as `fotos/<hash>.jpg`; other files of the
/// folder are not Klappe's to remove.
pub fn photo_files(dir: &Path) -> Result<HashSet<String>, StoreError> {
    let folder = dir.join(PHOTOS_DIR);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(HashSet::new()),
        Err(e) => return Err(io_err(&folder, e)),
    };

    let mut found = HashSet::new();
    for entry in entries {
        let name = entry.map_err(|e| io_err(&folder, e))?.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let hashed = name.strip_suffix(PHOTO_EXT).is_some_and(|stem| {
            stem.len() == HASH_LEN && stem.bytes().all(|b| b.is_ascii_hexdigit())
        });
        if hashed {
            found.insert(format!("{PHOTOS_DIR}/{name}"));
        }
    }

    Ok(found)
}

/// Removes the photo `file` of `dir`; gone already is fine.
pub fn remove_photo(dir: &Path, file: &str) -> Result<(), StoreError> {
    if !is_photo_path(file) {
        return Err(StoreError::BadId {
            id: file.to_owned(),
        });
    }

    files::remove_file(&dir.join(file))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// A JPEG frame header of 8x8 pixels, three channels; the rest is not needed.
    const JPEG: &[u8] = &[
        0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x08, 0x00, 0x08, 0x03, 0x01, 0x22, 0x00,
        0x02, 0x11, 0x01, 0x03, 0x11, 0x01, 0xFF, 0xD9,
    ];

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("klappe-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_photo_is_one_file_the_sync_takes_along() {
        let dir = scratch("photo");
        let file = add_photo(&dir, JPEG).unwrap();
        assert_eq!(add_photo(&dir, JPEG).unwrap(), file);
        assert!(is_photo_path(&file), "{file}");
        fs::write(dir.join("fotos/eigenes.jpg"), JPEG).unwrap();

        assert_eq!(photo_files(&dir).unwrap(), HashSet::from([file.clone()]));
        let synced = crate::sync_files(&dir).unwrap();
        assert!(synced.iter().any(|f| f.path == file), "{synced:?}");

        remove_photo(&dir, &file).unwrap();
        assert!(photo_files(&dir).unwrap().is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_a_jpeg_in_fotos() {
        let dir = scratch("no-photo");

        assert!(add_photo(&dir, b"GIF89a").is_err());
        for path in [
            "fotos/../a.jpg",
            "bilder/a.jpg",
            "fotos/a.png",
            "fotos/.a.jpg",
            "a.jpg",
        ] {
            assert!(!is_photo_path(path), "{path}");
        }
        assert!(remove_photo(&dir, "projekt.toml").is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
