//! The server's side of a sync: the whole folder listed, without content.

use klappe_abgleich::Remote;
use klappe_remote::{Client, Entry, EntryKind, RemoteError};

const HIDDEN_PREFIX: char = '.';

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
    // Only for cost (no listing of `.git`); `klappe_abgleich::plan` is the rule.
    let hidden = |path: &str| {
        let name = path.rsplit('/').next().unwrap_or(path);

        name.starts_with(HIDDEN_PREFIX)
    };
    let Some(listed) = client.list_tree(folder, hidden)? else {
        return Ok(None);
    };

    let files = listed
        .files
        .into_iter()
        .map(|found| remote_of(found.path, &found.entry))
        .collect();

    Ok(Some(Tree {
        files,
        left_out: listed.left_out,
    }))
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
