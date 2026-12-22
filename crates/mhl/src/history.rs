//! The history's files: reading the chain with its generations, adding a generation.

use crate::c4::c4_id;
use crate::checksum::hex;
use crate::error::{io_at, MhlError};
use crate::files::write_atomic;
use crate::host::hostname;
use crate::xml::{attribute, elements, escape, is_closed, is_xml_text, unescape};
use jiff::Timestamp;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const DIR: &str = "ascmhl";
const CHAIN_FILE: &str = "ascmhl_chain.xml";
const GENERATION_EXTENSION: &str = "mhl";
const CHAIN_CLOSE: &str = "</ascmhldirectory>";
const FALLBACK_ROOT: &str = "root";
const DATE_TIME_FORMAT: &str = "%Y-%m-%dT%H:%M:%S+00:00";
const NAME_STAMP_FORMAT: &str = "%Y-%m-%d_%H%M%S";
/// Files of the target that are not part of the history: the chain's own folder (as the
/// reference tool ignores it), the program's manifests and its unfinished copies.
const IGNORE: [&str; 4] = ["ascmhl", "ascmhl/", "abzug-*.yaml", "*.abzug-teil"];
const ACTION_ORIGINAL: &str = "original";
const ACTION_VERIFIED: &str = "verified";
const ACTION_FAILED: &str = "failed";

/// What was done to the files, in the spec's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Process {
    /// Copied from one medium to others.
    Transfer,
    /// Renamed where they are.
    InPlace,
}

impl Process {
    fn name(self) -> &'static str {
        match self {
            Process::Transfer => "transfer",
            Process::InPlace => "in-place",
        }
    }
}

/// Who adds a generation, and why.
#[derive(Debug, Clone, Copy)]
pub struct Author {
    /// The program's name.
    pub tool: &'static str,
    pub process: Process,
}

/// The history folder in `target`.
pub fn history_dir(target: &Path) -> PathBuf {
    target.join(DIR)
}

/// A file as it is now.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Below the target, with `/`.
    pub path: String,
    pub hash: u128,
    /// Its path in the generations before, when it was renamed since.
    pub previous: Option<String>,
}

pub(crate) fn mhl_error(path: &Path, reason: impl Into<String>) -> MhlError {
    MhlError::History {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

/// A generation as the chain lists it.
struct Listed {
    number: u32,
    name: String,
    c4: String,
}

/// The chain's generations.
fn generations(chain: &str, path: &Path) -> Result<Vec<Listed>, MhlError> {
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
    if !is_closed(chain, "hashlist") {
        return Err(mhl_error(path, "a generation without its end"));
    }

    elements(chain, "hashlist")
        .into_iter()
        .map(|item| {
            listed(item).ok_or_else(|| mhl_error(path, "a generation without number, file or c4"))
        })
        .collect()
}

/// A `<hash>` element as read.
struct Line {
    path: String,
    /// `None` when another program wrote it with another kind of hash.
    hash: Option<u128>,
    previous: Option<String>,
}

impl Line {
    fn of(block: &str) -> Option<Self> {
        let text = |tag| elements(block, tag).first().map(|(_, t)| unescape(t));

        Some(Line {
            path: text("path")?,
            hash: text("xxh128").and_then(|h| u128::from_str_radix(h.trim(), 16).ok()),
            previous: text("previousPath"),
        })
    }
}

/// What the generations say about the files.
#[derive(Default)]
pub(crate) struct Known {
    /// Path to the earliest hash (the original) of the file that was there last.
    original: HashMap<String, u128>,
    /// The paths files have by the last generation that names them.
    current: HashSet<String>,
}

impl Known {
    pub(crate) fn is_current(&self, path: &str) -> bool {
        self.current.contains(path)
    }

    /// Takes the `<hash>` elements of a generation in.
    fn read(&mut self, text: &str) {
        let files: Vec<Line> = elements(text, "hash")
            .into_iter()
            .filter_map(|(_, block)| Line::of(block))
            .collect();

        // A renamed file takes its original hash along and frees its old path: what comes there
        // later is another file. All leave before any arrives, as two can swap their names.
        let brought: Vec<Option<u128>> = files
            .iter()
            .map(|file| {
                let old = file.previous.as_ref()?;
                self.current.remove(old);
                self.original.remove(old)
            })
            .collect();
        for (file, brought) in files.into_iter().zip(brought) {
            self.current.insert(file.path.clone());
            let Some(hash) = brought.or(file.hash) else {
                continue;
            };
            if file.previous.is_some() {
                self.original.insert(file.path, hash);
            } else {
                self.original.entry(file.path).or_insert(hash);
            }
        }
    }

    /// The original hash of each file that has one, by its current path.
    pub(crate) fn current_hashes(&self) -> HashMap<String, u128> {
        let listed = |path: &String| Some((path.clone(), *self.original.get(path)?));

        self.current.iter().filter_map(listed).collect()
    }

    fn action(&self, entry: &Entry) -> &'static str {
        let before = entry.previous.as_ref().unwrap_or(&entry.path);
        match self.original.get(before) {
            None => ACTION_ORIGINAL,
            Some(&hash) if hash == entry.hash => ACTION_VERIFIED,
            Some(_) => ACTION_FAILED,
        }
    }
}

/// The history in a folder; empty where there is none.
pub(crate) struct History {
    dir: PathBuf,
    chain: Option<String>,
    listed: Vec<Listed>,
    pub(crate) known: Known,
}

impl History {
    /// Generations lie there, but the chain that lists them does not.
    pub(crate) fn lacks_chain(&self) -> bool {
        if self.chain.is_some() {
            return false;
        }
        let Ok(files) = fs::read_dir(&self.dir) else {
            return false;
        };

        files.flatten().any(|f| {
            let path = f.path();
            path.extension().is_some_and(|e| e == GENERATION_EXTENSION)
        })
    }
}

/// Reads the history of `target`. A generation that is gone, or whose C4 id is not the chain's,
/// was changed behind the history's back: an error.
pub(crate) fn read_history(target: &Path) -> Result<History, MhlError> {
    let dir = history_dir(target);
    let path = dir.join(CHAIN_FILE);
    let chain = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => return Err(unreadable(&path)(err)),
    };
    let listed = match &chain {
        Some(text) => generations(text, &path)?,
        None => Vec::new(),
    };

    let mut known = Known::default();
    for generation in &listed {
        let file = dir.join(&generation.name);
        let bytes = fs::read(&file).map_err(unreadable(&file))?;
        if c4_id(&bytes) != generation.c4 {
            return Err(mhl_error(&file, "changed since the chain recorded it"));
        }
        known.read(&String::from_utf8_lossy(&bytes));
    }

    Ok(History {
        dir,
        chain,
        listed,
        known,
    })
}

