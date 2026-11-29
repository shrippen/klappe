#![allow(clippy::unwrap_used)]
use super::*;

/// Largest allowed difference per sample against `djpeg -nosmooth` (libjpeg-turbo,
/// integer IDCT): the two IDCTs and colour conversions round differently.
const TOLERANCE: u8 = 2;

fn check(jpeg: &[u8], reference: &[u8]) {
    let pic = decode_jpeg(jpeg).unwrap();

    assert_eq!((pic.width, pic.height), (21, 13));
    assert_eq!(pic.pixels.len(), reference.len());

    let worst = pic
        .pixels
        .iter()
        .zip(reference)
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap();
    assert!(worst <= TOLERANCE, "largest difference {worst}");
}

macro_rules! reference {
    ($name:ident, $file:literal) => {
        #[test]
        fn $name() {
            check(
                include_bytes!(concat!("../../tests/data/", $file, ".jpg")),
                include_bytes!(concat!("../../tests/data/", $file, ".rgb")),
            );
        }
    };
}

reference!(matches_444, "jpeg444");
reference!(matches_422, "jpeg422");
reference!(matches_420, "jpeg420");
reference!(matches_440, "jpeg440");
reference!(matches_411, "jpeg411");
reference!(matches_gray, "jpeggray");
reference!(matches_restarts, "jpegrst");

#[test]
fn sof1_decodes_like_sof0() {
    let mut jpeg = include_bytes!("../../tests/data/jpeg444.jpg").to_vec();
    let at = jpeg
        .windows(2)
        .position(|w| w == [MARKER_PREFIX, SOF0])
        .unwrap();
    jpeg[at + 1] = SOF1;

    check(&jpeg, include_bytes!("../../tests/data/jpeg444.rgb"));
}

#[test]
fn progressive_is_refused() {
    let err = decode_jpeg(include_bytes!("../../tests/data/jpegprog.jpg")).unwrap_err();

    assert!(err.contains("progressive"), "{err}");
}

#[test]
fn cmyk_is_refused() {
    let err = decode_jpeg(include_bytes!("../../tests/data/jpegcmyk.jpg")).unwrap_err();

    assert!(err.contains("CMYK"), "{err}");
}

#[test]
fn not_a_jpeg_is_refused() {
    assert!(decode_jpeg(b"\x89PNG").is_err());
    assert!(decode_jpeg(&[]).is_err());
}

#[test]
fn huge_frame_is_refused_before_allocating() {
    let mut jpeg = include_bytes!("../../tests/data/jpeg444.jpg").to_vec();
    let at = jpeg
        .windows(2)
        .position(|w| w == [MARKER_PREFIX, SOF0])
        .unwrap();
    // 65535 x 65535: 12 GB of RGB.
    jpeg[at + 5..at + 9].copy_from_slice(&[0xFF; 4]);

    let err = decode_jpeg(&jpeg).unwrap_err();

    assert!(err.contains("too large"), "{err}");
}

/// xorshift: a fixed sequence, so a failure can be repeated.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;

    *state
}

const FILES: [&[u8]; 6] = [
    include_bytes!("../../tests/data/jpeg444.jpg"),
    include_bytes!("../../tests/data/jpeg420.jpg"),
    include_bytes!("../../tests/data/jpeg411.jpg"),
    include_bytes!("../../tests/data/jpeggray.jpg"),
    include_bytes!("../../tests/data/jpegrst.jpg"),
    include_bytes!("../../tests/data/jpegprog.jpg"),
];

#[test]
fn truncated_files_do_not_panic() {
    for file in FILES {
        for len in 0..file.len() {
            let _ = decode_jpeg(&file[..len]);
        }
    }
}

#[test]
fn damaged_files_do_not_panic() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;

    for file in FILES {
        for _ in 0..3000 {
            let mut damaged = file.to_vec();
            for _ in 0..=next(&mut state) % 4 {
                let at = next(&mut state) as usize % damaged.len();
                damaged[at] = next(&mut state) as u8;
            }

            let _ = decode_jpeg(&damaged);
        }
    }
}
