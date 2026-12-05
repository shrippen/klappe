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
    let mut file = File::open(path).map_err(io_at(path))?;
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
            match hash_file(&path) {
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
