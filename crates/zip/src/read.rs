//! Reading one entry of a ZIP archive.
//!
//! The central directory is the truth: a local header may say 0 for the sizes (flag bit 3),
//! so names, sizes, CRC and offsets come from the directory and the local header only gives
//! where the data starts.
//!
//! ```text
//! ... [local header + name + extra + data] ... [central entries] [end record]
//!      ▲                                        │
//!      └──────────── offset ────────────────────┘
//! ```

use std::fmt;

use crate::inflate::OVER_LIMIT;

use super::{
    crc32, CENTRAL_SIGNATURE, END_RECORD, END_SIGNATURE, LOCAL_HEADER, LOCAL_SIGNATURE,
    METHOD_STORED,
};

const METHOD_DEFLATE: u16 = 8;
/// Largest entry read, as unpacked: a bigger one is no screenplay, and a small file can
/// unpack to gigabytes.
const MAX_ENTRY_BYTES: usize = 64 * 1024 * 1024;
/// Bytes of a central directory entry before the name.
const CENTRAL_HEADER: usize = 46;
/// The end record is followed by a comment of at most this many bytes.
const MAX_COMMENT: usize = u16::MAX as usize;
/// Flag bit 0: the entry is encrypted. Bit 6: strong encryption.
const FLAG_ENCRYPTED: u16 = 1 | (1 << 6);

// Where the fields stand: in the end record, a central directory entry and a local header.
const END_ENTRIES: usize = 10;
const END_DIRECTORY_AT: usize = 16;
const END_COMMENT_LEN: usize = 20;
const CENTRAL_FLAGS: usize = 8;
const CENTRAL_METHOD: usize = 10;
const CENTRAL_CRC: usize = 16;
const CENTRAL_PACKED: usize = 20;
const CENTRAL_SIZE: usize = 24;
const CENTRAL_NAME_LEN: usize = 28;
const CENTRAL_EXTRA_LEN: usize = 30;
const CENTRAL_COMMENT_LEN: usize = 32;
const CENTRAL_OFFSET: usize = 42;
const LOCAL_NAME_LEN: usize = 26;
const LOCAL_EXTRA_LEN: usize = 28;

/// A field too small for the real value says it is in the ZIP64 extra field.
const ZIP64_U16: u16 = u16::MAX;
const ZIP64_U32: u32 = u32::MAX;
/// Signature of the ZIP64 end locator, which stands right before the end record.
const ZIP64_LOCATOR: u32 = 0x0706_4B50;
/// Bytes of the ZIP64 end locator.
const ZIP64_LOCATOR_BYTES: usize = 20;

/// Why an entry could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZipError {
    /// No end record, or a header that points outside the file or has the wrong signature.
    Broken,
    /// The file ends inside the entry's data.
    Truncated,
    /// No entry of this name.
    Missing,
    Encrypted,
    Zip64,
    /// A method other than stored and deflate.
    Method(u16),
    /// The entry is bigger than the limit when unpacked.
    TooBig,
    /// The data does not inflate, or not to the size the directory says.
    Inflate,
    /// The data's CRC-32 is not the directory's.
    Crc,
}

impl fmt::Display for ZipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZipError::Broken => f.write_str("not a ZIP archive or a broken one"),
            ZipError::Truncated => f.write_str("the ZIP archive ends too early"),
            ZipError::Missing => f.write_str("the file is not in the ZIP archive"),
            ZipError::Encrypted => f.write_str("the ZIP archive is encrypted"),
            ZipError::Zip64 => f.write_str("ZIP64 archives are not read"),
            ZipError::Method(m) => write!(f, "ZIP compression method {m} is not read"),
            ZipError::TooBig => f.write_str("the file in the ZIP archive is too big"),
            ZipError::Inflate => f.write_str("the file in the ZIP archive does not unpack"),
            ZipError::Crc => f.write_str("the file in the ZIP archive is damaged (CRC-32)"),
        }
    }
}

impl std::error::Error for ZipError {}

/// What the central directory says of one entry.
struct Listed {
    name: Vec<u8>,
    flags: u16,
    method: u16,
    crc: u32,
    packed: u32,
    size: u32,
    offset: u32,
}

/// The unpacked bytes of the entry `name` of the archive `bytes`: stored or deflated, with
/// its CRC-32 checked. Refused: encrypted entries, ZIP64, an entry over 64 MiB unpacked.
pub fn entry(bytes: &[u8], name: &str) -> Result<Vec<u8>, ZipError> {
    let listed = find(bytes, name.as_bytes())?;
    if listed.flags & FLAG_ENCRYPTED != 0 {
        return Err(ZipError::Encrypted);
    }
    if listed.size == ZIP64_U32 || listed.packed == ZIP64_U32 || listed.offset == ZIP64_U32 {
        return Err(ZipError::Zip64);
    }

    let size = listed.size as usize;
    if size > MAX_ENTRY_BYTES {
        return Err(ZipError::TooBig);
    }

    let packed = data_of(bytes, &listed)?;
    let data = match listed.method {
        METHOD_STORED if packed.len() == size => packed.to_vec(),
        METHOD_STORED => return Err(ZipError::Broken),
        METHOD_DEFLATE => inflate(packed, size)?,
        other => return Err(ZipError::Method(other)),
    };
    if crc32(&data) != listed.crc {
        return Err(ZipError::Crc);
    }

    Ok(data)
}

