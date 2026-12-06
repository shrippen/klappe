//! Invented files for the tests.

#![allow(dead_code, clippy::expect_used)]

use jiff::Timestamp;
use klappe_material::{Camera, Catalog, FileInfo, Part, Source};

pub fn file(path: &str) -> FileInfo {
    FileInfo::new(path, 1000)
}

pub fn files(paths: &[&str]) -> Vec<FileInfo> {
    paths.iter().map(|p| file(p)).collect()
}

pub fn at(text: &str) -> Timestamp {
    text.parse().expect("test timestamp")
}

/// A file with a creation time.
pub fn shot(path: &str, created: &str) -> FileInfo {
    let mut f = file(path);
    f.meta.created = Some(at(created));
    f
}

/// A video with creation time, length and camera.
pub fn clip(path: &str, created: &str, duration_s: f64, serial: &str) -> FileInfo {
    let mut f = shot(path, created);
    f.meta.duration_s = Some(duration_s);
    f.meta.camera = Some(Camera {
        make: "Acme".into(),
        model: "C1".into(),
        serial: Some(serial.into()),
    });
    f
}

pub fn catalog() -> Catalog {
    Catalog::new(Source {
        id: "src".into(),
        name: "Card A".into(),
    })
}

pub fn ids() -> impl FnMut() -> String {
    let mut n = 0;
    move || {
        n += 1;
        format!("r{n}")
    }
}

pub fn paths(group: &[klappe_material::Version]) -> Vec<(&str, Part)> {
    group.iter().map(|v| (v.path.as_str(), v.part)).collect()
}
