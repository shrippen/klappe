//! Moving the files of a source, and the log of it (D-68, M4).
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_store::{
    file_place, move_file, read_move_logs, remove_move_log, write_move_log, FileMove, FilePlace,
    MoveLog, MoveState, StoreError,
};

fn temp(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("store-arrange-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn step(from: &str, to: &str) -> FileMove {
    FileMove {
        from: from.into(),
        to: to.into(),
    }
}

#[test]
fn a_file_moves_and_its_empty_folders_go() {
    let root = temp("moves");
    put(&root, "A/DCIM/C1.NEV", "one");
    put(&root, "A/note.txt", "stays");
    let way = step("A/DCIM/C1.NEV", "DT1/Main/C1.NEV");

    assert_eq!(file_place(&root, &way).unwrap(), FilePlace::Old);
    move_file(&root, &way).unwrap();

    assert_eq!(file_place(&root, &way).unwrap(), FilePlace::New);
    assert_eq!(
        fs::read_to_string(root.join("DT1/Main/C1.NEV")).unwrap(),
        "one"
    );
    assert!(!root.join("A/DCIM").exists());
    assert!(root.join("A/note.txt").exists());
}

#[test]
fn a_taken_path_is_never_overwritten() {
    let root = temp("taken");
    put(&root, "A/C1.NEV", "one");
    put(&root, "B/C1.NEV", "two");
    let way = step("A/C1.NEV", "B/C1.NEV");

    assert!(matches!(
        move_file(&root, &way),
        Err(StoreError::Io { source, .. }) if source.kind() == std::io::ErrorKind::AlreadyExists
    ));

    assert_eq!(fs::read_to_string(root.join("A/C1.NEV")).unwrap(), "one");
    assert_eq!(fs::read_to_string(root.join("B/C1.NEV")).unwrap(), "two");
    assert_eq!(file_place(&root, &way).unwrap(), FilePlace::Unclear);
}

/// A move that fails leaves no new empty folder behind.
#[test]
fn a_refused_move_leaves_no_folder() {
    let root = temp("refused");

    assert!(move_file(&root, &step("A/gone.mov", "B/C/gone.mov")).is_err());

    assert!(!root.join("B").exists());
}

#[test]
fn a_path_out_of_the_source_is_refused() {
    let root = temp("outside");
    put(&root, "C1.NEV", "one");

    for bad in ["../C1.NEV", "/C1.NEV", "", "A//C1.NEV"] {
        assert!(
            matches!(
                move_file(&root, &step("C1.NEV", bad)),
                Err(StoreError::BadPath { .. })
            ),
            "{bad}"
        );
    }
    assert!(root.join("C1.NEV").exists());
}

/// The scan does not follow links, so a file moved behind one would be lost to Klappe.
#[cfg(unix)]
#[test]
fn a_linked_folder_is_no_target() {
    let root = temp("link");
    let other = temp("link-other");
    put(&root, "C1.NEV", "one");
    std::os::unix::fs::symlink(&other, root.join("DT1")).unwrap();

    assert!(move_file(&root, &step("C1.NEV", "DT1/C1.NEV")).is_err());
    assert!(root.join("C1.NEV").exists());
}

#[test]
fn logs_come_back_by_source_in_order_of_age() {
    let dir = temp("logs");
    assert!(read_move_logs(&dir, "s1").unwrap().is_empty());

    let mut first = MoveLog::new("s1", "aaaaaaaa", vec![step("a", "b/a")]);
    let mut second = MoveLog::new("s1", "aaaaaaaa", vec![step("b/a", "c/a")]);
    first.at = "2026-12-17T09:00:00Z".parse().unwrap();
    second.at = "2026-12-17T10:00:00Z".parse().unwrap();
    for log in [&second, &first, &MoveLog::new("s2", "aaaaaaaa", vec![])] {
        write_move_log(&dir, log).unwrap();
    }
    assert_eq!(
        read_move_logs(&dir, "s1").unwrap(),
        [first.clone(), second.clone()]
    );

    second.state = MoveState::Done;
    write_move_log(&dir, &second).unwrap();
    remove_move_log(&dir, &first).unwrap();
    assert_eq!(read_move_logs(&dir, "s1").unwrap(), [second]);
}
