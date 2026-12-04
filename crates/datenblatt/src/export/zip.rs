//! A ZIP archive with stored (uncompressed) entries.
//! Adapted from klappe's `crates/export/src/zip.rs` (same owner, MIT).
//!
//! ```text
//! [local header + name + data] ... [central directory] [end record]
//! ```

use crate::error::VfxError;

const LOCAL_SIGNATURE: u32 = 0x0403_4B50;
const CENTRAL_SIGNATURE: u32 = 0x0201_4B50;
const END_SIGNATURE: u32 = 0x0605_4B50;
/// Version 2.0, the least that knows UTF-8 names.
const VERSION: u16 = 20;
/// Bit 11: names are UTF-8.
const FLAG_UTF8: u16 = 1 << 11;
const METHOD_STORED: u16 = 0;
/// 1980-01-01 00:00: the format's earliest date, so the file is the same every time.
const DOS_TIME: u16 = 0;
const DOS_DATE: u16 = 0x0021;
/// Bytes of a local header before the name.
const LOCAL_HEADER: usize = 30;
/// Bytes of the end record.
const END_RECORD: usize = 22;
/// What the format's plain fields hold: 16 bits of entries, 32 bits of bytes.
const MAX_ENTRIES: u64 = u16::MAX as u64;
const MAX_BYTES: u64 = u32::MAX as u64;
/// CRC-32 (IEEE) reflected polynomial.
const CRC_POLY: u32 = 0xEDB8_8320;

/// Entries in the order they are added; `finish` writes the archive.
#[derive(Default)]
pub(super) struct Zip {
    out: Vec<u8>,
    central: Vec<u8>,
    entries: u16,
}

impl Zip {
    /// Refused (`ZipTooBig`) when the file, its offset, its name or the entry count passes
    /// what the format's plain fields hold; the archive stays as it was.
    pub(super) fn add(&mut self, name: &str, data: &[u8]) -> Result<(), VfxError> {
        let crc = crc32(data);
        let offset = to_u32(self.out.len())?;
        let size = to_u32(data.len())?;
        let name = name.as_bytes();
        let name_len = u16::try_from(name.len()).map_err(|_| VfxError::ZipTooBig)?;
        // The data and both headers must still end below 4 GiB.
        let end = self.out.len() + LOCAL_HEADER + name.len() + data.len();
        fits(usize::from(self.entries) + 1, end as u64)?;

        // Local header, then the data.
        put32(&mut self.out, LOCAL_SIGNATURE);
        self.out.extend(common(crc, size, name_len));
        self.out.extend_from_slice(name);
        self.out.extend_from_slice(data);

        // Central directory entry for the same file.
        put32(&mut self.central, CENTRAL_SIGNATURE);
        put16(&mut self.central, VERSION);
        self.central.extend(common(crc, size, name_len));
        self.central.extend_from_slice(&[0; 2 + 2 + 2 + 4]); // comment, disk, attributes
        put32(&mut self.central, offset);
        self.central.extend_from_slice(name);

        self.entries += 1;

        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<Vec<u8>, VfxError> {
        let directory_at = to_u32(self.out.len())?;
        let directory_size = to_u32(self.central.len())?;
        // The directory and the end record must end below 4 GiB too.
        to_u32(self.out.len() + self.central.len() + END_RECORD)?;
        self.out.append(&mut self.central);

        put32(&mut self.out, END_SIGNATURE);
        put16(&mut self.out, 0); // this disk
        put16(&mut self.out, 0); // disk of the directory
        put16(&mut self.out, self.entries);
        put16(&mut self.out, self.entries);
        put32(&mut self.out, directory_size);
        put32(&mut self.out, directory_at);
        put16(&mut self.out, 0); // comment length

        Ok(self.out)
    }
}

/// The fields a local header and a central entry share, from "version needed" to the name
/// length (the central entry's extra length and the rest follow in `add`).
fn common(crc: u32, size: u32, name_len: u16) -> Vec<u8> {
    let mut out = Vec::new();
    put16(&mut out, VERSION);
    put16(&mut out, FLAG_UTF8);
    put16(&mut out, METHOD_STORED);
    put16(&mut out, DOS_TIME);
    put16(&mut out, DOS_DATE);
    put32(&mut out, crc);
    put32(&mut out, size); // compressed
    put32(&mut out, size); // uncompressed
    put16(&mut out, name_len);
    put16(&mut out, 0); // extra length

    out
}

/// Whether `entries` files of `bytes` in all stay within the format's plain limits.
fn fits(entries: usize, bytes: u64) -> Result<(), VfxError> {
    if entries as u64 > MAX_ENTRIES || bytes > MAX_BYTES {
        return Err(VfxError::ZipTooBig);
    }

    Ok(())
}

/// A size or offset as the format's 32 bits.
fn to_u32(len: usize) -> Result<u32, VfxError> {
    u32::try_from(len).map_err(|_| VfxError::ZipTooBig)
}

fn put16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// CRC-32 of `data`, bit by bit: the archives here are a few KiB, a table is not worth it.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let lsb = crc & 1;
            crc >>= 1;
            if lsb == 1 {
                crc ^= CRC_POLY;
            }
        }
    }

    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_of_the_check_string() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn the_65536th_entry_is_refused() {
        let mut zip = Zip::default();
        for n in 0..=u16::MAX {
            let added = zip.add(&n.to_string(), &[]);
            assert_eq!(added.is_ok(), n < u16::MAX, "entry {n}");
            if added.is_err() {
                break;
            }
        }
    }

    #[test]
    fn a_size_of_4_gib_is_refused() {
        assert!(matches!(fits(1, 1 << 32), Err(VfxError::ZipTooBig)));
        assert!(fits(1, (1 << 32) - 1).is_ok());
    }
}
