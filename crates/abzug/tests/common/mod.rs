//! Shared by the integration tests: a fake card and its sandbox.

#![allow(clippy::expect_used, dead_code)]

use serde_norway::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};
use twox_hash::XxHash3_128;

pub const CARD_FILES: &[(&str, &[u8])] = &[
    ("A001/clip1.mov", b"first clip, some bytes"),
    ("A001/clip2.mov", b"second clip, other bytes"),
    ("notes.txt", b"root file"),
    ("B002/deep/er/clip3.mov", b"third clip"),
];

/// A test's private folder, removed at the end.
pub struct Sandbox {
    pub root: PathBuf,
}

impl Sandbox {
    pub fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        // Cargo's folder for test files: under the target folder, never /tmp, on every system.
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("klappe-abzug-tests")
            .join(format!("{name}-{}-{nanos}", std::process::id()));
        let sandbox = Self { root };
        for (rel, data) in CARD_FILES {
            let path = sandbox.card().join(rel);
            fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            fs::write(path, data).expect("write card file");
        }
        sandbox
    }

    pub fn card(&self) -> PathBuf {
        self.root.join("CARD01")
    }

    pub fn target(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    /// A Klappe project folder: it holds `projekt.toml`.
    pub fn project(&self) -> PathBuf {
        let dir = self.root.join("projekt");
        fs::create_dir_all(&dir).expect("mkdir project");
        fs::write(dir.join("projekt.toml"), "format_version = 5\n").expect("projekt.toml");
        dir
    }

    pub fn abzug(&self, targets: &[&PathBuf]) -> Output {
        self.abzug_with(&[], targets)
    }

    pub fn abzug_with(&self, extra: &[&str], targets: &[&PathBuf]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_klappe-abzug"));
        cmd.env("XDG_CONFIG_HOME", self.root.join("config"));
        cmd.arg("--quelle").arg(self.card());
        for target in targets {
            cmd.arg("--ziel").arg(target);
        }
        cmd.args(extra);
        cmd.output().expect("run klappe-abzug")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub fn hex_of(data: &[u8]) -> String {
    format!("{:032x}", XxHash3_128::oneshot(data))
}

/// The manifests below `dir` (any depth), parsed.
pub fn manifests(dir: &Path) -> Vec<Value> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).expect("read_dir").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("abzug-") && name.ends_with(".yaml") {
                let text = fs::read_to_string(&path).expect("read manifest");
                found.push(serde_norway::from_str(&text).expect("manifest yaml"));
            }
        }
    }
    found
}
