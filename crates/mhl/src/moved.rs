//! Files renamed below the folder: a generation that names their new and old paths.

use crate::checksum::hash_on_disk;
use crate::error::MhlError;
use crate::history::{
    add_generation, history_dir, mhl_error, read_history, Author, Entry, Written,
};
use jiff::Timestamp;
use std::collections::HashMap;
use std::path::Path;

/// A file that was renamed, by its paths below the folder, with `/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renamed {
    pub from: String,
    pub to: String,
}

/// Whether `root` has a history.
pub fn has_history(root: &Path) -> bool {
    history_dir(root).is_dir()
}

/// The hash the history of `root` has for each file, by its current path; empty without one.
pub fn listed_hashes(root: &Path) -> Result<HashMap<String, u128>, MhlError> {
    Ok(read_history(root)?.known.current_hashes())
}

/// Continues the history of `root` after files were renamed there. Each is read whole: its
/// hash is the proof that it is the file the history knows (`Written::failed` when not).
///
/// Only a file the history still has at the old path is written, so a call that was cut off can
/// be made again. `None` when there is none, or no history. `on_file`
/// gets the number of files read and of all before each.
pub fn follow_renames(
    root: &Path,
    renamed: &[Renamed],
    author: Author,
    at: Timestamp,
    on_file: &mut dyn FnMut(usize, usize),
) -> Result<Option<Written>, MhlError> {
    if !has_history(root) {
        return Ok(None);
    }
    let history = read_history(root)?;
    if history.lacks_chain() {
        return Err(mhl_error(&history_dir(root), "the chain file is missing"));
    }
    let open: Vec<&Renamed> = renamed
        .iter()
        .filter(|r| history.known.is_current(&r.from))
        .collect();
    if open.is_empty() {
        return Ok(None);
    }

    let mut entries = Vec::new();
    let mut unread = Vec::new();
    for (done, step) in open.iter().enumerate() {
        on_file(done, open.len());
        let Ok(hash) = hash_on_disk(&root.join(&step.to)) else {
            // One bad file does not cost the others their place in the history.
            unread.push(step.to.clone());
            continue;
        };
        entries.push(Entry {
            path: step.to.clone(),
            hash,
            previous: Some(step.from.clone()),
        });
    }

    // Read again: reading the files takes long, and an offload may have written meanwhile.
    let history = read_history(root)?;
    let written = add_generation(&history, root, &entries, author, at)?;

    Ok(Some(Written { unread, ..written }))
}
