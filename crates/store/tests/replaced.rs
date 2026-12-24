//! The copies of outside files a save replaces (`.verdraengt/`).
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

const AT: &str = "2026-12-24-140305";

#[test]
fn a_taken_time_is_never_written_over() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("replaced-taken");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    for text in ["eins", "zwei", "drei"] {
        klappe_store::keep_replaced(&dir, AT, &[("szenen/a.json", text.as_bytes())]).unwrap();
    }

    for (folder, text) in [("", "eins"), ("-2", "zwei"), ("-3", "drei")] {
        let copy = dir.join(format!(".verdraengt/{AT}{folder}/szenen/a.json"));
        assert_eq!(std::fs::read_to_string(copy).unwrap(), text);
    }
}

#[test]
fn nothing_to_keep_makes_no_folder() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("replaced-nothing");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    klappe_store::keep_replaced(&dir, AT, &[]).unwrap();

    assert!(!dir.join(".verdraengt").exists());
}
