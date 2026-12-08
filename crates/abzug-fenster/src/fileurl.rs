//! The `file://` URL a folder dialog hands over, as a path.

use std::path::PathBuf;

const FILE_URL: &str = "file://";

/// `url` as a path; a plain path stays as it is. `%20` and the like are decoded.
pub(crate) fn to_path(url: &str) -> PathBuf {
    let Some(rest) = url.strip_prefix(FILE_URL) else {
        return PathBuf::from(url);
    };

    let raw = rest.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let escaped = (raw[i] == b'%')
            .then(|| raw.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                bytes.push(byte);
                i += 3;
            }
            None => {
                bytes.push(raw[i]);
                i += 1;
            }
        }
    }

    let path = String::from_utf8_lossy(&bytes).into_owned();
    // `file:///C:/x`: no slash before a drive letter.
    match path.as_bytes() {
        [b'/', drive, b':', ..] if drive.is_ascii_alphabetic() => PathBuf::from(&path[1..]),
        _ => PathBuf::from(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_url_becomes_a_path() {
        assert_eq!(
            to_path("file:///run/media/a%20b/Karte%C3%A4"),
            PathBuf::from("/run/media/a b/Karteä")
        );
        assert_eq!(to_path("file:///C:/Karte"), PathBuf::from("C:/Karte"));
    }

    #[test]
    fn a_broken_escape_stays_and_hex_takes_both_cases() {
        assert_eq!(to_path("file:///a%"), PathBuf::from("/a%"));
        assert_eq!(to_path("file:///a%zz"), PathBuf::from("/a%zz"));
        assert_eq!(
            to_path("file:///a%c3%a4%C3%A4"),
            PathBuf::from("/a\u{e4}\u{e4}")
        );
        assert_eq!(to_path("file:///a%FF"), PathBuf::from("/a\u{fffd}"));
    }

    #[test]
    fn a_plain_path_stays() {
        assert_eq!(to_path("/mnt/ssd"), PathBuf::from("/mnt/ssd"));
    }
}
