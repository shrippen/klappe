//! The checksum of a file: XXH3 with 128 bits, read from the disk.

use crate::error::{io_at, MhlError};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use twox_hash::xxhash3_128::Hasher;

/// Read buffer size for source and target files.
pub const CHUNK: usize = 1 << 20;

/// A fresh checksum state.
pub fn new_hasher() -> Hasher {
    Hasher::new()
}

/// The hash as 32 lowercase hex digits.
pub fn hex(hash: u128) -> String {
    format!("{hash:032x}")
}

/// The checksum of `path` as the disk holds it: the copy was synced, so dropping the file's
/// pages from the cache makes the read come from the medium (Linux; elsewhere the cache may
/// still answer).
pub fn hash_on_disk(path: &Path) -> Result<u128, MhlError> {
    let file = File::open(path).map_err(io_at(path))?;
    forget_cached(&file);
    hash_open(path, file)
}

#[cfg(target_os = "linux")]
fn forget_cached(file: &File) {
    // Only advice: when the kernel ignores it, the check still compares the bytes.
    let _ = rustix::fs::fadvise(file, 0, None, rustix::fs::Advice::DontNeed);
}

#[cfg(not(target_os = "linux"))]
fn forget_cached(_file: &File) {}

fn hash_open(path: &Path, mut file: File) -> Result<u128, MhlError> {
    let mut hasher = new_hasher();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = file.read(&mut buf).map_err(io_at(path))?;
        if n == 0 {
            return Ok(hasher.finish_128());
        }
        hasher.write(&buf[..n]);
    }
}
