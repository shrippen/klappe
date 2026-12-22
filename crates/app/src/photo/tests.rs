use super::*;

const SOI: [u8; 2] = [0xFF, 0xD8];
const APP1: u8 = 0xE1;
/// Start of frame, baseline and progressive.
const SOF: [u8; 2] = [0xC0, 0xC2];
/// "Turn 90 degrees clockwise to show".
const TURNED_RIGHT: u16 = 6;
const GPS_MARK: &[u8] = b"GPSMARKE";

/// The marker segments of a JPEG before its pixels: `(marker, payload)`.
fn segments(jpeg: &[u8]) -> Vec<(u8, &[u8])> {
    let mut at = SOI.len();
    let mut found = Vec::new();
    while at + 4 <= jpeg.len() && jpeg[at] == 0xFF && jpeg[at + 1] != 0xDA {
        let len = usize::from(u16::from_be_bytes([jpeg[at + 2], jpeg[at + 3]]));
        found.push((jpeg[at + 1], &jpeg[at + 4..at + 2 + len]));
        at += 2 + len;
    }

    found
}

fn size_of(jpeg: &[u8]) -> (u16, u16) {
    let (_, frame) = segments(jpeg)
        .into_iter()
        .find(|(marker, _)| SOF.contains(marker))
        .unwrap();
    let word = |at: usize| u16::from_be_bytes([frame[at], frame[at + 1]]);

    (word(3), word(1))
}

/// An EXIF segment with an orientation and a GPS directory, whose latitude reference is
/// `GPS_MARK`: big-endian TIFF, the offsets counted from its start.
fn exif(orientation: u16) -> Vec<u8> {
    let mut tiff = b"MM\x00\x2A\x00\x00\x00\x08".to_vec();
    let entry = |tiff: &mut Vec<u8>, tag: u16, kind: u16, count: u32, value: [u8; 4]| {
        tiff.extend(tag.to_be_bytes());
        tiff.extend(kind.to_be_bytes());
        tiff.extend(count.to_be_bytes());
        tiff.extend(value);
    };
    let [high, low] = orientation.to_be_bytes();
    // IFD0 at 8: two entries, then no further one; it ends at 8 + 2 + 2 * 12 + 4 = 38.
    tiff.extend(2_u16.to_be_bytes());
    entry(&mut tiff, 0x0112, 3, 1, [high, low, 0, 0]);
    entry(&mut tiff, 0x8825, 4, 1, 38_u32.to_be_bytes());
    tiff.extend(0_u32.to_be_bytes());
    // The GPS IFD at 38: one ASCII entry, its text after it at 38 + 2 + 12 + 4 = 56.
    tiff.extend(1_u16.to_be_bytes());
    entry(&mut tiff, 0x0001, 2, 8, 56_u32.to_be_bytes());
    tiff.extend(0_u32.to_be_bytes());
    tiff.extend(GPS_MARK);

    let mut payload = b"Exif\0\0".to_vec();
    payload.extend(tiff);
    let mut segment = vec![0xFF, APP1];
    segment.extend(u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
    segment.extend(payload);

    segment
}

/// A generated picture of `width` x `height`, as PPM, which Qt reads.
fn ppm(width: usize, height: usize) -> Vec<u8> {
    let mut bytes = format!("P6\n{width} {height}\n255\n").into_bytes();
    bytes.extend((0..width * height).flat_map(|i| [(i % 251) as u8, 80, 160]));

    bytes
}

#[test]
fn a_photo_is_upright_small_and_without_metadata() {
    let dir = std::env::temp_dir().join(format!("klappe-photo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, bytes: &[u8]| {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    };

    let large = shrink(&write("gross.ppm", &ppm(2400, 1200))).unwrap();
    assert_eq!(size_of(&large), (2000, 1000));

    // The source: a clean JPEG of 40 x 20 with the EXIF segment spliced in.
    let plain = shrink(&write("klein.ppm", &ppm(40, 20))).unwrap();
    let mut tagged = SOI.to_vec();
    tagged.extend(exif(TURNED_RIGHT));
    tagged.extend(&plain[SOI.len()..]);
    assert!(tagged.windows(GPS_MARK.len()).any(|w| w == GPS_MARK));

    let kept = shrink(&write("gps.jpg", &tagged)).unwrap();

    assert_eq!(size_of(&kept), (20, 40), "turned as the metadata said");
    assert!(!kept.windows(GPS_MARK.len()).any(|w| w == GPS_MARK));
    assert!(segments(&kept).iter().all(|(marker, _)| *marker != APP1));

    assert_eq!(shrink(&write("kaputt.jpg", b"no picture")), None);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A grey JPEG of `width` by `height` without content: each block is two bits, "no change" and
/// "end of block", so the file stays small.
fn grey_jpeg(width: u16, height: u16) -> Vec<u8> {
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xDB, 0, 67, 0];
    jpeg.extend([1; 64]);
    jpeg.extend([0xFF, 0xC0, 0, 11, 8]);
    jpeg.extend(height.to_be_bytes());
    jpeg.extend(width.to_be_bytes());
    jpeg.extend([1, 1, 0x11, 0]);
    // One code of one bit in each table: it stands for 0.
    for table in [0x00, 0x10] {
        jpeg.extend([0xFF, 0xC4, 0, 20, table, 1]);
        jpeg.extend([0; 16]);
    }
    jpeg.extend([0xFF, 0xDA, 0, 8, 1, 1, 0, 0, 63, 0]);
    let blocks = usize::from(width).div_ceil(8) * usize::from(height).div_ceil(8);
    jpeg.extend(vec![0; blocks.div_ceil(4)]);
    jpeg.extend([0xFF, 0xD9]);

    jpeg
}

/// 108 megapixels, as some phones take them: more than Qt reads whole.
#[test]
fn a_very_large_photo_is_read() {
    let file = std::env::temp_dir().join(format!("klappe-large-{}.jpg", std::process::id()));
    std::fs::write(&file, grey_jpeg(12_000, 9_000)).unwrap();

    let kept = shrink(&file);
    std::fs::remove_file(&file).unwrap();

    assert_eq!(size_of(&kept.unwrap()), (2000, 1500));
}
