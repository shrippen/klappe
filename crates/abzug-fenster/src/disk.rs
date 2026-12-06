//! What the window reads off the disks: free space of a target, size of a card.

use std::fs;
use std::path::Path;

/// How many files a card holds and their size together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CardSize {
    pub files: usize,
    pub bytes: u64,
}

/// Free bytes on the volume of `path`; `None` when it is not there, or on a system where the
/// std library cannot tell (Windows: it needs an unsafe call).
#[cfg(unix)]
pub(crate) fn free_bytes(path: &Path) -> Option<u64> {
    let stat = rustix::fs::statvfs(path).ok()?;

    Some(stat.f_bavail.saturating_mul(stat.f_frsize))
}

#[cfg(not(unix))]
pub(crate) fn free_bytes(_path: &Path) -> Option<u64> {
    None
}

/// The regular files below `root`, as the Abzug counts them (links and special files are
/// left out). Unreadable folders count nothing; the run itself reports them.
pub(crate) fn card_size(root: &Path) -> CardSize {
    let mut size = CardSize { files: 0, bytes: 0 };
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(entry.path());
                continue;
            }
            if meta.is_file() {
                size.files += 1;
                size.bytes += meta.len();
            }
        }
    }

    size
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::scratch;

    #[test]
    fn a_card_is_counted_below_its_folders() {
        let root = scratch("disk-card");
        fs::create_dir_all(root.join("DCIM/100")).unwrap();
        fs::write(root.join("DCIM/100/C0001.MP4"), [0u8; 10]).unwrap();
        fs::write(root.join("DCIM/C0002.MP4"), [0u8; 5]).unwrap();
        fs::write(root.join("INDEX.BIN"), [0u8; 1]).unwrap();

        let size = card_size(&root);

        assert_eq!(
            size,
            CardSize {
                files: 3,
                bytes: 16
            }
        );
    }

    #[test]
    fn a_missing_folder_is_empty() {
        let root = scratch("disk-missing");

        assert_eq!(
            card_size(&root.join("nope")),
            CardSize { files: 0, bytes: 0 }
        );
    }

    #[cfg(unix)]
    #[test]
    fn free_space_is_known_for_a_folder_only_if_it_is_there() {
        let root = scratch("disk-free");

        assert!(free_bytes(&root).is_some_and(|bytes| bytes > 0));
        assert_eq!(free_bytes(&root.join("nope")), None);
    }
}
