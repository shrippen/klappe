//! A whole folder fetched: each level listed, each file got.
//!
//! ```text
//! fetch_tree("Film.klappe", skip)      PROPFIND Film.klappe/          a.toml, szenen/, bilder/
//!                                      GET      Film.klappe/a.toml
//!                                      PROPFIND Film.klappe/szenen/   b.json
//!                                      GET      Film.klappe/szenen/b.json
//!   skip("bilder") == true: never listed
//! ```

use crate::{Client, EntryKind, RemoteError};

/// One file of a fetched folder: its path below that folder (`szenen/b.json`) and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub path: String,
    pub bytes: Vec<u8>,
}

impl Client {
    /// Every file below folder `path`, except what `skip` names: a path below `path`
    /// (`bilder`, `szenen/b.json`), a skipped folder is not entered. `None` if the folder
    /// does not exist. A file or folder gone while fetching is left out.
    pub fn fetch_tree(
        &self,
        path: &str,
        skip: impl Fn(&str) -> bool,
    ) -> Result<Option<Vec<Fetched>>, RemoteError> {
        let root = path.trim_matches('/');
        let Some(top) = self.list(root)? else {
            return Ok(None);
        };

        // A work list, not recursion: no depth of folders can overflow the stack.
        let mut levels = vec![(String::new(), top)];
        let mut files = Vec::new();
        while let Some((folder, entries)) = levels.pop() {
            for entry in entries {
                let below = join(&folder, &entry.name);
                if skip(&below) {
                    continue;
                }

                let at = join(root, &below);
                match entry.kind {
                    EntryKind::Folder => {
                        if let Some(inner) = self.list(&at)? {
                            levels.push((below, inner));
                        }
                    }
                    EntryKind::File => {
                        if let Some(bytes) = self.get(&at)? {
                            files.push(Fetched { path: below, bytes });
                        }
                    }
                }
            }
        }

        Ok(Some(files))
    }
}

/// `a/b`, or one of them alone when the other is empty.
fn join(a: &str, b: &str) -> String {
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
