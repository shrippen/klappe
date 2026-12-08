//! A whole folder listed, or fetched: each level listed, each file got.
//!
//! ```text
//! fetch_tree("Film.klappe", skip)      PROPFIND Film.klappe/          a.toml, szenen/, bilder/
//!                                      GET      Film.klappe/a.toml
//!                                      PROPFIND Film.klappe/szenen/   b.json
//!                                      GET      Film.klappe/szenen/b.json
//!   skip("bilder") == true: never listed
//! list_tree("Film.klappe", skip)       the PROPFINDs of the above, and no GET
//! ```

use crate::{Client, Entry, EntryKind, RemoteError};

/// One file of a fetched folder: its path below that folder (`szenen/b.json`) and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// One file of a listed folder: its path below that folder and what the listing says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: String,
    pub entry: Entry,
}

/// A folder listed to every depth, without content.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tree {
    pub files: Vec<Found>,
    /// Paths below the folder of the names the server listed but that are not plain.
    pub left_out: Vec<String>,
}

impl Client {
    /// Every file below folder `path`, listed only, except what `skip` names: a path below
    /// `path` (`bilder`, `szenen/b.json`), a skipped folder is not entered. `None` if the
    /// folder does not exist. A folder gone while listing is left out.
    pub fn list_tree(
        &self,
        path: &str,
        skip: impl Fn(&str) -> bool,
    ) -> Result<Option<Tree>, RemoteError> {
        let root = path.trim_matches('/');
        let Some(top) = self.list_all(root)? else {
            return Ok(None);
        };

        // A work list, not recursion: no depth of folders can overflow the stack.
        let mut levels = vec![(String::new(), top)];
        let mut tree = Tree::default();
        while let Some((folder, listing)) = levels.pop() {
            let left_out = listing.left_out.iter().map(|name| join(&folder, name));
            tree.left_out.extend(left_out);

            for entry in listing.entries {
                let below = join(&folder, &entry.name);
                if skip(&below) {
                    continue;
                }

                if entry.kind == EntryKind::File {
                    tree.files.push(Found { path: below, entry });
                    continue;
                }
                if let Some(inner) = self.list_all(&join(root, &below))? {
                    levels.push((below, inner));
                }
            }
        }

        Ok(Some(tree))
    }

    /// Every file below folder `path`, except what `skip` names (see `list_tree`). `None` if
    /// the folder does not exist. A file gone while fetching is left out.
    pub fn fetch_tree(
        &self,
        path: &str,
        skip: impl Fn(&str) -> bool,
    ) -> Result<Option<Vec<Fetched>>, RemoteError> {
        let Some(tree) = self.list_tree(path, skip)? else {
            return Ok(None);
        };

        let root = path.trim_matches('/');
        let mut files = Vec::new();
        for found in tree.files {
            if let Some(bytes) = self.get(&join(root, &found.path))? {
                files.push(Fetched {
                    path: found.path,
                    bytes,
                });
            }
        }

        Ok(Some(files))
    }
}

/// `a/b`, or one of them alone when the other is empty.
pub fn join(a: &str, b: &str) -> String {
    match (a.is_empty(), b.is_empty()) {
        (true, _) => b.to_string(),
        (_, true) => a.to_string(),
        _ => format!("{a}/{b}"),
    }
}

#[cfg(test)]
mod tests {
    use super::join;

    #[test]
    fn join_puts_one_slash_between_and_none_around_an_empty_side() {
        assert_eq!(join("a", "b"), "a/b");
        assert_eq!(join("a/b", "c d"), "a/b/c d");
        assert_eq!(join("", "b"), "b");
        assert_eq!(join("a", ""), "a");
        assert_eq!(join("", ""), "");
    }
}
