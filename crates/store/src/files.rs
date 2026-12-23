//! Lower level: files, atomic writes, directory listings.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{StoreError, JSON_EXT, TOML_EXT};

/// Start of a Git conflict; no line of valid TOML begins with it.
const CONFLICT_MARK: &str = "<<<<<<<";
const TEMP_PREFIX: &str = ".";
const TEMP_SUFFIX: &str = ".tmp";
/// Characters Windows does not allow in file names (`/` and `\` are checked as separators).
const WINDOWS_FORBIDDEN: &str = "<>:\"|?*/\\";
const WINDOWS_DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];

#[derive(Debug, Clone, Copy)]
pub(crate) enum Kind {
    Toml,
    Json,
}

impl Kind {
    fn ext(self) -> &'static str {
        match self {
            Kind::Toml => TOML_EXT,
            Kind::Json => JSON_EXT,
        }
    }
}

/// A folder of one-file-per-id documents of one kind.
pub(crate) struct Dir {
    path: PathBuf,
    kind: Kind,
}

impl Dir {
    pub(crate) fn new(path: PathBuf, kind: Kind) -> Self {
        Self { path, kind }
    }

    /// `(id, path)` of every document, sorted by id; hidden files are ignored.
    pub(crate) fn list(&self) -> Result<Vec<(String, PathBuf)>, StoreError> {
        let entries = match fs::read_dir(&self.path) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(io_err(&self.path, e)),
        };

        let mut found = Vec::new();
        for entry in entries {
            let path = entry.map_err(|e| io_err(&self.path, e))?.path();
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let right_ext = path.extension().is_some_and(|e| e == self.kind.ext());
            if !right_ext || stem.starts_with('.') || !path.is_file() {
                continue;
            }
            found.push((stem.to_owned(), path));
        }
        found.sort();

        Ok(found)
    }

    pub(crate) fn read<T: for<'de> Deserialize<'de>>(&self, path: &Path) -> Result<T, StoreError> {
        match self.kind {
            Kind::Toml => read_toml(path),
            Kind::Json => read_json(path),
        }
    }

    /// The target path and file content of one document.
    pub(crate) fn encode<T: Serialize + for<'de> Deserialize<'de>>(
        &self,
        id: &str,
        value: &T,
    ) -> Result<(PathBuf, Vec<u8>), StoreError> {
        let path = self.path.join(format!("{id}.{}", self.kind.ext()));
        let bytes = match self.kind {
            Kind::Toml => encode_toml(&path, value)?,
            Kind::Json => encode_json(&path, value)?,
        };

        Ok((path, bytes))
    }

    /// Deletes the documents whose id is not in `keep`.
    pub(crate) fn remove_except(&self, keep: &HashSet<&str>) -> Result<(), StoreError> {
        for (id, path) in self.list()? {
            if keep.contains(id.as_str()) {
                continue;
            }
            fs::remove_file(&path).map_err(|e| io_err(&path, e))?;
        }

        Ok(())
    }
}

/// Ids become file names, so they must be valid on every system: no separators, no `..`,
/// not hidden, not empty, and nothing Windows rejects.
pub(crate) fn safe_name(id: &str) -> bool {
    let unsafe_id = id.is_empty()
        || id.starts_with('.')
        || id.contains("..")
        || id.ends_with([' ', '.'])
        || id.contains(|c: char| c.is_control() || WINDOWS_FORBIDDEN.contains(c))
        || is_device_name(id);

    !unsafe_id
}

/// Windows reserves `con`, `nul`, `com1` … with any extension (`con.txt` too).
fn is_device_name(id: &str) -> bool {
    let stem = id.split('.').next().unwrap_or(id).to_ascii_lowercase();
    let numbered = |prefix: &str| {
        stem.strip_prefix(prefix)
            .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
    };

    WINDOWS_DEVICES.contains(&stem.as_str()) || numbered("com") || numbered("lpt")
}

