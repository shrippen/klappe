//! QuickTime keeps its times in UTC. A file of its own: the test sets the zone the probed
//! programs see, which other tests must not share.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use jiff::Timestamp;

/// A zone away from UTC, so a UTC time read as local time is off.
const ZONE: &str = "Europe/Berlin";
const RECORDED_UTC: &str = "2026-12-05T09:15:00Z";

fn installed(program: &str) -> bool {
    Command::new(program)
        .arg("-ver")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

/// A one second MP4 whose QuickTime header says it was recorded at `RECORDED_UTC`.
fn clip(dir: &Path) -> bool {
    Command::new("ffmpeg")
        .args([
            "-v",
            "quiet",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=16x16:d=1",
        ])
        .args(["-metadata", &format!("creation_time={RECORDED_UTC}"), "-y"])
        .arg(dir.join("C0001.MP4"))
        .status()
        .is_ok_and(|s| s.success())
}

/// Runs only where exiftool, ffprobe and ffmpeg are installed.
#[test]
fn a_quicktime_time_is_utc() {
    if !installed("exiftool") || !installed("ffprobe") || !installed("ffmpeg") {
        return;
    }
    // This test file runs in a process of its own; nothing else reads the zone.
    std::env::set_var("TZ", ZONE);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("store-quicktime");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    if !clip(&dir) {
        return;
    }

    let probe = klappe_store::probe_folder(&dir, &|p| p.ends_with(".MP4"));

    let created = probe.files["C0001.MP4"].created.expect("a creation time");
    assert_eq!(created, RECORDED_UTC.parse::<Timestamp>().unwrap());
    let _ = fs::remove_dir_all(&dir);
}
