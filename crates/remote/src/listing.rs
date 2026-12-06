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

use crate::RemoteError;

const DAV: Namespace<'static> = Namespace("DAV:");

/// One file or folder inside a listed folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The plain name, decoded (`a b.yaml`).
    pub name: String,
    pub kind: EntryKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Folder,
}

/// What one `<d:response>` said so far.
#[derive(Default)]
struct Response {
    href: String,
    in_href: bool,
    folder: bool,
}

/// The entries of the answer for the folder at `url`, which itself is left out.
pub(crate) fn parse(xml: &[u8], url: &str) -> Result<Vec<Entry>, RemoteError> {
    let text = std::str::from_utf8(xml).map_err(|e| RemoteError::Answer(e.to_string()))?;
    let mut reader = NsReader::from_str(text);
    let mut walk = Walk {
        own: path_of(url),
        entries: Vec::new(),
        current: Response::default(),
    };

    loop {
        let (ns, event) = reader
            .read_resolved_event()
            .map_err(|e| RemoteError::Answer(e.to_string()))?;
        if matches!(event, Event::Eof) {
            return Ok(walk.entries);
        }
        let dav = matches!(ns, ResolveResult::Bound(n) if n == DAV);
        walk.step(dav, event)?;
    }
}

/// The state while reading the answer, one event after the other.
struct Walk {
    own: String,
    entries: Vec<Entry>,
    current: Response,
}

impl Walk {
    fn step(&mut self, dav: bool, event: Event<'_>) -> Result<(), RemoteError> {
        match event {
            Event::Start(e) | Event::Empty(e) if dav => self.open(e.local_name().as_ref()),
            Event::End(e) if dav => return self.close(e.local_name().as_ref()),
            Event::Text(t) if self.current.in_href => {
                self.current.href.push_str(&t.xml10_content());
            }
            Event::GeneralRef(r) if self.current.in_href => {
                // `&amp;` arrives apart from the text; it is unescaped with the whole href.
                self.current.href.push_str(&format!("&{};", r.into_inner()));
            }
            _ => {}
        }
        Ok(())
    }

    fn open(&mut self, name: &str) {
        match name {
            "response" => self.current = Response::default(),
            "href" => self.current.in_href = true,
            "collection" => self.current.folder = true,
            _ => {}
        }
    }

    fn close(&mut self, name: &str) -> Result<(), RemoteError> {
        match name {
            "href" => self.current.in_href = false,
            "response" => {
                let done = std::mem::take(&mut self.current);
                self.entries.extend(entry(&done, &self.own)?);
            }
            _ => {}
        }
        Ok(())
    }
}

/// The entry one response names; `None` for the listed folder itself.
fn entry(response: &Response, own: &str) -> Result<Option<Entry>, RemoteError> {
    let href = quick_xml::escape::unescape(response.href.trim())
        .map_err(|e| RemoteError::Answer(e.to_string()))?;
    let path = path_of(&href);
    if path == own {
        return Ok(None);
    }

    let Some(name) = path.rsplit('/').next().filter(|n| !n.is_empty()) else {
        return Err(RemoteError::Answer(format!("href without name: {href:?}")));
    };
    let kind = match response.folder {
        true => EntryKind::Folder,
        false => EntryKind::File,
    };
    Ok(Some(Entry {
        name: name.to_string(),
        kind,
    }))
}

/// The decoded path of a URL or an absolute path, without a trailing `/`:
/// `https://h/dav/Film%201/` and `/dav/Film%201` both give `/dav/Film 1`.
fn path_of(href: &str) -> String {
    let path = match href.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |i| &rest[i..]),
        None => href,
    };
    let decoded = percent_decode_str(path).decode_utf8_lossy();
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

        let entries = parse(xml, URL).unwrap();

        assert_eq!(
            entries,
            vec![
                Entry {
                    name: "a b.yaml".into(),
                    kind: EntryKind::File
                },
                Entry {
                    name: "unterwegs".into(),
                    kind: EntryKind::Folder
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

        let entries = parse(xml, URL).unwrap();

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

        let entries = parse(xml, URL).unwrap();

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
