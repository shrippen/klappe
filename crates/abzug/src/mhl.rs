//! The ASC MHL history (v2.0) in each target, beside the program's own manifest.
//! Spec: <https://github.com/ascmitc/mhl-specification>, schema and reference tool:
//! <https://github.com/ascmitc/mhl>.
//!
//! ```text
//! <target>/ascmhl/0001_<target name>_<YYYY-MM-DD>_<HHMMSS>Z.mhl   one generation per run
//! <target>/ascmhl/ascmhl_chain.xml                                 the generations, in order
//! ```
//!
//! A generation lists the files of the run that are right at this target, with their
//! XXH3-128 (`xxh128`, 32 hex digits as in the manifest). Each hash is `original` when no
//! earlier generation knew the path, `verified` when one did with the same hash, `failed`
//! when with another. The chain holds each generation's C4 id, the only hash the reference
//! tool writes there.

use crate::c4::c4_id;
use crate::device::hostname;
use crate::error::{io_at, AbzugError};
use crate::report::write_atomic;
use crate::verify::hex;
use jiff::Timestamp;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const DIR: &str = "ascmhl";
const CHAIN_FILE: &str = "ascmhl_chain.xml";
const CHAIN_CLOSE: &str = "</ascmhldirectory>";
const FALLBACK_ROOT: &str = "root";
const DATE_TIME_FORMAT: &str = "%Y-%m-%dT%H:%M:%S+00:00";
const NAME_STAMP_FORMAT: &str = "%Y-%m-%d_%H%M%S";
/// An offload copies files from one medium to others (the spec's `transfer`).
const PROCESS: &str = "transfer";
/// Files of the target that are not part of the history: the chain's own folder (as the
/// reference tool ignores it), the program's manifests and its unfinished copies.
const IGNORE: [&str; 4] = ["ascmhl", "ascmhl/", "abzug-*.yaml", "*.abzug-teil"];
const ACTION_ORIGINAL: &str = "original";
const ACTION_VERIFIED: &str = "verified";
const ACTION_FAILED: &str = "failed";

/// The history folder in `target`.
pub(crate) fn history_dir(target: &Path) -> PathBuf {
    target.join(DIR)
}

/// A file the run left right at a target.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    /// Below the target, with `/`.
    pub path: String,
    pub hash: u128,
}

fn mhl_error(path: &Path, reason: impl Into<String>) -> AbzugError {
    AbzugError::Mhl {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

/// Text for an element's content or attribute.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(c),
        }
    }
    out
}

/// The text a character reference or one of the five named entities stands for.
fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix('x') {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        let named = tail
            .find(';')
            .and_then(|end| Some((end, entity(&tail[..end])?)));
        match named {
            Some((end, c)) => {
                out.push(c);
                rest = &tail[end + 1..];
            }
            None => {
                out.push('&');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A character XML 1.0 allows (production `Char`); the C1 controls U+0080..U+009F are in.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')
}

fn is_xml_text(text: &str) -> bool {
    text.chars().all(is_xml_char)
}

/// Every `<tag ...>inner</tag>` in `text` as `(attributes, inner)`. Only what this program
/// and the reference tool write: default namespace, no nesting of a tag in itself.
fn elements<'a>(text: &'a str, tag: &str) -> Vec<(&'a str, &'a str)> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(&open) {
        let after = &rest[at + open.len()..];
        let Some(end) = after.find('>') else {
            break;
        };
        let attrs = &after[..end];
        let named = attrs.is_empty() || attrs.starts_with(|c: char| c.is_ascii_whitespace());
        rest = &after[end + 1..];
        if !named {
            continue;
        }
        let Some(stop) = rest.find(&close) else {
            break;
        };
        found.push((attrs, &rest[..stop]));
        rest = &rest[stop + close.len()..];
    }
    found
}

/// The value of attribute `name` in the attributes of an opening tag.
fn attribute<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let after = attrs.split_once(&format!("{name}="))?.1;
    let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    after[1..].split(quote).next()
}

/// A generation as the chain lists it.
struct Listed {
    number: u32,
    name: String,
    c4: String,
}

/// The chain's generations.
fn generations(chain: &str, path: &Path) -> Result<Vec<Listed>, AbzugError> {
    let listed = |(attrs, inner): (&str, &str)| {
        let number = attribute(attrs, "sequencenr").and_then(|n| n.trim().parse().ok())?;
        let text = |tag| {
            elements(inner, tag)
                .first()
                .map(|(_, t)| unescape(t.trim()))
        };
        Some(Listed {
            number,
            name: text("path")?,
            c4: text("c4")?,
        })
    };
    elements(chain, "hashlist")
        .into_iter()
        .map(|item| {
            listed(item).ok_or_else(|| mhl_error(path, "a generation without number, file or c4"))
        })
        .collect()
}

