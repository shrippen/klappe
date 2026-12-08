//! The files of the WebDAV sync: what is listed, which paths are taken, where the state lies.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use klappe_store::{
    config_dir, read_sync_file, remove_sync_file, state_file, sync_files, sync_hash,
    write_sync_file, StoreError,
};

fn temp(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("store-abgleich-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn paths(dir: &std::path::Path) -> Vec<String> {
    sync_files(dir)
        .unwrap()
        .into_iter()
        .map(|f| f.path)
        .collect()
}

#[test]
fn hidden_entries_and_links_are_left_out() {
    let dir = temp("list");
    fs::create_dir_all(dir.join("szenen/tief")).unwrap();
    fs::create_dir_all(dir.join(".sicherung")).unwrap();
    fs::create_dir_all(dir.join(".git")).unwrap();
    fs::write(dir.join("a.toml"), "a").unwrap();
    fs::write(dir.join("szenen/tief/b.toml"), "b").unwrap();
    fs::write(dir.join(".sicherung/c.toml"), "c").unwrap();
    fs::write(dir.join(".git/HEAD"), "h").unwrap();
    fs::write(dir.join(".lock"), "l").unwrap();
    fs::write(dir.join("szenen/.versteckt"), "v").unwrap();
    let outside = temp("list-outside");
    fs::write(outside.join("x.toml"), "x").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(outside.join("x.toml"), dir.join("link.toml")).unwrap();
        std::os::unix::fs::symlink(&outside, dir.join("linkdir")).unwrap();
    }

    assert_eq!(paths(&dir), vec!["a.toml", "szenen/tief/b.toml"]);
}

#[test]
fn every_dot_name_is_left_out_and_a_plain_file_listed() {
    let dir = temp("dots");
    fs::create_dir_all(dir.join(".git")).unwrap();
    fs::create_dir_all(dir.join(".abgleich")).unwrap();
    fs::create_dir_all(dir.join(".x")).unwrap();
    fs::write(dir.join(".git/HEAD"), "h").unwrap();
    fs::write(dir.join(".abgleich/a.yaml"), "a").unwrap();
    fs::write(dir.join(".x/inner.txt"), "i").unwrap();
    fs::write(dir.join(".versteckt.txt"), "v").unwrap();
    fs::write(dir.join("normal.txt"), "n").unwrap();

    assert_eq!(paths(&dir), vec!["normal.txt"]);
}

#[test]
fn the_hash_follows_the_content() {
    let dir = temp("hash");
    fs::write(dir.join("a.toml"), "eins").unwrap();
    let before = sync_files(&dir).unwrap();
    fs::write(dir.join("a.toml"), "zwei").unwrap();
    let after = sync_files(&dir).unwrap();

    assert_ne!(before[0].hash, after[0].hash);
    assert_eq!(before[0].hash, sync_hash(b"eins"));
    assert_eq!(before[0].hash.len(), 32);
    assert_eq!(before[0].size, 4);
}

#[test]
fn a_file_is_written_read_and_removed_by_its_path() {
    let dir = temp("rw");

    write_sync_file(&dir, "szenen/a/b.toml", b"x").unwrap();
    assert_eq!(
        read_sync_file(&dir, "szenen/a/b.toml").unwrap(),
        Some(b"x".to_vec())
    );
    assert_eq!(read_sync_file(&dir, "nein.toml").unwrap(), None);

    remove_sync_file(&dir, "szenen/a/b.toml").unwrap();
    remove_sync_file(&dir, "szenen/a/b.toml").unwrap();
    assert_eq!(read_sync_file(&dir, "szenen/a/b.toml").unwrap(), None);
    assert!(dir.join("szenen/a").is_dir());
}

#[test]
fn a_path_that_is_not_plain_is_refused_and_writes_nothing() {
    let dir = temp("bad");
    let bad = [
        "",
        "/abs.toml",
        "a//b.toml",
        "a/",
        "../x.toml",
        "a/../x.toml",
        "./x.toml",
        "a/./x.toml",
        "a\\b.toml",
        "C:x.toml",
        "a:b",
        "a\nb",
        ".hidden",
        "a/.hidden/b",
        ".git/config",
    ];

    for path in bad {
        let write = write_sync_file(&dir, path, b"x");
        assert!(matches!(write, Err(StoreError::BadPath { .. })), "{path:?}");
        assert!(matches!(
            read_sync_file(&dir, path),
            Err(StoreError::BadPath { .. })
        ));
        assert!(matches!(
            remove_sync_file(&dir, path),
            Err(StoreError::BadPath { .. })
        ));
    }

    assert!(fs::read_dir(&dir).unwrap().next().is_none());
    assert!(!dir.parent().unwrap().join("x.toml").exists());
}

#[cfg(unix)]
#[test]
fn a_link_as_a_folder_or_file_is_refused() {
    let dir = temp("link");
    let outside = temp("link-outside");
    std::os::unix::fs::symlink(&outside, dir.join("aus")).unwrap();
    std::os::unix::fs::symlink(outside.join("x"), dir.join("datei")).unwrap();

    let through = write_sync_file(&dir, "aus/neu.toml", b"x");
    let onto = write_sync_file(&dir, "datei", b"x");

    assert!(matches!(through, Err(StoreError::BadPath { .. })));
    assert!(matches!(onto, Err(StoreError::BadPath { .. })));
    assert!(matches!(
        read_sync_file(&dir, "aus/neu.toml"),
        Err(StoreError::BadPath { .. })
    ));
    assert!(fs::read_dir(&outside).unwrap().next().is_none());
}

#[test]
fn a_missing_project_folder_is_not_made_by_a_write() {
    let dir = temp("gone").join("nicht-da");

    assert!(write_sync_file(&dir, "a.toml", b"x").is_err());
    assert!(!dir.exists());
}

/// One test sets the process's config folder, so nothing else here reads it.
#[test]
fn the_state_lies_in_the_config_folder_by_the_folders_hash() {
    let config = temp("config");
    std::env::set_var("XDG_CONFIG_HOME", &config);
    let project = temp("state").join("a");
    fs::create_dir_all(&project).unwrap();
    let other = project.parent().unwrap().join("b");
    fs::create_dir_all(&other).unwrap();

    let plain = state_file(&project).unwrap();
    let detour = state_file(&project.join("../a")).unwrap();
    let another = state_file(&other).unwrap();

    assert_eq!(config_dir().unwrap(), config.join("klappe"));
    assert_eq!(plain, detour);
    assert_ne!(plain, another);
    assert_eq!(plain.parent().unwrap(), config.join("klappe/abgleich"));
    let name = plain.file_stem().unwrap().to_str().unwrap();
    assert_eq!(name.len(), 32);
    assert!(name.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(state_file(&project.join("fehlt")).is_err());
}
