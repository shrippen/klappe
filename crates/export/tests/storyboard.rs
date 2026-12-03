//! The shot's short name (LH-110) in every shot list of the export, and its storyboard image
//! (LH-74) in the printed one: a column after the short name, the image fitted into a box.
#![allow(clippy::unwrap_used)]

mod common;

use klappe_export::{
    pdf_with_shots, shots_csv, ExportError, Orientation, Page, ShotColumns, ShotOrder, ShotTexts,
    Theme,
};
use klappe_model::{FloorPlan, Shot};

const FILE: &str = "bilder/s12-1.jpg";

/// SOI, SOF0 (8 bits, 20 high, 30 wide, 3 components): enough for the export.
const JPEG: [u8; 23] = [
    0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x14, 0x00, 0x1E, 0x03, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0xFF, 0xD9,
];

fn texts() -> ShotTexts {
    ShotTexts {
        title: "Shotliste".into(),
        columns: ShotColumns {
            number: "Nummer".into(),
            camera: "Kamera".into(),
            short_name: "Kurzname".into(),
            image: "Storyboard-Bild".into(),
            lens_mm: "Objektiv".into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Shots 12.1 to 12.`n` of camera A, named "Gang 1" …; the first `with_image` show `FILE`.
fn plan(n: usize, with_image: usize) -> FloorPlan {
    let mut plan = common::plan();
    plan.shots = (1..=n)
        .map(|k| Shot {
            short_name: format!("Gang {k}"),
            image: (k <= with_image).then(|| FILE.to_owned()),
            ..Shot::new(format!("s{k}"), format!("12.{k}"), "a", 0.0, 2.0)
        })
        .collect();

    plan
}

fn page(orientation: Orientation, with_bytes: bool) -> Page {
    let mut page = common::page();
    page.orientation = orientation;
    page.texts.shots = texts();
    if with_bytes {
        page.images.insert(FILE.into(), JPEG.to_vec());
    }

    page
}

fn pdf(plan: &FloorPlan, page: &Page) -> Result<String, ExportError> {
    let bytes = pdf_with_shots(&common::list(), page, Theme::Light, plan, ShotOrder::Cut)?;

    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[test]
fn the_csv_has_the_short_name_after_the_camera() {
    let csv = shots_csv(&plan(2, 0), &texts(), ShotOrder::Cut);
    let rows: Vec<Vec<&str>> = csv
        .lines()
        .map(|l| l.split(',').take(3).collect())
        .collect();

    assert_eq!(rows[0], ["Nummer", "Kamera", "Kurzname"]);
    assert_eq!(rows[1], ["12.1", "A", "Gang 1"]);
    assert_eq!(rows[2], ["12.2", "A", "Gang 2"]);
}

/// The lists as tables (CSV, and ODS and XLSX, which are made from the same table) take the
/// short name but no image column: the image is only printed.
#[test]
fn the_tables_have_no_image_column() {
    let csv = shots_csv(&plan(1, 1), &texts(), ShotOrder::Cut);

    assert!(!csv.contains("Storyboard-Bild"), "{csv}");
    assert!(!csv.contains(FILE), "{csv}");
}

#[test]
fn the_printed_list_shows_the_short_name_upright_and_across() {
    for orientation in [Orientation::Landscape, Orientation::Portrait] {
        let text = pdf(&plan(2, 0), &page(orientation, false)).unwrap();

        assert!(text.contains("(Kurzname)"), "{orientation:?}");
        assert!(text.contains("(Gang 2)"), "{orientation:?}");
    }
}

/// Without any image the list looks as before: no image column, no image.
#[test]
fn without_images_there_is_no_image_column() {
    let text = pdf(&plan(2, 0), &page(Orientation::Landscape, false)).unwrap();

    assert!(!text.contains("Storyboard-Bild"));
    assert!(!text.contains("/Subtype /Image"));
}

/// The 30 x 20 pixel image fills the 64 x 36 pt box as far as its sides allow: 54 x 36 pt.
#[test]
fn the_printed_list_shows_the_image_with_its_sides_kept() {
    for orientation in [Orientation::Landscape, Orientation::Portrait] {
        let text = pdf(&plan(2, 1), &page(orientation, true)).unwrap();

        assert!(text.contains("(Storyboard-Bild)"), "{orientation:?}");
        assert!(text.contains("/Im0 Do"), "{orientation:?}");
        assert!(text.contains("54 0 0 36 "), "{orientation:?}");
        assert!(text.contains("/Width 30 /Height 20"), "{orientation:?}");
    }
}

/// Shots that show the same file share one image in the file.
#[test]
fn one_file_is_one_image() {
    let text = pdf(&plan(3, 3), &page(Orientation::Landscape, true)).unwrap();

    assert_eq!(text.matches("/Subtype /Image").count(), 1);
    assert_eq!(text.matches("/Im0 Do").count(), 3);
}

/// A row with an image is as high as the image needs, so fewer rows fit a sheet.
#[test]
fn rows_with_images_take_more_sheets() {
    let sheets = |with_image: usize| {
        let text = pdf(&plan(40, with_image), &page(Orientation::Landscape, true)).unwrap();

        text.matches("/Type /Page /").count()
    };

    assert!(sheets(40) > sheets(0));
}

/// The caller could not read the file: the shot prints without an image.
#[test]
fn an_image_not_handed_in_is_left_out() {
    let text = pdf(&plan(1, 1), &page(Orientation::Landscape, false)).unwrap();

    assert!(text.contains("(Gang 1)"));
    assert!(!text.contains("/Subtype /Image"));
}

/// Bytes that are no image stop the export, as on the plan.
#[test]
fn bytes_that_are_no_image_are_an_error() {
    let mut page = page(Orientation::Landscape, false);
    page.images.insert(FILE.into(), b"GIF89a".to_vec());
    let result = pdf(&plan(1, 1), &page);

    assert!(
        matches!(result, Err(ExportError::Image { ref file, .. }) if file == FILE),
        "{result:?}"
    );
}