/// Path to hash of every file the generations in `dir` hold, the earliest hash of a path
/// winning (the original). A generation that is gone, or whose C4 id is not the chain's,
/// was changed behind the history's back: an error.
fn history(dir: &Path, listed: &[Listed]) -> Result<HashMap<String, u128>, AbzugError> {
    let mut known = HashMap::new();
    for generation in listed {
        let file = dir.join(&generation.name);
        let bytes = fs::read(&file).map_err(unreadable(&file))?;
        if c4_id(&bytes) != generation.c4 {
            return Err(mhl_error(&file, "changed since the chain recorded it"));
        }
        let text = String::from_utf8_lossy(&bytes);
        for (_, block) in elements(&text, "hash") {
            let path = elements(block, "path").first().map(|(_, p)| unescape(p));
            let hash = elements(block, "xxh128")
                .first()
                .and_then(|(_, h)| u128::from_str_radix(h.trim(), 16).ok());
            if let (Some(path), Some(hash)) = (path, hash) {
                known.entry(path).or_insert(hash);
            }
        }
    }
    Ok(known)
}

/// An I/O error on a file of the history, worded as the history's.
fn unreadable(path: &Path) -> impl FnOnce(std::io::Error) -> AbzugError + '_ {
    move |err| mhl_error(path, format!("cannot read: {err}"))
}

fn action(known: &HashMap<String, u128>, entry: &Entry) -> &'static str {
    match known.get(&entry.path) {
        None => ACTION_ORIGINAL,
        Some(&before) if before == entry.hash => ACTION_VERIFIED,
        Some(_) => ACTION_FAILED,
    }
}

fn date_time(ts: Timestamp) -> String {
    ts.strftime(DATE_TIME_FORMAT).to_string()
}

/// One `<hash>` element; size and modification time are the file's as it lies at the target.
fn hash_element(
    target: &Path,
    entry: &Entry,
    verdict: &str,
    hashed: &str,
) -> Result<String, AbzugError> {
    let file = target.join(&entry.path);
    let meta = fs::metadata(&file).map_err(io_at(&file))?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| Timestamp::try_from(t).ok())
        .map_or_else(String::new, date_time);
    let when = if modified.is_empty() {
        String::new()
    } else {
        format!(" lastmodificationdate=\"{modified}\"")
    };
    Ok(format!(
        "    <hash>\n      <path size=\"{}\"{when}>{}</path>\n      \
         <xxh128 action=\"{verdict}\" hashdate=\"{hashed}\">{}</xxh128>\n    </hash>\n",
        meta.len(),
        escape(&entry.path),
        hex(entry.hash),
    ))
}

/// The text of a generation.
fn render(
    target: &Path,
    entries: &[&Entry],
    known: &HashMap<String, u128>,
    at: Timestamp,
) -> Result<String, AbzugError> {
    let stamp = date_time(at);
    let mut text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <hashlist version=\"2.0\" xmlns=\"urn:ASC:MHL:v2.0\">\n  <creatorinfo>\n    \
         <creationdate>{stamp}</creationdate>\n    <hostname>{}</hostname>\n    \
         <tool version=\"{}\">klappe-abzug</tool>\n  </creatorinfo>\n  <processinfo>\n    \
         <process>{PROCESS}</process>\n    <ignore>\n",
        escape(&hostname()),
        env!("CARGO_PKG_VERSION"),
    );
    for pattern in IGNORE {
        text.push_str(&format!("      <pattern>{pattern}</pattern>\n"));
    }
    text.push_str("    </ignore>\n  </processinfo>\n  <hashes>\n");
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    for entry in sorted {
        text.push_str(&hash_element(target, entry, action(known, entry), &stamp)?);
    }
    text.push_str("  </hashes>\n</hashlist>\n");
    Ok(text)
}

