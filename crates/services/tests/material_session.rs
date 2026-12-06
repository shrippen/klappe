//! The open project's material through the session, with the machine file in the config
//! folder. A file of its own: the test sets `XDG_CONFIG_HOME`, which no other test may share.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_services::Session;

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        fs::copy(entry.path(), target).unwrap();
    }
}

#[test]
fn the_session_keeps_the_source_folder_in_the_config_folder() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("services-material-session");
    let _ = fs::remove_dir_all(&root);
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    copy_dir(&example, &root.join("project.klappe"));
    fs::create_dir_all(root.join("card")).unwrap();
    // This test file runs in a process of its own; nothing else reads the variable.
    std::env::set_var("XDG_CONFIG_HOME", root.join("config"));

    let session = Session::open(&root.join("project.klappe")).unwrap();
    let id = session
        .materials()
        .unwrap()
        .add_source("Karte A", &root.join("card"))
        .unwrap();

    let machine = fs::read_to_string(root.join("config/klappe/quellen.yaml")).unwrap();
    assert!(machine.contains(&id), "{machine}");
    let again = Session::open(&root.join("project.klappe")).unwrap();
    let rows = again.materials().unwrap().sources().unwrap();
    assert_eq!(rows[0].path.as_deref(), Some(root.join("card").as_path()));
    let _ = fs::remove_dir_all(&root);
}
