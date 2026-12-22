//! A photo made ready for the project (K-61, D-80): small, upright and without the place it
//! was taken or the camera's data. `src/photo.cpp` does it with Qt.
//!
//! cxx-qt generates C++ glue with `unsafe` blocks; the workspace lint is relaxed for this file
//! only (agent.md allows `unsafe` in the cxx-qt bridge).
#![allow(unsafe_code)]

use std::path::Path;

/// The longest edge of a kept photo, and its JPEG quality.
const MAX_EDGE_PX: i32 = 2000;
const QUALITY: i32 = 85;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("klappe-app/src/photo.h");

        #[namespace = "klappe"]
        #[rust_name = "shrink_photo"]
        fn shrinkPhoto(path: &str, max_edge: i32, quality: i32) -> Vec<u8>;
    }
}

/// The image `file` as the JPEG the project keeps; `None` when it is no readable image.
pub fn shrink(file: &Path) -> Option<Vec<u8>> {
    let bytes = ffi::shrink_photo(file.to_str()?, MAX_EDGE_PX, QUALITY);

    (!bytes.is_empty()).then_some(bytes)
}

#[cfg(test)]
mod tests;