/// The chain file with a generation added (or made, for the first).
fn chain_with(
    old: Option<&str>,
    path: &Path,
    number: u32,
    name: &str,
    c4: &str,
) -> Result<String, AbzugError> {
    let item = format!(
        "  <hashlist sequencenr=\"{number}\">\n    <path>{}</path>\n    <c4>{c4}</c4>\n  </hashlist>\n",
        escape(name)
    );
    let Some(old) = old else {
        return Ok(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <ascmhldirectory xmlns=\"urn:ASC:MHL:DIRECTORY:v2.0\">\n{item}{CHAIN_CLOSE}\n"
        ));
    };
    let end = old
        .rfind(CHAIN_CLOSE)
        .ok_or_else(|| mhl_error(path, "no closing </ascmhldirectory>"))?;
    Ok(format!("{}{item}{}", &old[..end], &old[end..]))
}

/// The target folder's name, for the file name of a generation.
fn root_name(target: &Path) -> String {
    let name = target
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
    name.unwrap_or_else(|| FALLBACK_ROOT.to_string())
}

/// What `write_generation` found wrong with the files; the generation is written unless none was fit.
#[derive(Debug)]
pub(crate) struct Written {
    /// Files whose hash differs from an earlier generation's (written as `failed`).
    pub failed: Vec<String>,
    /// Files left out because their name cannot be written in XML.
    pub left_out: Vec<String>,
}

/// Adds a generation with `entries` to the history at `target`, made at `at`. An unreadable
/// or altered chain or generation is an error and nothing is written: without the history
/// every file would read as new.
pub(crate) fn write_generation(
    target: &Path,
    entries: &[Entry],
    at: Timestamp,
) -> Result<Written, AbzugError> {
    let (fit, unfit): (Vec<&Entry>, Vec<&Entry>) =
        entries.iter().partition(|e| is_xml_text(&e.path));
    let left_out = unfit.iter().map(|e| e.path.clone()).collect();
    let dir = history_dir(target);
    let chain_path = dir.join(CHAIN_FILE);
    let old = match fs::read_to_string(&chain_path) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => return Err(unreadable(&chain_path)(err)),
    };
    let listed = match &old {
        Some(text) => generations(text, &chain_path)?,
        None => Vec::new(),
    };
    let known = history(&dir, &listed)?;
    let failed = fit
        .iter()
        .filter(|e| action(&known, e) == ACTION_FAILED)
        .map(|e| e.path.clone())
        .collect();
    if fit.is_empty() {
        return Ok(Written { failed, left_out });
    }
    let number = listed.iter().map(|g| g.number).max().unwrap_or(0) + 1;

    let text = render(target, &fit, &known, at)?;
    let name = format!(
        "{number:04}_{}_{}Z.mhl",
        root_name(target),
        at.strftime(NAME_STAMP_FORMAT)
    );
    let chain = chain_with(
        old.as_deref(),
        &chain_path,
        number,
        &name,
        &c4_id(text.as_bytes()),
    )?;
    fs::create_dir_all(&dir).map_err(io_at(&dir))?;
    let path = dir.join(&name);
    write_atomic(&path, &text)?;
    write_atomic(&chain_path, &chain)?;
    Ok(Written { failed, left_out })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_and_unescape_round_trip() {
        let name = "Tom & <Jerry> \"x\" 'y' \u{fc}\r";
        assert_eq!(unescape(&escape(name)), name);
        assert_eq!(escape("a&b<c"), "a&amp;b&lt;c");
        assert_eq!(
            unescape("&#252;&#xFC;&amp;&unknown; &"),
            "\u{fc}\u{fc}&&unknown; &"
        );
    }

    /// The reference tool's first generation: paths, `xxh64` only (no `xxh128`, so no
    /// history), and its `directoryhash` is not mistaken for a file.
    #[test]
    fn reads_the_reference_generation() {
        let text = include_str!("../tests/fixtures/ref-0001.mhl");
        let hashes = elements(text, "hash");
        let paths: Vec<_> = hashes
            .iter()
            .map(|(_, b)| elements(b, "path")[0].1)
            .collect();
        assert_eq!(
            paths,
            [
                "Clips/A002C006_141024_R2EC.mov",
                "Clips/A002C007_141024_R2EC.mov",
                "Sidecar.txt"
            ]
        );
        assert_eq!(
            attribute(elements(text, "hashlist")[0].0, "version"),
            Some("2.0")
        );
    }

    #[test]
    fn a_chain_without_end_is_refused() {
        let path = Path::new("chain");
        assert!(chain_with(Some("<ascmhldirectory>"), path, 2, "x.mhl", "c4").is_err());
        let two = chain_with(Some("<a>\n</ascmhldirectory>\n"), path, 2, "x.mhl", "c4").unwrap();
        let listed = generations(&two, path).unwrap();
        assert_eq!((listed[0].number, listed[0].name.as_str()), (2, "x.mhl"));
    }
}