/// An I/O error on a file of the history, worded as the history's.
fn unreadable(path: &Path) -> impl FnOnce(std::io::Error) -> MhlError + '_ {
    move |err| mhl_error(path, format!("cannot read: {err}"))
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
) -> Result<String, MhlError> {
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
    let previous = entry.previous.as_ref().map_or_else(String::new, |path| {
        format!("      <previousPath>{}</previousPath>\n", escape(path))
    });
    Ok(format!(
        "    <hash>\n      <path size=\"{}\"{when}>{}</path>\n      \
         <xxh128 action=\"{verdict}\" hashdate=\"{hashed}\">{}</xxh128>\n{previous}    </hash>\n",
        meta.len(),
        escape(&entry.path),
        hex(entry.hash),
    ))
}

/// The text of a generation.
fn render(
    target: &Path,
    entries: &[&Entry],
    known: &Known,
    author: Author,
    at: Timestamp,
) -> Result<String, MhlError> {
    let stamp = date_time(at);
    let mut text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <hashlist version=\"2.0\" xmlns=\"urn:ASC:MHL:v2.0\">\n  <creatorinfo>\n    \
         <creationdate>{stamp}</creationdate>\n    <hostname>{}</hostname>\n    \
         <tool version=\"{}\">{}</tool>\n  </creatorinfo>\n  <processinfo>\n    \
         <process>{}</process>\n    <ignore>\n",
        escape(&hostname()),
        env!("CARGO_PKG_VERSION"),
        author.tool,
        author.process.name(),
    );
    for pattern in IGNORE {
        text.push_str(&format!("      <pattern>{pattern}</pattern>\n"));
    }
    text.push_str("    </ignore>\n  </processinfo>\n  <hashes>\n");
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    for entry in sorted {
        text.push_str(&hash_element(target, entry, known.action(entry), &stamp)?);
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
) -> Result<String, MhlError> {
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
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// How many files the generation lists; 0 when none was written.
    pub listed: usize,
    /// Files whose hash differs from an earlier generation's (written as `failed`).
    pub failed: Vec<String>,
    /// Files left out because their name cannot be written in XML.
    pub left_out: Vec<String>,
    /// Files left out because they could not be read (`follow_renames`).
    pub unread: Vec<String>,
}

/// Adds a generation with `entries` to the history at `target`, made at `at`. An unreadable
/// or altered chain or generation is an error and nothing is written: without the history
/// every file would read as new.
pub fn write_generation(
    target: &Path,
    entries: &[Entry],
    author: Author,
    at: Timestamp,
) -> Result<Written, MhlError> {
    add_generation(&read_history(target)?, target, entries, author, at)
}

/// `write_generation` on a history read already.
pub(crate) fn add_generation(
    history: &History,
    target: &Path,
    entries: &[Entry],
    author: Author,
    at: Timestamp,
) -> Result<Written, MhlError> {
    let is_fit = |e: &&Entry| {
        let previous = e.previous.as_deref().unwrap_or_default();
        is_xml_text(&e.path) && is_xml_text(previous)
    };
    let (fit, unfit): (Vec<&Entry>, Vec<&Entry>) = entries.iter().partition(is_fit);
    let failed = fit
        .iter()
        .filter(|e| history.known.action(e) == ACTION_FAILED)
        .map(|e| e.path.clone())
        .collect();
    let written = Written {
        listed: fit.len(),
        failed,
        left_out: unfit.iter().map(|e| e.path.clone()).collect(),
        unread: Vec::new(),
    };
    if fit.is_empty() {
        return Ok(written);
    }
    let number = history.listed.iter().map(|g| g.number).max().unwrap_or(0) + 1;

    let text = render(target, &fit, &history.known, author, at)?;
    let name = format!(
        "{number:04}_{}_{}Z.{GENERATION_EXTENSION}",
        root_name(target),
        at.strftime(NAME_STAMP_FORMAT)
    );
    let dir = &history.dir;
    let chain_path = dir.join(CHAIN_FILE);
    let c4 = c4_id(text.as_bytes());
    let chain = chain_with(history.chain.as_deref(), &chain_path, number, &name, &c4)?;
    fs::create_dir_all(dir).map_err(io_at(dir))?;
    write_atomic(&dir.join(&name), &text)?;
    write_atomic(&chain_path, &chain)?;

    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_without_end_is_refused() {
        let path = Path::new("chain");
        assert!(chain_with(Some("<ascmhldirectory>"), path, 2, "x.mhl", "c4").is_err());
        let two = chain_with(Some("<a>\n</ascmhldirectory>\n"), path, 2, "x.mhl", "c4").unwrap();
        let listed = generations(&two, path).unwrap();
        assert_eq!((listed[0].number, listed[0].name.as_str()), (2, "x.mhl"));
    }
}