/// Refuses a write into a project folder that is not there: `write_atomic` makes the folders
/// below a project (`bilder/`), never the project itself.
pub(crate) fn require_dir(dir: &Path) -> Result<(), StoreError> {
    if dir.is_dir() {
        return Ok(());
    }

    Err(StoreError::FolderGone {
        path: dir.to_path_buf(),
    })
}

pub(crate) fn exists(path: &Path) -> Result<bool, StoreError> {
    path.try_exists().map_err(|e| io_err(path, e))
}

/// Deletes a folder and its content; a folder that is not there is fine.
pub(crate) fn remove_dir(path: &Path) -> Result<(), StoreError> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_err(path, e)),
    }
}

/// Deletes a file; a file that is not there is fine.
pub(crate) fn remove_file(path: &Path) -> Result<(), StoreError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_err(path, e)),
    }
}

pub(crate) fn rename(from: &Path, to: &Path) -> Result<(), StoreError> {
    fs::rename(from, to).map_err(|e| io_err(to, e))
}

/// `rename`, but a file that is at `to` already stays and the call fails.
pub(crate) fn rename_new(from: &Path, to: &Path) -> Result<(), StoreError> {
    if exists(to)? {
        return Err(io_err(to, io::ErrorKind::AlreadyExists.into()));
    }

    rename_free(from, to).map_err(|e| io_err(to, e))
}

/// The system looks and renames in one step: no file made in between is replaced.
#[cfg(target_os = "linux")]
fn rename_free(from: &Path, to: &Path) -> io::Result<()> {
    use rustix::fs::{renameat_with, RenameFlags, CWD};
    use rustix::io::Errno;

    match renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE) {
        // A file system that cannot do it (some network and FAT drives).
        Err(Errno::INVAL | Errno::NOSYS | Errno::OPNOTSUPP) => fs::rename(from, to),
        done => Ok(done?),
    }
}

#[cfg(not(target_os = "linux"))]
fn rename_free(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

/// Has the disk keep what was made, renamed or removed in `dir`, so a power cut does not undo
/// it. As good as the system can: not every file system takes it, and Windows does not.
pub(crate) fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(folder) = fs::File::open(dir) {
        let _ = folder.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

pub(crate) fn read_optional(path: &Path) -> Result<Option<String>, StoreError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_err(path, e)),
    }
}

/// Reads a Fountain file from anywhere (an import): UTF-8, a leading byte order mark dropped,
/// CRLF and CR line ends made LF.
/// Text in another encoding is refused with the path in the error.
pub fn load_script_file(path: &Path) -> Result<String, StoreError> {
    let text = fs::read_to_string(path).map_err(|e| io_err(path, e))?;

    Ok(book_text(&text))
}

/// The name of the entry that holds a Fade In file's screenplay.
const FADEIN_DOCUMENT: &str = "document.xml";

/// Reads the screenplay XML of a Fade In file (`.fadein`, a ZIP archive) from anywhere:
/// the text of `document.xml`, UTF-8, line ends as in `load_script_file`. A file that is no
/// ZIP archive, has no such entry or whose entry is no UTF-8 is refused with the path in the
/// error.
pub fn load_fadein_file(path: &Path) -> Result<String, StoreError> {
    let bytes = fs::read(path).map_err(|e| io_err(path, e))?;
    let parse_err = |message: String| StoreError::Parse {
        path: path.to_path_buf(),
        message,
    };

    let xml = klappe_zip::entry(&bytes, FADEIN_DOCUMENT).map_err(|e| parse_err(e.to_string()))?;
    let text = String::from_utf8(xml).map_err(|_| parse_err("not UTF-8".to_owned()))?;

    Ok(book_text(&text))
}

