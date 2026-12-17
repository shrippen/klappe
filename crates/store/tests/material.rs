//! The material files: catalogues as bytes, the machine's source paths, the scan (D-68).
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use klappe_store::{
    read_catalogs, read_source_paths, scan_folder, write_catalog, write_source_paths, SourcePaths,
    StoreError,
};

fn temp(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("store-material-{name}"));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn catalogs_are_read_by_id_and_hidden_files_skipped() {
    let dir = temp("catalogs");
    write_catalog(&dir, "bbb", b"b").unwrap();
    write_catalog(&dir, "aaa", b"a").unwrap();
    fs::write(dir.join("material/.aaa.yaml.tmp"), b"x").unwrap();
    fs::write(dir.join("material/note.txt"), b"x").unwrap();

    let read = read_catalogs(&dir).unwrap();

    assert_eq!(
        read,
        vec![
            ("aaa".to_string(), b"a".to_vec()),
            ("bbb".to_string(), b"b".to_vec())
        ]
    );
    assert!(read_catalogs(&dir.join("none")).unwrap().is_empty());
}

#[test]
fn a_catalog_id_is_a_safe_file_name() {
    assert!(matches!(
        write_catalog(&temp("bad"), "../x", b""),
        Err(StoreError::BadId { .. })
    ));
}

#[test]
fn source_paths_round_trip_and_a_missing_file_is_empty() {
    let dir = temp("paths");
    let file = dir.join("klappe/quellen.yaml");
    assert!(read_source_paths(&file).unwrap().is_empty());

    let mut paths = SourcePaths::new();
    paths.insert("s1".into(), PathBuf::from("/media/card"));
    write_source_paths(&file, &paths).unwrap();

    assert_eq!(read_source_paths(&file).unwrap(), paths);
}

#[test]
fn a_scan_skips_hidden_partial_and_links() {
    let root = temp("scan");
    fs::create_dir_all(root.join("DT1/Main")).unwrap();
    fs::create_dir_all(root.join(".trash")).unwrap();
    fs::write(root.join("DT1/Main/C0001.MP4"), b"12345").unwrap();
    fs::write(root.join("DT1/Main/C0002.MP4.abzug-teil"), b"1").unwrap();
    fs::write(root.join(".hidden"), b"1").unwrap();
    fs::write(root.join(".trash/x.mp4"), b"1").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join("DT1"), root.join("link")).unwrap();

    let found = scan_folder(&root).unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "DT1/Main/C0001.MP4");
    assert_eq!(found[0].size, 5);
    assert!(found[0].modified.is_some());
}

/// What an offload writes about the files is no material: it would become a recording, and
/// sorting would move the list away from the files it names.
#[test]
fn the_lists_of_an_offload_are_no_material() {
    let root = temp("lists");
    fs::create_dir_all(root.join("ascmhl")).unwrap();
    fs::write(root.join("ascmhl/0001_x.mhl"), b"1").unwrap();
    fs::write(root.join("ascmhl/ascmhl_chain.xml"), b"1").unwrap();
    fs::write(root.join("abzug-20261217-130128.yaml"), b"1").unwrap();
    fs::write(root.join("abzug-notes.txt"), b"1").unwrap();

    let found = scan_folder(&root).unwrap();

    let paths: Vec<&str> = found.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["abzug-notes.txt"]);
}

/// Whether `program` can be started.
fn installed(program: &str) -> bool {
    std::process::Command::new(program)
        .arg("-h")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

/// A WAV of one second of silence: 8 kHz, 8 bit, mono.
fn silent_wav() -> Vec<u8> {
    const RATE: u32 = 8000;
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + RATE).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(8u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(RATE.to_le_bytes());
    wav.extend(std::iter::repeat_n(128u8, RATE as usize));
    wav
}

/// Runs the real programs when they are installed; otherwise there is nothing to check.
#[test]
fn the_real_programs_read_a_generated_wav() {
    if !installed("exiftool") || !installed("ffprobe") {
        return;
    }
    let root = temp("probe");
    fs::create_dir_all(root.join("Ton")).unwrap();
    fs::write(root.join("Ton/A001.WAV"), silent_wav()).unwrap();

    let probe = klappe_store::probe_folder(&root, &|p| p.ends_with(".WAV"));

    assert!(probe.missing.is_empty(), "{:?}", probe.missing);
    let wav = &probe.files["Ton/A001.WAV"];
    assert!((wav.duration_s.unwrap() - 1.0).abs() < 0.01, "{wav:?}");
}
