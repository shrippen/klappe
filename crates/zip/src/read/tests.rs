use super::*;
use crate::Zip;

/// `text.txt` (a line of umlauts, 40 times, deflated) and `leer.txt` (empty, stored), made
/// with Python: `zipfile.ZipFile(..., ZIP_DEFLATED)`.
const DEFLATED: &[u8] = include_bytes!("../../../../testdata/deflate.zip");
const LINE: &str = "Zeile eins mit Umlauten: äöü ß.\n";
const CENTRAL_FLAGS: usize = 8;
const CENTRAL_METHOD: usize = 10;
const CENTRAL_CRC: usize = 16;
const CENTRAL_SIZE: usize = 24;
const CENTRAL_OFFSET: usize = 42;

fn stored() -> Vec<u8> {
    let mut zip = Zip::default();
    zip.add("a.txt", b"first").unwrap();
    zip.add("dir/b.txt", "zwei äöü".as_bytes()).unwrap();

    zip.finish().unwrap()
}

/// `bytes` with `value` written at `field` of the first central directory entry.
fn patched(bytes: &[u8], field: usize, value: &[u8]) -> Vec<u8> {
    let signature = CENTRAL_SIGNATURE.to_le_bytes();
    let at = bytes.windows(4).position(|w| w == signature).unwrap();
    let mut out = bytes.to_vec();
    out[at + field..at + field + value.len()].copy_from_slice(value);

    out
}

#[test]
fn stored_entries_come_back_by_name() {
    let bytes = stored();

    assert_eq!(entry(&bytes, "a.txt").unwrap(), b"first");
    assert_eq!(entry(&bytes, "dir/b.txt").unwrap(), "zwei äöü".as_bytes());
}

#[test]
fn a_deflated_entry_is_unpacked() {
    let text = entry(DEFLATED, "text.txt").unwrap();

    assert_eq!(String::from_utf8(text).unwrap(), LINE.repeat(40));
    assert_eq!(entry(DEFLATED, "leer.txt").unwrap(), b"");
}

#[test]
fn sizes_of_zero_in_the_local_header_are_no_problem() {
    // Flag bit 3: the writer left crc and sizes in the local header at 0.
    let mut bytes = DEFLATED.to_vec();
    bytes[14..26].fill(0);

    assert!(entry(&bytes, "text.txt").is_ok());
}

#[test]
fn a_missing_entry_is_named_so() {
    assert_eq!(entry(&stored(), "c.txt"), Err(ZipError::Missing));
}

#[test]
fn a_wrong_crc_is_refused() {
    let bytes = patched(&stored(), CENTRAL_CRC, &[1, 2, 3, 4]);

    assert_eq!(entry(&bytes, "a.txt"), Err(ZipError::Crc));
}

#[test]
fn an_entry_over_the_limit_is_refused_before_unpacking() {
    let size = (MAX_ENTRY_BYTES as u32 + 1).to_le_bytes();
    let bytes = patched(DEFLATED, CENTRAL_SIZE, &size);

    assert_eq!(entry(&bytes, "text.txt"), Err(ZipError::TooBig));
}

#[test]
fn a_stream_that_unpacks_to_more_than_it_says_is_refused() {
    let bytes = patched(DEFLATED, CENTRAL_SIZE, &10_u32.to_le_bytes());

    assert_eq!(entry(&bytes, "text.txt"), Err(ZipError::TooBig));
}

#[test]
fn a_stream_that_unpacks_to_less_than_it_says_is_refused() {
    let bytes = patched(DEFLATED, CENTRAL_SIZE, &100_000_u32.to_le_bytes());

    assert_eq!(entry(&bytes, "text.txt"), Err(ZipError::Inflate));
}

#[test]
fn a_cut_off_file_has_no_end_record() {
    let bytes = stored();

    for len in [0, 1, 21, 40, bytes.len() - 1] {
        assert_eq!(
            entry(&bytes[..len], "a.txt"),
            Err(ZipError::Broken),
            "{len}"
        );
    }
}

#[test]
fn data_beyond_the_end_of_the_file_is_truncated() {
    let at = (stored().len() as u32).to_le_bytes();
    let bytes = patched(&stored(), CENTRAL_OFFSET, &at);

    assert_eq!(entry(&bytes, "a.txt"), Err(ZipError::Truncated));
}

#[test]
fn an_encrypted_entry_is_refused() {
    let bytes = patched(&stored(), CENTRAL_FLAGS, &[1, 0]);

    assert_eq!(entry(&bytes, "a.txt"), Err(ZipError::Encrypted));
}

#[test]
fn zip64_is_refused() {
    let bytes = patched(&stored(), CENTRAL_SIZE, &u32::MAX.to_le_bytes());

    assert_eq!(entry(&bytes, "a.txt"), Err(ZipError::Zip64));
}

#[test]
fn a_method_that_is_not_read_is_named() {
    let bytes = patched(&stored(), CENTRAL_METHOD, &[12, 0]);

    assert_eq!(entry(&bytes, "a.txt"), Err(ZipError::Method(12)));
}

#[test]
fn a_broken_directory_is_refused() {
    let mut bytes = stored();
    let signature = CENTRAL_SIGNATURE.to_le_bytes();
    let at = bytes.windows(4).position(|w| w == signature).unwrap();
    bytes[at] ^= 0xFF;

    assert_eq!(entry(&bytes, "a.txt"), Err(ZipError::Broken));
}

#[test]
fn garbage_never_panics() {
    let mut noise = Vec::new();
    let mut state = 0x1234_5678_u32;
    for _ in 0..4096 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        noise.push((state >> 24) as u8);
    }

    assert!(entry(&noise, "a.txt").is_err());
    // Every cut of a real archive, and every single flipped byte of its directory.
    for len in 0..DEFLATED.len() {
        let _ = entry(&DEFLATED[..len], "text.txt");
    }
    for at in 0..DEFLATED.len() {
        let mut bytes = DEFLATED.to_vec();
        bytes[at] ^= 0xFF;
        let _ = entry(&bytes, "text.txt");
    }
}
