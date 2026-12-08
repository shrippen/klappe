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

/// The server's side: every file below the linked folder, and the names left out there.
#[derive(Debug, Default)]
pub(super) struct Tree {
    pub(super) files: Vec<Remote>,
    /// Paths below the folder of names that are not plain (`a: b.txt`): such a file may be
    /// one renamed on the server, so its old name must not count as deleted there.
    pub(super) left_out: Vec<String>,
}

/// Every file below server folder `folder`, with paths below it; `None` if the folder is
/// not there. What starts with `.` is not entered or listed, to spare the requests.
pub(super) fn list_tree(client: &Client, folder: &str) -> Result<Option<Tree>, RemoteError> {
    let Some(top) = client.list_all(folder)? else {
        return Ok(None);
    };

    // A work list, not recursion: no depth of folders can overflow the stack.
    let mut levels = vec![(String::new(), top)];
    let mut tree = Tree::default();
    while let Some((prefix, listing)) = levels.pop() {
        let left_out = listing.left_out.iter().map(|name| join(&prefix, name));
        tree.left_out.extend(left_out);
        for entry in listing.entries {
            // Only for cost (no listing of `.git`); `klappe_abgleich::plan` is the rule.
            if entry.name.starts_with(HIDDEN_PREFIX) {
                continue;
            }

            let below = join(&prefix, &entry.name);
            if entry.kind == EntryKind::File {
                tree.files.push(remote_of(below, &entry));
                continue;
            }
            if let Some(inner) = client.list_all(&join(folder, &below))? {
                levels.push((below, inner));
            }
        }
    }

    Ok(Some(tree))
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
