//! Scratch folders for the unit tests, below the target folder (`CARGO_TARGET_TMPDIR` exists
//! for integration tests only; this is a binary crate), never in `/tmp`.

use std::fs;
use std::path::PathBuf;

const ROOT: &str = "abzug-fenster-tests";

/// An empty folder named `name`; what an earlier run left there is removed.
pub(crate) fn scratch(name: &str) -> PathBuf {
    // The test binary lies in `<target>/debug/deps/`.
    let exe = std::env::current_exe().unwrap();
    let target = exe.parent().and_then(|deps| deps.parent()).unwrap();
    let dir = target.join(ROOT).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    dir
}