/// `text` as the book holds it: no byte order mark, and LF line ends, since the editor and
/// the parser both count lines by them.
fn book_text(text: &str) -> String {
    let text = text.trim_start_matches('\u{feff}');

    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Reads a TOML file. TOML can write `nan` and `inf`, which no value of a project may be: it
/// could be drawn nowhere and never saved again (`encode_toml` refuses it), so such a file
/// does not load.
pub(crate) fn read_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, StoreError> {
    let text = fs::read_to_string(path).map_err(|e| io_err(path, e))?;

    parse_toml(path, &text, Quote::Line)
}

/// Like `read_toml` for a file with health data: an error names line and reason and quotes
/// nothing of the file, so none of it lands in a report or a screenshot.
pub(crate) fn read_toml_private<T: for<'de> Deserialize<'de>>(
    path: &Path,
) -> Result<T, StoreError> {
    let text = fs::read_to_string(path).map_err(|e| io_err(path, e))?;

    parse_toml(path, &text, Quote::Nothing)
}

/// Like `read_toml` for a file Git merges: `None` when it is missing, and a Git conflict
/// mark is refused with its line.
pub(crate) fn read_toml_merged<T: for<'de> Deserialize<'de>>(
    path: &Path,
) -> Result<Option<T>, StoreError> {
    let Some(text) = read_optional(path)? else {
        return Ok(None);
    };
    let conflict = text.lines().position(|l| l.starts_with(CONFLICT_MARK));
    if let Some(index) = conflict {
        return Err(StoreError::Conflict {
            path: path.to_path_buf(),
            line: index + 1,
        });
    }

    parse_toml(path, &text, Quote::Line).map(Some)
}

/// How much of the file a parse error repeats.
#[derive(Clone, Copy)]
enum Quote {
    /// The line itself, as `toml` shows it.
    Line,
    /// Its number and the reason only.
    Nothing,
}

fn worded(error: &toml::de::Error, text: &str, quote: Quote) -> String {
    if let Quote::Line = quote {
        return error.to_string();
    }

    let start = error.span().map_or(0, |span| span.start);
    let line = 1 + text.bytes().take(start).filter(|&b| b == b'\n').count();

    format!("line {line}: {}", unvalued(error.message()))
}

/// `reason` without the value `serde` names in it, e.g.
/// `invalid type: string "Nuss", expected a map` ──► `invalid type, expected a map`.
fn unvalued(reason: &str) -> String {
    let named = ["invalid type", "invalid value", "unknown variant"];
    let Some(kind) = named.into_iter().find(|k| reason.starts_with(k)) else {
        return reason.to_owned();
    };
    let expected = reason.rfind(", expected").map_or("", |at| &reason[at..]);

    format!("{kind}{expected}")
}

fn parse_toml<T: for<'de> Deserialize<'de>>(
    path: &Path,
    text: &str,
    quote: Quote,
) -> Result<T, StoreError> {
    let parse = |message: String| StoreError::Parse {
        path: path.to_path_buf(),
        message,
    };

    let value: toml::Value = toml::from_str(text).map_err(|e| parse(worded(&e, text, quote)))?;
    if let Some(key) = endless(&value, "") {
        return Err(parse(format!("{key} is no finite number")));
    }

    toml::from_str(text).map_err(|e| parse(worded(&e, text, quote)))
}

/// The dotted key of the first number in `value` that is NaN or endless, e.g.
/// `set.notes[0].at.x_m`.
fn endless(value: &toml::Value, key: &str) -> Option<String> {
    match value {
        toml::Value::Float(f) if !f.is_finite() => Some(key.to_owned()),
        toml::Value::Table(table) => table.iter().find_map(|(name, inner)| {
            let key = match key.is_empty() {
                true => name.clone(),
                false => format!("{key}.{name}"),
            };
            endless(inner, &key)
        }),
        toml::Value::Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(i, inner)| endless(inner, &format!("{key}[{i}]"))),
        _ => None,
    }
}

/// A YAML file parsed; `None` when it is not there.
pub(crate) fn read_yaml<T: for<'de> Deserialize<'de>>(
    path: &Path,
) -> Result<Option<T>, StoreError> {
    let Some(text) = read_optional(path)? else {
        return Ok(None);
    };

    parse_yaml(path, &text).map(Some)
}

