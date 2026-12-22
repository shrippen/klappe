//! Photos of the project folder (`fotos/`, FORMAT.md), of a location and later of a role. The
//! caller hands in a JPEG it wrote anew, the name is the hash of the content. Like `bilder/`,
//! nothing here is ever removed.

use std::path::Path;

use klappe_imagehead::jpeg_frame;

use crate::abgleich::sync_hash;
use crate::error::StoreError;
use crate::files;

const PHOTOS_DIR: &str = "fotos";
const PHOTO_EXT: &str = ".jpg";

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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::fs;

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
        let synced = crate::sync_files(&dir).unwrap();
        assert!(synced.iter().any(|f| f.path == file), "{synced:?}");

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
        fs::remove_dir_all(&dir).unwrap();
    }
}