/// Inflates to exactly `size` bytes; a stream that unpacks to more is a bomb, to less is broken.
fn inflate(packed: &[u8], size: usize) -> Result<Vec<u8>, ZipError> {
    let data = crate::inflate::raw(packed, size).map_err(|why| match why == OVER_LIMIT {
        true => ZipError::TooBig,
        false => ZipError::Inflate,
    })?;
    if data.len() != size {
        return Err(ZipError::Inflate);
    }

    Ok(data)
}

/// The packed bytes of the entry, found through its local header.
fn data_of<'a>(bytes: &'a [u8], listed: &Listed) -> Result<&'a [u8], ZipError> {
    let at = listed.offset as usize;
    let head = bytes
        .get(at..at.saturating_add(LOCAL_HEADER))
        .ok_or(ZipError::Truncated)?;
    if u32_at(head, 0) != Some(LOCAL_SIGNATURE) {
        return Err(ZipError::Broken);
    }

    // The local header's name and extra field may differ from the directory's.
    let name_len = usize::from(u16_at(head, LOCAL_NAME_LEN).ok_or(ZipError::Broken)?);
    let extra_len = usize::from(u16_at(head, LOCAL_EXTRA_LEN).ok_or(ZipError::Broken)?);
    let start = at + LOCAL_HEADER + name_len + extra_len;
    let end = start
        .checked_add(listed.packed as usize)
        .ok_or(ZipError::Broken)?;

    bytes.get(start..end).ok_or(ZipError::Truncated)
}

/// The directory entry named `name`; the first one if the name stands twice.
fn find(bytes: &[u8], name: &[u8]) -> Result<Listed, ZipError> {
    let end = end_record(bytes)?;
    let count = u16_at(bytes, end + END_ENTRIES).ok_or(ZipError::Broken)?;
    let at = u32_at(bytes, end + END_DIRECTORY_AT).ok_or(ZipError::Broken)?;
    if count == ZIP64_U16 || at == ZIP64_U32 {
        return Err(ZipError::Zip64);
    }

    let mut pos = at as usize;
    for _ in 0..count {
        let (listed, next) = read_listed(bytes, pos)?;
        if listed.name == name {
            return Ok(listed);
        }
        pos = next;
    }

    Err(ZipError::Missing)
}

/// Where the end record starts: the last signature that has room for its fixed bytes and a
/// comment that ends with the file.
fn end_record(bytes: &[u8]) -> Result<usize, ZipError> {
    let last = bytes
        .len()
        .checked_sub(END_RECORD)
        .ok_or(ZipError::Broken)?;
    let first = last.saturating_sub(MAX_COMMENT);

    for at in (first..=last).rev() {
        if u32_at(bytes, at) != Some(END_SIGNATURE) {
            continue;
        }
        let comment = usize::from(u16_at(bytes, at + END_COMMENT_LEN).ok_or(ZipError::Broken)?);
        if at + END_RECORD + comment > bytes.len() {
            continue;
        }
        if at >= ZIP64_LOCATOR_BYTES
            && u32_at(bytes, at - ZIP64_LOCATOR_BYTES) == Some(ZIP64_LOCATOR)
        {
            return Err(ZipError::Zip64);
        }

        return Ok(at);
    }

    Err(ZipError::Broken)
}

/// The central entry at `pos` and where the next one starts.
fn read_listed(bytes: &[u8], pos: usize) -> Result<(Listed, usize), ZipError> {
    let head = bytes
        .get(pos..pos.saturating_add(CENTRAL_HEADER))
        .ok_or(ZipError::Broken)?;
    if u32_at(head, 0) != Some(CENTRAL_SIGNATURE) {
        return Err(ZipError::Broken);
    }

    let field16 = |at| u16_at(head, at).ok_or(ZipError::Broken);
    let field32 = |at| u32_at(head, at).ok_or(ZipError::Broken);
    let name_len = usize::from(field16(CENTRAL_NAME_LEN)?);
    let extra_len = usize::from(field16(CENTRAL_EXTRA_LEN)?);
    let comment_len = usize::from(field16(CENTRAL_COMMENT_LEN)?);
    let name_at = pos + CENTRAL_HEADER;
    let name = bytes
        .get(name_at..name_at.saturating_add(name_len))
        .ok_or(ZipError::Broken)?;

    let listed = Listed {
        name: name.to_vec(),
        flags: field16(CENTRAL_FLAGS)?,
        method: field16(CENTRAL_METHOD)?,
        crc: field32(CENTRAL_CRC)?,
        packed: field32(CENTRAL_PACKED)?,
        size: field32(CENTRAL_SIZE)?,
        offset: field32(CENTRAL_OFFSET)?,
    };

    Ok((
        listed,
        name_at.saturating_add(name_len + extra_len + comment_len),
    ))
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let raw = bytes.get(at..at.checked_add(2)?)?;

    Some(u16::from_le_bytes([raw[0], raw[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let raw = bytes.get(at..at.checked_add(4)?)?;

    Some(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
}

#[cfg(test)]
mod tests;
