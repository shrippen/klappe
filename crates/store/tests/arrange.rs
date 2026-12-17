//! Moving the files of a source, and the log of it (D-68, M4).
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_store::{
    file_place, has_offload_lists, lock_moves, move_file, read_klecks_runs, read_move_logs,
    read_sort_settings, remove_klecks_run, remove_move_log, write_move_log, write_sort_settings,
    FileMove, FilePlace, MoveLog, MoveState, SortSettings, Spelling, StoreError,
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
    assert_eq!(file_place(&root, &way).unwrap(), FilePlace::Both);
}

/// Folders in another case, as a disk that does not tell them apart would have them.
#[test]
fn paths_take_the_spelling_of_the_disk() {
    let root = temp("spelling");
    put(&root, "ton/Tag/T1.WAV", "one");
    let mut spelling = Spelling::new(&root);

    assert_eq!(spelling.of("Ton/tag/T1.WAV"), "ton/Tag/T1.WAV");
    assert_eq!(spelling.of("ton/Neu/T2.WAV"), "ton/Neu/T2.WAV");
}

#[test]
fn only_one_moves_files_at_a_time() {
    let config = temp("lock");

    let first = lock_moves(&config).unwrap();
    assert!(first.is_some());
    assert!(lock_moves(&config).unwrap().is_none());

    drop(first);
    assert!(lock_moves(&config).unwrap().is_some());
}

/// With the drive out nothing is made in its place.
#[test]
fn a_missing_source_stays_missing() {
    let root = temp("out").join("card");
    let way = step("A/C1.NEV", "B/C1.NEV");

    assert!(move_file(&root, &way).is_err());

    assert!(!root.exists());
    assert_eq!(file_place(&root, &way).unwrap(), FilePlace::Gone);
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

/// Recorders write times into names; the scan lists them, so they move too.
#[cfg(unix)]
#[test]
fn a_colon_in_a_name_is_no_obstacle() {
    let root = temp("colon");
    put(&root, "A/C1:01.wav", "one");

    move_file(&root, &step("A/C1:01.wav", "DT1/C1:01.wav")).unwrap();

    assert!(root.join("DT1/C1:01.wav").exists());
}

/// The scan does not follow links, so a file moved behind one would be lost to Klappe.
#[cfg(unix)]
#[test]
fn a_linked_folder_is_no_target() {
    let root = temp("link");
    let other = temp("link-other");
    put(&root, "C1.NEV", "one");
    std::os::unix::fs::symlink(&other, root.join("DT1")).unwrap();

    let way = step("C1.NEV", "DT1/C1.NEV");
    assert!(move_file(&root, &way).is_err());
    assert_eq!(file_place(&root, &way).unwrap(), FilePlace::Old);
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

/// The settings lie beside the logs and are none.
#[test]
fn the_sort_settings_round_trip() {
    let dir = temp("settings");
    assert_eq!(read_sort_settings(&dir).unwrap(), None);

    let settings = SortSettings::new("{tag}/{rolle}", true);
    write_sort_settings(&dir, &settings).unwrap();

    assert_eq!(read_sort_settings(&dir).unwrap(), Some(settings));
    assert!(read_move_logs(&dir, "vorlage").unwrap().is_empty());
}

#[test]
fn the_lists_of_an_offload_are_seen() {
    let root = temp("lists");
    put(&root, "abzug.txt", "");
    assert!(!has_offload_lists(&root));

    put(&root, "abzug-20261217-100000.yaml", "");
    assert!(has_offload_lists(&root));
}

/// A file that cannot be read may name any recording; only the user drops it.
#[test]
fn klecks_says_what_it_reads() {
    let dir = temp("klecks");
    assert!(read_klecks_runs(&dir).unwrap().is_empty());
    put(
        &dir,
        "unterwegs/klecks/lauf-aaaaaaaa.yaml",
        "geraet: x\nlebenszeichen: 2026-12-17T10:00:00Z\naufnahmen: [r1, r2]\n",
    );
    put(&dir, "unterwegs/klecks/lauf-bbbbbbbb.yaml", "{");
    put(&dir, "unterwegs/klecks/cccccccc.yaml", "stand: 1");

    let runs = read_klecks_runs(&dir).unwrap();

    assert_eq!(runs.len(), 2);
    assert_eq!(
        runs[0].recordings,
        Some(vec!["r1".to_string(), "r2".into()])
    );
    assert_eq!(runs[0].alive, "2026-12-17T10:00:00Z".parse().ok());
    assert_eq!((runs[1].alive, &runs[1].recordings), (None, &None));

    remove_klecks_run(&dir, "bbbbbbbb").unwrap();
    assert_eq!(read_klecks_runs(&dir).unwrap().len(), 1);
    assert!(remove_klecks_run(&dir, "../x").is_err());
}
