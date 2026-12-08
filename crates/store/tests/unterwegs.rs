//! The files of Klappe Companion's modules in `unterwegs/` as bytes (E-19).
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use klappe_store::{read_device_files, this_device, write_device_file};

fn tmp(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("unterwegs-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    dir
}

#[test]
fn reads_the_device_files_and_leaves_the_rest() {
    let dir = tmp("read");
    let folder = dir.join("unterwegs/vfx");
    fs::create_dir_all(folder.join("medien/0000000a")).unwrap();
    fs::write(folder.join("0000000b.yaml"), "b").unwrap();
    fs::write(folder.join("0000000a.yaml"), "a").unwrap();
    fs::write(folder.join("0000000a.txt"), "x").unwrap();
    fs::write(folder.join(".0000000c.yaml"), "x").unwrap();
    fs::write(folder.join("medien/0000000a/p.yaml"), "x").unwrap();

    let found = read_device_files(&dir, "vfx").unwrap();

    assert_eq!(
        found,
        [
            ("0000000a".to_string(), b"a".to_vec()),
            ("0000000b".to_string(), b"b".to_vec()),
        ]
    );
    assert_eq!(read_device_files(&dir, "begehung").unwrap(), []);
}

#[test]
fn writes_whole_files_and_refuses_an_unsafe_device() {
    let dir = tmp("write");

    write_device_file(&dir, "vfx", "0000000a", b"eins").unwrap();
    write_device_file(&dir, "vfx", "0000000a", b"zwei").unwrap();

    assert_eq!(
        fs::read(dir.join("unterwegs/vfx/0000000a.yaml")).unwrap(),
        b"zwei"
    );
    assert!(write_device_file(&dir, "vfx", "../x", b"x").is_err());
    assert!(write_device_file(&dir.join("fehlt"), "vfx", "0000000a", b"x").is_err());
    assert_eq!(fs::read_dir(dir.join("unterwegs/vfx")).unwrap().count(), 1);
}

#[test]
fn the_device_id_is_made_once_in_the_companions_format() {
    let config = tmp("device");

    let id = this_device(&config).unwrap();

    assert_eq!(id.len(), 8);
    assert!(id
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_uppercase()));
    assert_eq!(this_device(&config).unwrap(), id);
    assert_eq!(fs::read_to_string(config.join("geraet")).unwrap(), id);

    // An id that is there (made by klappe-abzug) is kept.
    fs::write(config.join("geraet"), "12345678\n").unwrap();
    assert_eq!(this_device(&config).unwrap(), "12345678");

    // One klappe-abzug would not take is made anew, as abzug does.
    fs::write(config.join("geraet"), "laptop\n").unwrap();
    let made = this_device(&config).unwrap();
    assert_ne!(made, "laptop");
    assert_eq!(made.len(), 8);
}
