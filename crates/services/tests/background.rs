//! The set's background image (LH-13): setting, calibrating, moving, removing. Numbers worked
//! out by hand. The images are bare PNG headers: only the pixel size is ever read from them.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::Background;
use klappe_services::{Layer, PlanEdit, Point, Role, ServiceError, Session, Shape, Visibility};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/beispiel.klappe"
);
const IMAGE: &str = "bilder/saal.png";

fn p(x_m: f64, y_m: f64) -> Point {
    Point::new(x_m, y_m)
}

/// A PNG header of `w` x `h` pixels, 8-bit RGB.
fn png(w: u32, h: u32) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    b.extend_from_slice(&13_u32.to_be_bytes());
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&[8, 2, 0, 0, 0]);
    b
}

/// A copy of the example project in a fresh folder, and a place to take an image from.
fn project_dir(name: &str) -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("projekt.klappe");
    copy_dir(Path::new(EXAMPLE), &dir);
    let source = root.join("saal.png");
    std::fs::write(&source, png(1000, 500)).unwrap();

    (dir, source)
}

fn copy_dir(from: &Path, to: &Path) {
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

/// The folder with `bilder/saal.png` (1000 x 500 px) set 10 m wide at (2, 1), turned 30°.
fn with_background(name: &str) -> (Session, PathBuf) {
    let (dir, source) = project_dir(name);
    std::fs::create_dir_all(dir.join("bilder")).unwrap();
    std::fs::copy(&source, dir.join(IMAGE)).unwrap();

    let mut loaded = klappe_store::load(&dir).unwrap();
    loaded.project.locations[0].set.background = Some(Background {
        file: IMAGE.into(),
        at: p(2.0, 1.0),
        width_m: 10.0,
        rotation_deg: 30.0,
        opacity: 0.8,
    });
    klappe_store::save(&dir, &loaded.project, loaded.script.as_deref()).unwrap();

    (Session::open(&dir).unwrap(), dir)
}

fn background(s: &Session) -> Option<Background> {
    s.project().locations[0].set.background.clone()
}

#[test]
fn has_background_follows_the_scenes_set() {
    let (dir, _) = project_dir("bg-has");
    let (with, _) = with_background("bg-has-with");

    assert!(!Session::open(&dir).unwrap().has_background());
    assert!(with.has_background());
}

#[test]
fn sets_a_background_as_wide_as_the_set_and_it_survives_save_and_undo() {
    let (dir, source) = project_dir("bg-set");
    let mut s = Session::open(&dir).unwrap();

    s.edit_plan(PlanEdit::SetBackground { source }).unwrap();

    // The example's set is 20 m wide.
    assert_eq!(
        background(&s),
        Some(Background {
            file: IMAGE.into(),
            at: p(0.0, 0.0),
            width_m: 20.0,
            rotation_deg: 0.0,
            opacity: 0.5,
        })
    );
    assert!(dir.join(IMAGE).is_file());

    s.save(klappe_services::OnOutside::Overwrite).unwrap();
    let reopened = Session::open(&dir).unwrap();
    assert_eq!(background(&reopened), background(&s));

    // Undo takes the model back; the copied file stays.
    s.undo();
    assert_eq!(background(&s), None);
    assert!(dir.join(IMAGE).is_file());
}

#[test]
fn a_file_that_is_no_image_changes_nothing() {
    let (dir, source) = project_dir("bg-bad-file");
    std::fs::write(&source, b"no image").unwrap();
    let mut s = Session::open(&dir).unwrap();

    let result = s.edit_plan(PlanEdit::SetBackground { source });

    assert!(matches!(result, Err(ServiceError::Store(_))));
    assert_eq!(background(&s), None);
    assert!(!s.is_dirty());
}

#[test]
fn a_preview_copies_no_file() {
    let (dir, source) = project_dir("bg-preview");
    let s = Session::open(&dir).unwrap();

    s.preview(&PlanEdit::SetBackground { source }).unwrap();

    assert!(!dir.join("bilder").exists());
}

/// 1000 px set 10 m wide at (2, 1). Two points 4 m apart on the plan are 5 m in truth: the
/// image grows by 5 / 4 = 1.25 to 12.5 m. Its corner is 2 m left of and 2 m above (4, 3), so
/// it moves to 2.5 m left and above: (1.5, 0.5). The turn stays.
#[test]
fn calibrating_scales_the_image_about_the_first_point() {
    let (mut s, _) = with_background("bg-calibrate");

    s.edit_plan(PlanEdit::Calibrate {
        from: p(4.0, 3.0),
        to: p(8.0, 3.0),
        distance_m: 5.0,
    })
    .unwrap();

    let bg = background(&s).unwrap();
    assert_eq!(bg.width_m, 12.5);
    assert_eq!(bg.at, p(1.5, 0.5));
    assert_eq!(bg.rotation_deg, 30.0);
    assert_eq!(bg.opacity, 0.8);

    // 12.5 m wide, 1000 x 500 px: 6.25 m deep.
    let depth_m = s.display_list().items.iter().find_map(|i| match i.shape {
        Shape::Image { depth_m, .. } => Some(depth_m),
        _ => None,
    });
    assert_eq!(depth_m, Some(6.25));
}

/// The measured stretch is not along an axis: 3-4-5 triangle, 5 m shown, 2 m in truth.
#[test]
fn calibrating_works_on_a_slanted_stretch() {
    let (mut s, _) = with_background("bg-slanted");

    s.edit_plan(PlanEdit::Calibrate {
        from: p(2.0, 1.0),
        to: p(5.0, 5.0),
        distance_m: 2.0,
    })
    .unwrap();

    // From the corner itself: the corner stays, the width shrinks by 2 / 5.
    let bg = background(&s).unwrap();
    assert_eq!(bg.at, p(2.0, 1.0));
    assert_eq!(bg.width_m, 4.0);
}

#[test]
fn calibrating_refuses_what_has_no_scale() {
    let (mut s, _) = with_background("bg-refuse");
    let before = background(&s);
    let calibrate = |from, to, distance_m| PlanEdit::Calibrate {
        from,
        to,
        distance_m,
    };

    let same_point = calibrate(p(1.0, 1.0), p(1.0, 1.0), 3.0);
    let no_distance = calibrate(p(0.0, 0.0), p(1.0, 0.0), 0.0);
    let negative = calibrate(p(0.0, 0.0), p(1.0, 0.0), -2.0);
    let not_a_number = calibrate(p(0.0, 0.0), p(1.0, 0.0), f64::NAN);
    let infinite = calibrate(p(0.0, 0.0), p(1.0, 0.0), f64::INFINITY);
    let bad_point = calibrate(p(f64::NAN, 0.0), p(1.0, 0.0), 2.0);

    for edit in [
        same_point,
        no_distance,
        negative,
        not_a_number,
        infinite,
        bad_point,
    ] {
        let result = s.edit_plan(edit);
        assert!(matches!(result, Err(ServiceError::BadValue { .. })));
    }
    assert_eq!(background(&s), before);
    assert!(!s.is_dirty());
}

#[test]
fn without_a_background_there_is_nothing_to_change() {
    let (dir, _) = project_dir("bg-none");
    let mut s = Session::open(&dir).unwrap();

    let edits = [
        PlanEdit::Calibrate {
            from: p(0.0, 0.0),
            to: p(1.0, 0.0),
            distance_m: 1.0,
        },
        PlanEdit::MoveBackground {
            dx_m: 1.0,
            dy_m: 1.0,
        },
        PlanEdit::RemoveBackground,
    ];
    for edit in edits {
        assert!(matches!(s.edit_plan(edit), Err(ServiceError::Gone)));
    }
}

#[test]
fn moves_and_removes_with_undo() {
    let (mut s, dir) = with_background("bg-move");

    s.edit_plan(PlanEdit::MoveBackground {
        dx_m: 1.5,
        dy_m: -0.5,
    })
    .unwrap();
    let moved = background(&s).unwrap();
    assert_eq!(moved.at, p(3.5, 0.5));
    assert_eq!(moved.width_m, 10.0);

    s.edit_plan(PlanEdit::RemoveBackground).unwrap();
    assert_eq!(background(&s), None);
    assert!(dir.join(IMAGE).is_file());

    s.undo();
    assert_eq!(background(&s), Some(moved));
}

#[test]
fn the_image_is_the_hindmost_item_of_the_set_layer_and_cannot_be_picked() {
    let (mut s, _) = with_background("bg-list");

    let list = s.display_list();
    let first = list.items.first().unwrap();
    assert_eq!(first.role, Role::Background);
    assert!(matches!(
        &first.shape,
        Shape::Image { file, width_m, depth_m, rotation_deg, opacity, .. }
            if file == IMAGE && *width_m == 10.0 && *depth_m == 5.0
                && *rotation_deg == 30.0 && *opacity == 0.8
    ));
    // Inside the image, where no wall, object or figure is.
    assert_eq!(s.pick(p(3.0, 2.0)), None);

    s.set_layer(Layer::Set, Visibility::Hidden);
    let hidden = s.display_list();
    assert!(hidden.items.iter().all(|i| i.role != Role::Background));
}

/// A missing file draws nothing; the plan still opens.
#[test]
fn a_missing_image_is_left_out() {
    let (s, dir) = with_background("bg-missing");
    let has_image = |s: &Session| {
        s.display_list()
            .items
            .iter()
            .any(|i| i.role == Role::Background)
    };

    assert!(has_image(&s));
    std::fs::remove_file(dir.join(IMAGE)).unwrap();
    assert!(!has_image(&s));

    let fresh = Session::open(&dir).unwrap();
    assert!(!has_image(&fresh));
}

/// A JPEG of 1000 x 500 px: SOI, SOF0 (8 bits, 500 high, 1000 wide, 3 components), EOI.
const JPEG: [u8; 23] = [
    0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x01, 0xF4, 0x03, 0xE8, 0x03, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0xFF, 0xD9,
];

#[test]
fn the_pdf_carries_the_background_image() {
    let (_, dir) = with_background("bg-pdf");
    std::fs::write(dir.join(IMAGE), JPEG).unwrap();
    let s = Session::open(&dir).unwrap();
    let path = dir.join("plan.pdf");
    let texts = klappe_services::Texts {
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
    };

    s.export_pdf(
        &path,
        klappe_services::Paper::A4,
        texts,
        klappe_services::ShotOrder::Cut,
    )
    .unwrap();

    let bytes = std::fs::read(&path).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Width 1000 /Height 500 /ColorSpace /DeviceRGB"));
    assert!(text.contains("/Filter /DCTDecode"));
}

/// A PNG of 4 x 2 red pixels, decodable (unlike the bare headers above).
const RED_PNG: [u8; 73] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x02, 0x08, 0x02, 0x00, 0x00, 0x00, 0xF0, 0xCA, 0xEA,
    0x34, 0x00, 0x00, 0x00, 0x10, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0xF8, 0xAF, 0xA0, 0x00,
    0x47, 0x0C, 0xC8, 0x1C, 0x00, 0x88, 0xAA, 0x09, 0xF9, 0x2D, 0x71, 0xAE, 0x17, 0x00, 0x00, 0x00,
    0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn texts() -> klappe_services::Texts {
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

#[test]
fn the_png_and_svg_carry_the_background_image() {
    let (_, dir) = with_background("bg-raster");
    std::fs::write(dir.join(IMAGE), RED_PNG).unwrap();
    let s = Session::open(&dir).unwrap();
    let png = dir.join("plan.png");
    let svg = dir.join("plan.svg");

    s.export_png(&png, klappe_services::Paper::A4, texts())
        .unwrap();
    s.export_svg(&svg, klappe_services::Paper::A4, texts())
        .unwrap();

    // The same plan without the image is a different picture.
    let (plain_dir, _) = project_dir("bg-raster-plain");
    let plain_png = plain_dir.join("plain.png");
    Session::open(&plain_dir)
        .unwrap()
        .export_png(&plain_png, klappe_services::Paper::A4, texts())
        .unwrap();
    assert_ne!(
        std::fs::read(&png).unwrap(),
        std::fs::read(&plain_png).unwrap()
    );
    assert!(std::fs::read_to_string(&svg).unwrap().contains("<image "));
}

/// `bilder/` is the user's: a file replaced during the session, with another aspect ratio
/// under the same name, shows with its new depth (10 m wide: 1000 x 500 px is 5 m deep,
/// 1000 x 1000 px is 10 m).
#[test]
fn a_replaced_image_is_measured_again() {
    let (s, dir) = with_background("bg-replaced");
    let depth_m = |s: &Session| {
        s.display_list().items.iter().find_map(|i| match i.shape {
            Shape::Image { depth_m, .. } => Some(depth_m),
            _ => None,
        })
    };
    assert_eq!(depth_m(&s), Some(5.0));

    // One byte more, so that the length differs whatever the clock's resolution.
    let mut square = png(1000, 1000);
    square.push(0);
    std::fs::write(dir.join(IMAGE), square).unwrap();

    assert_eq!(depth_m(&s), Some(10.0));
}

/// A CMYK JPEG already in the project (added by hand or by an older version) stays on the
/// plan: the export prints no image for it, but the screen and SVG still show it.
#[test]
fn a_background_the_pdf_cannot_print_is_still_drawn() {
    let (s, dir) = with_background("bg-cmyk");
    let mut cmyk = JPEG;
    cmyk[11] = 4;
    std::fs::write(dir.join(IMAGE), cmyk).unwrap();

    let drawn = s
        .display_list()
        .items
        .iter()
        .any(|i| i.role == Role::Background);

    assert!(drawn);
}
