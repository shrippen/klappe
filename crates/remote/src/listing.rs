//! Reads a PROPFIND answer (RFC 4918, 207 Multi-Status) into folder entries.
//!
//! ```text
//! <d:multistatus xmlns:d="DAV:">
//!   <d:response><d:href>/dav/Film/</d:href>…<d:resourcetype><d:collection/>…   the folder itself, skipped
//!   <d:response><d:href>/dav/Film/a%20b.yaml</d:href>…<d:resourcetype/>…      Entry "a b.yaml", File
//! ```

use percent_encoding::percent_decode_str;
use quick_xml::events::Event;
use quick_xml::name::{Namespace, ResolveResult};
use quick_xml::NsReader;

use crate::{is_plain_name, RemoteError};

const DAV: Namespace<'static> = Namespace("DAV:");

/// One file or folder inside a listed folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The plain name, decoded (`a b.yaml`).
    pub name: String,
    pub kind: EntryKind,
    /// The ETag as the server sent it, quotes kept; empty if it sent none.
    pub etag: String,
    /// The size in bytes; `None` for a folder or if the server sent none.
    pub size: Option<u64>,
    /// The raw HTTP date of the last change (`Tue, 15 Nov 1994 08:12:31 GMT`); empty if missing.
    pub modified: String,
}

/// A folder's listing: its entries, and the names left out because they are not plain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Listing {
    pub entries: Vec<Entry>,
    /// Decoded names the server listed but that are not plain (`a: b.txt`, `CON`, `..`).
    pub left_out: Vec<String>,
}

/// What one response of a listing names.
enum Listed {
    /// The listed folder itself.
    Own,
    Entry(Entry),
    /// A name that is not plain, decoded.
    LeftOut(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Folder,
}

/// The text properties of a response that are read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Href,
    Etag,
    Length,
    Modified,
}

/// What one `<d:response>` said so far.
#[derive(Default)]
struct Response {
    href: String,
    etag: String,
    length: String,
    modified: String,
    /// The property whose text is being read, with the text so far (still escaped).
    field: Option<Field>,
    text: String,
    folder: bool,
}

/// The entries of the answer for the folder at `url`, which itself is left out.
pub(crate) fn parse(xml: &[u8], url: &str) -> Result<Listing, RemoteError> {
    let text = std::str::from_utf8(xml).map_err(|e| RemoteError::Answer(e.to_string()))?;
    let mut reader = NsReader::from_str(text);
    let mut walk = Walk {
        own: path_of(url),
        listing: Listing::default(),
        current: Response::default(),
    };

    loop {
        let (ns, event) = reader
            .read_resolved_event()
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        if matches!(event, Event::Eof) {
            return Ok(walk.listing);
        }
        let dav = matches!(ns, ResolveResult::Bound(n) if n == DAV);
        walk.step(dav, event)?;
    }
}

/// The state while reading the answer, one event after the other.
struct Walk {
    own: String,
    listing: Listing,
    current: Response,
}

impl Walk {
    fn step(&mut self, dav: bool, event: Event<'_>) -> Result<(), RemoteError> {
        match event {
            Event::Start(e) if dav => self.open(e.local_name().as_ref()),
            Event::Empty(e) if dav => {
                // No text follows: an empty `<d:getetag/>` is an empty value.
                self.open(e.local_name().as_ref());
                return self.close_field(e.local_name().as_ref());
            }
            Event::End(e) if dav => return self.close(e.local_name().as_ref()),
            Event::Text(t) if self.current.field.is_some() => {
                self.current.text.push_str(&t.xml10_content());
            }
            Event::GeneralRef(r) if self.current.field.is_some() => {
                // `&amp;` arrives apart from the text; it is unescaped with the whole value.
                self.current.text.push_str(&format!("&{};", r.into_inner()));
            }
            _ => {}
        }
        Ok(())
    }

    fn open(&mut self, name: &str) {
        match name {
            "response" => self.current = Response::default(),
            "collection" => self.current.folder = true,
            _ => {
                self.current.field = match name {
                    "href" => Some(Field::Href),
                    "getetag" => Some(Field::Etag),
                    "getcontentlength" => Some(Field::Length),
                    "getlastmodified" => Some(Field::Modified),
                    _ => return,
                };
                self.current.text.clear();
            }
        }
    }

    fn close(&mut self, name: &str) -> Result<(), RemoteError> {
        if name != "response" {
            return self.close_field(name);
        }

        let done = std::mem::take(&mut self.current);
        match entry(&done, &self.own)? {
            Listed::Own => {}
            Listed::Entry(entry) => self.listing.entries.push(entry),
            Listed::LeftOut(name) => self.listing.left_out.push(name),
        }
        Ok(())
    }

