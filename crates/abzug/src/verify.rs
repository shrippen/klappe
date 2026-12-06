//! Hashing and the verification pass: re-read every written target file.

use crate::copy::{FileOutcome, TargetState};
use crate::error::{io_at, AbzugError};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use twox_hash::xxhash3_128::Hasher;

/// Read buffer size for source and target files.
pub(crate) const CHUNK: usize = 1 << 20;

/// Name of the checksum algorithm in reports.
pub(crate) const ALGORITHM: &str = "xxh3-128";

/// A fresh checksum state.
pub(crate) fn new_hasher() -> Hasher {
    Hasher::new()
}

/// The hash as 32 lowercase hex digits.
pub(crate) fn hex(hash: u128) -> String {
    format!("{hash:032x}")
}

/// Reads `path` once and returns its checksum.
pub(crate) fn hash_file(path: &Path) -> Result<u128, AbzugError> {
    let file = File::open(path).map_err(io_at(path))?;
    hash_open(path, file)
}

/// The checksum of `path` as the disk holds it: the copy was synced, so dropping the file's
/// pages from the cache makes the read come from the medium (Linux; elsewhere the cache may
/// still answer).
fn hash_on_disk(path: &Path) -> Result<u128, AbzugError> {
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

fn hash_open(path: &Path, mut file: File) -> Result<u128, AbzugError> {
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

/// Re-reads each file written in this run and compares it with the source hash.
/// A bad copy is deleted (never the card's file) so that a rerun writes it again.
pub(crate) fn verify_all(
    targets: &[PathBuf],
    outcomes: &mut [FileOutcome],
    on_file: &mut dyn FnMut(usize, &str),
) {
    for (index, outcome) in outcomes.iter_mut().enumerate() {
        on_file(index, &outcome.name);
        let Some(expected) = outcome.hash else {
            continue;
        };
        for (target, state) in targets.iter().zip(outcome.targets.iter_mut()) {
            if !matches!(state, TargetState::Written) {
                continue;
            }
            let path = target.join(&outcome.rel);
            match hash_on_disk(&path) {
                Ok(actual) if actual == expected => {}
                Ok(_) => {
                    // Failing the copy lets the next run retry instead of hitting a conflict.
                    let _ = fs::remove_file(&path);
                    *state = TargetState::Failed("checksum differs after copy".to_string());
                }
                Err(err) => *state = TargetState::Failed(err.to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A copy whose bytes differ from the card's hash is removed and failed, so the next run
    /// writes it again instead of meeting it as a conflict.
    #[test]
    fn a_bad_copy_is_removed_and_failed() {
        let target = std::env::var_os("HOME")
            .map_or_else(std::env::temp_dir, |h| {
                PathBuf::from(h).join(".cache/claude")
            })
            .join("klappe-abzug-tests")
            .join(format!("verify-{}", std::process::id()));
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("clip.mov"), b"changed on the way").unwrap();
        let mut outcomes = vec![FileOutcome {
            name: "clip.mov".into(),
            rel: PathBuf::from("clip.mov"),
            size: 18,
            hash: Some(0),
            modified: jiff::Timestamp::UNIX_EPOCH,
            targets: vec![TargetState::Written],
        }];

        verify_all(std::slice::from_ref(&target), &mut outcomes, &mut |_, _| {});

        assert!(matches!(outcomes[0].targets[0], TargetState::Failed(_)));
        assert!(!target.join("clip.mov").exists());
        let _ = fs::remove_dir_all(&target);
    }
}