pub(crate) fn parse_yaml<T: for<'de> Deserialize<'de>>(
    path: &Path,
    text: &str,
) -> Result<T, StoreError> {
    serde_norway::from_str(text).map_err(|e| StoreError::Parse {
        path: path.to_path_buf(),
        message: e.to_string(),
    })
}

/// Writes `value` as the YAML file `path`, as `write_atomic` does.
pub(crate) fn write_yaml<T: Serialize>(path: &Path, value: &T) -> Result<(), StoreError> {
    let text = serde_norway::to_string(value).map_err(|e| StoreError::Encode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;

    write_atomic(path, text.as_bytes())
}

/// Refuses a file a newer Klappe wrote: `found` is its schema, `supported` the newest read.
pub(crate) fn check_schema(path: &Path, found: u32, supported: u32) -> Result<(), StoreError> {
    if found <= supported {
        return Ok(());
    }

    Err(StoreError::NewerFormat {
        path: path.to_path_buf(),
        found,
        supported,
    })
}

/// Ids are not empty and used once; `empty` says what is wrong with an empty one, e.g.
/// `a look has no id`. For ids inside one file; ids that become file names: `crate::check_ids`.
pub(crate) fn check_entry_ids<'a>(
    ids: impl IntoIterator<Item = &'a str>,
    empty: &str,
) -> Result<(), String> {
    let mut seen = HashSet::new();

    for id in ids {
        if id.trim().is_empty() {
            return Err(empty.into());
        }
        if !seen.insert(id) {
            return Err(format!("{id}: the id is used twice"));
        }
    }

    Ok(())
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, StoreError> {
    let text = fs::read_to_string(path).map_err(|e| io_err(path, e))?;

    serde_json::from_str(&text).map_err(|e| StoreError::Parse {
        path: path.to_path_buf(),
        message: e.to_string(),
    })
}

/// Serializes `value` to TOML text. Refuses NaN and infinity.
pub(crate) fn encode_toml<T: Serialize + for<'de> Deserialize<'de>>(
    path: &Path,
    value: &T,
) -> Result<Vec<u8>, StoreError> {
    check_finite(path, value)?;
    let mut text = toml::to_string_pretty(value).map_err(|e| StoreError::Encode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    if !text.ends_with('\n') {
        text.push('\n');
    }

    Ok(text.into_bytes())
}

/// Serializes `value` to pretty JSON. Refuses NaN and infinity.
fn encode_json<T: Serialize + for<'de> Deserialize<'de>>(
    path: &Path,
    value: &T,
) -> Result<Vec<u8>, StoreError> {
    check_finite(path, value)?;
    let mut text = serde_json::to_string_pretty(value).map_err(|e| StoreError::Encode {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    text.push('\n');

    Ok(text.into_bytes())
}

/// serde_json turns NaN and infinity into `null`, which does not read back as a number.
/// Converting to a JSON value and back fails exactly then, and names the field.
fn check_finite<T: Serialize + for<'de> Deserialize<'de>>(
    path: &Path,
    value: &T,
) -> Result<(), StoreError> {
    let encode_err = |message: String| StoreError::Encode {
        path: path.to_path_buf(),
        message,
    };
    let json = serde_json::to_value(value).map_err(|e| encode_err(e.to_string()))?;

    serde_json::from_value::<T>(json)
        .map(drop)
        .map_err(|e| encode_err(format!("non-finite number: {e}")))
}

/// Writes to a temp file next to `path`, then renames it over `path`: a crash leaves the old
/// file or the new one, never half of one (LH-05).
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    write_by(path, bytes, rename)
}

/// `write_atomic`, but a file that is at `path` already stays and the call fails.
pub(crate) fn write_new(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    write_by(path, bytes, rename_new)
}

/// `write_atomic`, the temp file moved to `path` by `place`.
fn write_by(
    path: &Path,
    bytes: &[u8],
    place: fn(&Path, &Path) -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io_err(path, io::ErrorKind::InvalidInput.into()));
    };
    fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;

    let temp = parent.join(format!(
        "{TEMP_PREFIX}{}{TEMP_SUFFIX}",
        name.to_string_lossy()
    ));
    let written = fs::File::create(&temp).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()
    });
    if let Err(e) = written {
        let _ = fs::remove_file(&temp);
        return Err(io_err(&temp, e));
    }

    place(&temp, path).inspect_err(|_| {
        let _ = fs::remove_file(&temp);
    })
}

