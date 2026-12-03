//! Shared helpers of the `session*` tests.
#![allow(dead_code, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::Session;

pub fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

pub fn open() -> Session {
    Session::open(&example()).unwrap()
}

/// A copy of the example to write to.
pub fn copy(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example(), &dir);
    dir
}

pub fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        std::fs::copy(entry.path(), target).unwrap();
    }
}

pub fn print_texts() -> klappe_services::Texts {
    klappe_services::Texts {
        figure: "Figur".into(),
        camera: "Kamera".into(),
        light: "Licht".into(),
        axis: "Achse".into(),
        path: "Weg".into(),
        mark: "Mark".into(),
        arrival: "Arrival".into(),
        departure: "Departure".into(),
        drawing: Default::default(),
        unit: "m".into(),
        decimal_separator: ',',
        poses: Default::default(),
        shots: klappe_services::ShotTexts::default(),
        lamps: klappe_services::LampTexts::default(),
    }
}
