//! Removable volumes as card suggestions (F2). The volume's folder name is the card's name.
//!
//! ```text
//! Linux    /run/media/$USER/A001   /media/$USER/A001     (udisks, older desktops)
//! macOS    /Volumes/A001           (the system volume is a link to /: left out)
//! Windows  none: telling a removable drive from a disk needs an unsafe call
//! ```

use std::fs;
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
const LINUX_ROOTS: [&str; 2] = ["/run/media", "/media"];
#[cfg(target_os = "macos")]
const MAC_ROOT: &str = "/Volumes";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Card {
    pub name: String,
    pub path: PathBuf,
}

/// The folders where this system mounts removable volumes.
#[cfg(target_os = "linux")]
fn system_roots() -> Vec<PathBuf> {
    let user = std::env::var("USER").unwrap_or_default();
    if user.is_empty() {
        return Vec::new();
    }

    LINUX_ROOTS
        .iter()
        .map(|root| Path::new(root).join(&user))
        .collect()
}

#[cfg(target_os = "macos")]
fn system_roots() -> Vec<PathBuf> {
    vec![PathBuf::from(MAC_ROOT)]
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn system_roots() -> Vec<PathBuf> {
    Vec::new()
}

/// The volumes mounted now, by name.
pub(crate) fn detect() -> Vec<Card> {
    let mut cards: Vec<Card> = system_roots().iter().flat_map(|r| volumes_in(r)).collect();
    cards.sort_by(|a, b| a.name.cmp(&b.name));

    cards
}

/// One card per folder directly below `root`; a hidden folder and a link to `/` (macOS'
/// system volume) are no card. A missing `root` has none.
pub(crate) fn volumes_in(root: &Path) -> Vec<Card> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };

    let mut cards = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if name.starts_with('.') || !path.is_dir() || is_system(&path) {
            continue;
        }
        cards.push(Card { name, path });
    }
    cards.sort_by(|a, b| a.name.cmp(&b.name));

    cards
}

fn is_system(path: &Path) -> bool {
    path.canonicalize()
        .is_ok_and(|real| real.parent().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::scratch;

    #[test]
    fn volumes_are_the_folders_below_the_root() {
        let root = scratch("cards-folders");
        fs::create_dir_all(root.join("B002")).unwrap();
        fs::create_dir_all(root.join("A001")).unwrap();
        fs::create_dir_all(root.join(".hidden")).unwrap();
        fs::write(root.join("stray.txt"), "x").unwrap();

        let cards = volumes_in(&root);

        let names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["A001", "B002"]);
        assert_eq!(cards[0].path, root.join("A001"));
    }

    #[test]
    fn a_missing_root_has_no_cards() {
        let root = scratch("cards-missing");

        assert!(volumes_in(&root.join("nope")).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_the_system_volume_is_no_card() {
        let root = scratch("cards-system");
        fs::create_dir_all(root.join("A001")).unwrap();
        std::os::unix::fs::symlink("/", root.join("Macintosh HD")).unwrap();

        let cards = volumes_in(&root);

        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].name, "A001");
    }
}