pub(crate) fn io_err(path: &Path, source: io::Error) -> StoreError {
    StoreError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize)]
    struct Doc {
        x: f64,
    }

    /// A folder of this test's own, removed when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(test: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("klappe-files-{test}-{}", std::process::id()));
            fs::create_dir_all(&dir).expect("dir");
            Self(dir)
        }

        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, text).expect("write");

            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn merged_toml_reads_a_clean_file() {
        let scratch = Scratch::new("clean");
        let path = scratch.write("clean.toml", "x = 1.5\n");
        let doc: Option<Doc> = read_toml_merged(&path).expect("read");

        assert_eq!(doc.expect("some").x, 1.5);
    }

    #[test]
    fn merged_toml_is_none_when_missing() {
        let scratch = Scratch::new("missing");
        let path = scratch.0.join("absent.toml");
        let doc: Option<Doc> = read_toml_merged(&path).expect("read");

        assert!(doc.is_none());
    }

    #[test]
    fn merged_toml_refuses_a_conflict_with_its_line() {
        let scratch = Scratch::new("conflict");
        let path = scratch.write("conflict.toml", "x = 1\n<<<<<<< HEAD\nx = 2\n");
        let error = read_toml_merged::<Doc>(&path).expect_err("conflict");

        assert!(matches!(error, StoreError::Conflict { line: 2, .. }));
    }

    #[test]
    fn merged_toml_refuses_an_endless_number() {
        let scratch = Scratch::new("endless");
        let path = scratch.write("endless.toml", "x = inf\n");
        let error = read_toml_merged::<Doc>(&path).expect_err("endless");

        assert!(matches!(error, StoreError::Parse { .. }));
    }

    fn fadein_file(scratch: &Scratch, entries: &[(&str, &[u8])]) -> PathBuf {
        let mut zip = klappe_zip::Zip::default();
        for (name, data) in entries {
            zip.add(name, data).expect("add");
        }
        let path = scratch.0.join("buch.fadein");
        fs::write(&path, zip.finish().expect("finish")).expect("write");

        path
    }

    #[test]
    fn a_fadein_file_gives_its_xml_with_lf_line_ends() {
        let scratch = Scratch::new("fadein");
        let xml = "\u{feff}<document>\r\n<t>Müller</t>\r<x/></document>";
        let path = fadein_file(
            &scratch,
            &[("other", b"x"), ("document.xml", xml.as_bytes())],
        );

        let text = load_fadein_file(&path).expect("read");

        assert_eq!(text, "<document>\n<t>Müller</t>\n<x/></document>");
    }

    #[test]
    fn a_fadein_file_without_its_document_is_refused_with_the_path() {
        let scratch = Scratch::new("fadein-none");
        let path = fadein_file(&scratch, &[("other", b"x")]);

        let error = load_fadein_file(&path).expect_err("refused").to_string();

        assert!(error.starts_with(&path.display().to_string()), "{error}");
    }

    #[test]
    fn a_fadein_file_that_is_no_archive_or_no_utf8_is_refused() {
        let scratch = Scratch::new("fadein-bad");
        let plain = scratch.write("plain.fadein", "<document/>");
        let latin = fadein_file(&scratch, &[("document.xml", &[0xFC, 0xFC])]);

        assert!(load_fadein_file(&plain).is_err());
        assert!(load_fadein_file(&latin).is_err());
    }
}
