//! The session's prints and exports on the example project.
#![allow(clippy::unwrap_used)]

mod session_common;

use std::path::Path;

use klappe_services::{ServiceError, ShotOrder};
use session_common::{open, print_texts};

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

#[test]
fn prints_the_plan_as_png() {
    let s = open();
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-plan.png");

    s.export_png(&path, klappe_services::Paper::A4, print_texts())
        .unwrap();

    assert!(std::fs::read(&path).unwrap().starts_with(PNG_SIGNATURE));
}

/// Exports are written aside and renamed: no half file, no temp file left, an old file replaced.
#[test]
fn an_export_replaces_the_file_whole() {
    let s = open();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-atomic");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("plan.png");
    std::fs::write(&path, "old").unwrap();

    s.export_png(&path, klappe_services::Paper::A4, print_texts())
        .unwrap();

    assert!(std::fs::read(&path).unwrap().starts_with(PNG_SIGNATURE));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
}

/// Review of PR 58: a failed export names the file the user chose, not the temp file beside it.
#[cfg(unix)]
#[test]
fn a_failed_export_names_the_file() {
    use std::os::unix::fs::PermissionsExt;

    let s = open();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-read-only");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let path = dir.join("plan.png");

    let err = s.export_png(&path, klappe_services::Paper::A4, print_texts());
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();

    match err {
        Err(ServiceError::Write { path: named, .. }) => assert_eq!(named, path),
        other => panic!("{other:?}"),
    }
}

#[test]
fn prints_the_plan_as_svg() {
    let s = open();
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-plan.svg");

    s.export_svg(&path, klappe_services::Paper::A3, print_texts())
        .unwrap();

    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("<svg"));
    assert!(text.contains("INT. SÄNGERSAAL"));
    assert!(text.contains("Achse"));
}

#[test]
fn selects_a_plan_by_id() {
    let mut s = open();

    assert!(matches!(
        s.select_plan("nope"),
        Err(ServiceError::NoPlan(_))
    ));
    let id = s.plan().unwrap().id.clone();
    s.select_plan(&id).unwrap();
    assert_eq!(s.plan().unwrap().id, id);
}

#[test]
fn prints_the_plan_as_pdf() {
    let s = open();
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-plan.pdf");
    let texts = print_texts();

    s.export_pdf(&path, klappe_services::Paper::A4, texts, ShotOrder::Cut)
        .unwrap();

    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    // The plan, one sheet of shots and one of camera views (LH-86).
    assert_eq!(
        String::from_utf8_lossy(&bytes)
            .matches("/Type /Page /")
            .count(),
        3
    );
    assert_eq!(s.plan_title(), "12 · INT. SÄNGERSAAL – TAG · Plan A");
}

#[test]
fn prints_the_pdf_on_a3() {
    let s = open();
    let a4 = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-plan-a4.pdf");
    let a3 = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-plan-a3.pdf");

    s.export_pdf(
        &a4,
        klappe_services::Paper::A4,
        print_texts(),
        ShotOrder::Cut,
    )
    .unwrap();
    s.export_pdf(
        &a3,
        klappe_services::Paper::A3,
        print_texts(),
        ShotOrder::Cut,
    )
    .unwrap();

    // Landscape, in points: A4 is 297 x 210 mm = 841.89 x 595.28, A3 is 420 x 297 mm = 1190.55 x 841.89.
    let text = |path: &Path| String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
    assert!(text(&a4).contains("/MediaBox [0 0 841.89 595.28]"));
    assert!(text(&a3).contains("/MediaBox [0 0 1190.55 841.89]"));
}

#[test]
fn writes_the_shot_list_as_ods_and_xlsx() {
    let s = open();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let mut texts = print_texts();
    texts.shots.columns.number = "Nummer".into();

    s.export_ods(&dir.join("session-shots.ods"), &texts, ShotOrder::Cut)
        .unwrap();
    s.export_xlsx(&dir.join("session-shots.xlsx"), &texts, ShotOrder::Cut)
        .unwrap();

    for name in ["session-shots.ods", "session-shots.xlsx"] {
        let bytes = std::fs::read(dir.join(name)).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert_eq!(&bytes[..2], b"PK", "{name}");
        assert!(text.contains("Nummer"), "{name}");
        assert!(text.contains("12.1"), "{name}");
    }
}

#[test]
fn writes_one_picture_per_mark() {
    let mut s = open();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-frames");
    let _ = std::fs::remove_dir_all(&dir);
    s.set_time(7.5);

    let files = s
        .export_frames(&dir, klappe_services::Paper::A4, &print_texts())
        .unwrap();

    // Marks at 0, 6, 9, 14 and 20 s.
    let names: Vec<String> = files
        .iter()
        .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "12-01-00-00.png",
            "12-02-00-06.png",
            "12-03-00-09.png",
            "12-04-00-14.png",
            "12-05-00-20.png"
        ]
    );
    let pictures: Vec<Vec<u8>> = files.iter().map(|f| std::fs::read(f).unwrap()).collect();
    assert!(pictures.iter().all(|p| p.starts_with(b"\x89PNG")));
    // The figures move between the marks: the pictures differ.
    assert_ne!(pictures[0], pictures[1]);
    assert_ne!(pictures[1], pictures[2]);
    assert_ne!(pictures[2], pictures[3]);
    // The playhead stays where it was.
    assert_eq!(s.time_s(), 7.5);
}

#[test]
fn pictures_never_land_among_old_files() {
    let mut s = open();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-frames-twice");
    let _ = std::fs::remove_dir_all(&dir);
    let paper = klappe_services::Paper::A4;

    s.export_frames(&dir, paper, &print_texts()).unwrap();
    let again = s.export_frames(&dir, paper, &print_texts());

    assert!(matches!(again, Err(ServiceError::NotEmpty(_))), "{again:?}");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 5);
}

#[test]
fn writes_the_shot_list_as_csv() {
    let s = open();
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-shots.csv");
    let mut texts = print_texts();
    texts.shots.columns.number = "Nummer".into();

    s.export_csv(&path, &texts, ShotOrder::Cut).unwrap();

    let csv = std::fs::read_to_string(&path).unwrap();
    let rows: Vec<&str> = csv.split("\r\n").collect();
    assert!(rows[0].starts_with("Nummer,"));
    // Head, one row per shot, and the empty rest after the last line end.
    assert_eq!(rows.len(), s.shots().len() + 2);
    assert!(rows[1].starts_with("12.1,"));
}