    /// Keeps the text read for the property that ends here.
    fn close_field(&mut self, name: &str) -> Result<(), RemoteError> {
        let current = &mut self.current;
        let Some(field) = current.field.take() else {
            return Ok(());
        };
        if !matches!(
            (field, name),
            (Field::Href, "href")
                | (Field::Etag, "getetag")
                | (Field::Length, "getcontentlength")
                | (Field::Modified, "getlastmodified")
        ) {
            return Ok(());
        }

        let text = quick_xml::escape::unescape(&current.text)
            .map_err(|e| RemoteError::Answer(e.to_string()))?
            .trim()
            .to_string();
        match field {
            Field::Href => current.href = text,
            Field::Etag => current.etag = text,
            Field::Length => current.length = text,
            Field::Modified => current.modified = text,
        }
        Ok(())
    }
}

/// What one response names. A name that is not plain (`..`, a separator, a control
/// character, one Windows reserves: `a:b`, `CON`) could leave the folder or not be written on
/// every system: it is left out, named in `Listing::left_out`, and one such file never stops
/// the listing of the others.
fn entry(response: &Response, own: &str) -> Result<Listed, RemoteError> {
    let href = &response.href;
    if path_of(href) == own {
        return Ok(Listed::Own);
    }

    // The last segment before decoding, so `%2F` stays inside one name.
    let raw = raw_path(href).trim_end_matches('/');
    let name = percent_decode_str(raw.rsplit('/').next().unwrap_or(""))
        .decode_utf8()
        .map_err(|e| RemoteError::Answer(format!("name not UTF-8 in {href:?}: {e}")))?
        .to_string();
    if name.is_empty() {
        return Err(RemoteError::Answer(format!("href without name: {href:?}")));
    }
    if !is_plain_name(&name) {
        return Ok(Listed::LeftOut(name));
    }

    let kind = match response.folder {
        true => EntryKind::Folder,
        false => EntryKind::File,
    };
    Ok(Listed::Entry(Entry {
        name,
        kind,
        etag: response.etag.clone(),
        size: response.length.parse().ok(),
        modified: response.modified.clone(),
    }))
}

/// The still encoded path of a URL or an absolute path.
fn raw_path(href: &str) -> &str {
    match href.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |i| &rest[i..]),
        None => href,
    }
}

/// The decoded path of a URL or an absolute path, without a trailing `/`:
/// `https://h/dav/Film%201/` and `/dav/Film%201` both give `/dav/Film 1`.
fn path_of(href: &str) -> String {
    let decoded = percent_decode_str(raw_path(href)).decode_utf8_lossy();
    decoded.trim_end_matches('/').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "https://h.example/dav/files/anna/Film%201/";

    #[test]
    fn lists_files_and_folders_without_itself() {
        let xml = br#"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:">
  <d:response><d:href>/dav/files/anna/Film%201/</d:href>
    <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat>
  </d:response>
  <d:response><d:href>/dav/files/anna/Film%201/a%20b.yaml</d:href>
    <d:propstat><d:prop><d:resourcetype/></d:prop></d:propstat>
  </d:response>
  <d:response><d:href>https://h.example/dav/files/anna/Film%201/unterwegs/</d:href>
    <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat>
  </d:response>
</d:multistatus>"#;

        let entries = parse(xml, URL).unwrap().entries;

        assert_eq!(
            entries,
            vec![
                Entry {
                    name: "a b.yaml".into(),
                    kind: EntryKind::File,
                    etag: String::new(),
                    size: None,
                    modified: String::new(),
                },
                Entry {
                    name: "unterwegs".into(),
                    kind: EntryKind::Folder,
                    etag: String::new(),
                    size: None,
                    modified: String::new(),
                },
            ]
        );
    }

    #[test]
    fn reads_other_prefixes_and_entities() {
        // Same namespace under another prefix; `&amp;` inside the href.
        let xml = br#"<D:multistatus xmlns:D="DAV:">
  <D:response><D:href>/dav/files/anna/Film%201/</D:href></D:response>
  <D:response><D:href>/dav/files/anna/Film%201/R&amp;D.yaml</D:href>
    <D:propstat><D:prop><D:resourcetype/></D:prop></D:propstat></D:response>
</D:multistatus>"#;

        let entries = parse(xml, URL).unwrap().entries;

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "R&D.yaml");
    }

    #[test]
    fn ignores_collection_of_another_namespace() {
        let xml = br#"<d:multistatus xmlns:d="DAV:" xmlns:x="urn:x">
  <d:response><d:href>/dav/files/anna/Film%201/x.yaml</d:href>
    <d:propstat><d:prop><d:resourcetype><x:collection/></d:resourcetype></d:prop></d:propstat>
  </d:response>
</d:multistatus>"#;

        let entries = parse(xml, URL).unwrap().entries;

        assert_eq!(entries[0].kind, EntryKind::File);
    }

    #[test]
    fn refuses_broken_xml() {
        let mismatched = parse(b"<d:a xmlns:d=\"DAV:\"></d:b>", URL);
        let not_utf8 = parse(b"\xff\xfe", URL);

        assert!(matches!(mismatched, Err(RemoteError::Answer(_))));
        assert!(matches!(not_utf8, Err(RemoteError::Answer(_))));
    }
}
