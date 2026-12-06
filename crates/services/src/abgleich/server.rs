//! The server's side of a sync: the whole folder listed, without content.

use klappe_abgleich::Remote;
use klappe_remote::{Client, Entry, EntryKind, RemoteError};

const HIDDEN_PREFIX: char = '.';

/// `a/b`, or one of them alone when the other is empty.
pub(super) fn join(a: &str, b: &str) -> String {
    match (a.is_empty(), b.is_empty()) {
        (true, _) => b.to_string(),
        (_, true) => a.to_string(),
        _ => format!("{a}/{b}"),
    }
}

fn remote_of(path: String, entry: &Entry) -> Remote {
    Remote {
        path,
        size: entry.size.unwrap_or(0),
        etag: entry.etag.clone(),
        modified: entry.modified.clone(),
    }
}

/// Every file below server folder `folder`, with paths below it; `None` if the folder is
/// not there. What starts with `.` is never entered or listed: it is never synced.
pub(super) fn list_tree(client: &Client, folder: &str) -> Result<Option<Vec<Remote>>, RemoteError> {
    let Some(top) = client.list(folder)? else {
        return Ok(None);
    };

    // A work list, not recursion: no depth of folders can overflow the stack.
    let mut levels = vec![(String::new(), top)];
    let mut files = Vec::new();
    while let Some((prefix, entries)) = levels.pop() {
        for entry in entries {
            if entry.name.starts_with(HIDDEN_PREFIX) {
                continue;
            }

            let below = join(&prefix, &entry.name);
            if entry.kind == EntryKind::File {
                files.push(remote_of(below, &entry));
                continue;
            }
            if let Some(inner) = client.list(&join(folder, &below))? {
                levels.push((below, inner));
            }
        }
    }

    Ok(Some(files))
}

/// The listing of the file at server path `path`, if it is there.
pub(super) fn find_file(client: &Client, path: &str) -> Result<Option<Remote>, RemoteError> {
    let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
    let Some(entries) = client.list(parent)? else {
        return Ok(None);
    };

    Ok(entries
        .iter()
        .find(|e| e.name == name && e.kind == EntryKind::File)
        .map(|e| remote_of(path.to_string(), e)))
}
