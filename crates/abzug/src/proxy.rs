//! On request, camera proxies go where DaVinci Resolve looks for them: a folder `Proxy`
//! beside the original, under the original's name.
//!
//! ```text
//! card                 target
//! DCIM/C0001.NEV  ->   CARD/DCIM/C0001.NEV
//! DCIM/C0001.MP4  ->   CARD/DCIM/Proxy/C0001.MP4
//! ```
//!
//! Resolve links a proxy only with the original's name, timecode and frame rate, in a format
//! it reads. `.LRF` and `.LRV` previews stay beside their clip: Resolve does not know the
//! extensions, and an Osmo 360 preview differs from its `.OSV` in picture and length.

use crate::copy::SourceFile;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The folder name Resolve expects, in this spelling.
const PROXY_DIR: &str = "Proxy";
/// Camera originals a camera writes a proxy beside. `klappe-material` has its own list: this
/// program uses no block of the workspace (`ARCHITECTURE.md`).
const ORIGINAL_EXT: &[&str] = &["nev", "r3d", "braw", "ari", "crm"];
/// What is a proxy beside such an original, and a clip of its own without one.
const PROXY_EXT: &[&str] = &["mp4", "mov"];

/// Where a camera proxy lands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProxyPlace {
    /// Beside the original, as on the card.
    #[default]
    Beside,
    /// In a folder `Proxy` beside the original.
    Subfolder,
}

/// Folder on the card and lower-case stem: what an original and its proxy share.
type ClipKey<'a> = (&'a str, String);

fn key_and_ext(file: &SourceFile) -> (ClipKey<'_>, String) {
    let (stem, ext) = file.name.rsplit_once('.').unwrap_or((&file.name, ""));

    ((&file.dir, stem.to_lowercase()), ext.to_lowercase())
}

/// Moves the proxies in `rels` (the paths below a target, one per file) to their place. The
/// path follows the original's, so a template by date cannot part the two at midnight.
pub(crate) fn place_proxies(files: &[SourceFile], rels: &mut [PathBuf]) {
    let mut originals: HashMap<ClipKey, PathBuf> = HashMap::new();
    for (file, rel) in files.iter().zip(rels.iter()) {
        let (key, ext) = key_and_ext(file);
        if ORIGINAL_EXT.contains(&ext.as_str()) {
            originals.insert(key, rel.clone());
        }
    }

    for (file, rel) in files.iter().zip(rels.iter_mut()) {
        let (key, ext) = key_and_ext(file);
        if !PROXY_EXT.contains(&ext.as_str()) {
            continue;
        }
        let Some(original) = originals.get(&key) else {
            continue;
        };
        *rel = proxy_path(original, Path::new(&file.name));
    }
}

/// `a/C1.NEV` and `C1.MP4` become `a/Proxy/C1.MP4`.
fn proxy_path(original: &Path, proxy: &Path) -> PathBuf {
    let dir = original.parent().unwrap_or(Path::new("")).join(PROXY_DIR);
    let name = original.file_name().unwrap_or_default();

    dir.join(name)
        .with_extension(proxy.extension().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;

    /// `(path on the card, path below the target)` in, the paths below the target out.
    fn placed(list: &[(&str, &str)]) -> Vec<String> {
        let files: Vec<SourceFile> = list
            .iter()
            .map(|(card, _)| {
                let (dir, name) = card.rsplit_once('/').unwrap_or(("", card));
                SourceFile {
                    abs: PathBuf::from(card),
                    dir: dir.to_string(),
                    name: name.to_string(),
                    size: 1,
                    modified: Timestamp::UNIX_EPOCH,
                }
            })
            .collect();
        let mut rels: Vec<PathBuf> = list.iter().map(|(_, rel)| PathBuf::from(rel)).collect();
        place_proxies(&files, &mut rels);

        rels.iter()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .collect()
    }

    /// The card's own paths as the template's.
    fn placed_as_on_card(list: &[&str]) -> Vec<String> {
        placed(&list.iter().map(|p| (*p, *p)).collect::<Vec<_>>())
    }

    #[test]
    fn a_proxy_goes_to_the_folder_beside_its_original() {
        assert_eq!(
            placed_as_on_card(&["D/C1.MP4", "D/C1.NEV", "C2.R3D", "C2.mov"]),
            ["D/Proxy/C1.MP4", "D/C1.NEV", "C2.R3D", "Proxy/C2.mov"]
        );
    }

    #[test]
    fn a_clip_without_a_camera_original_stays() {
        let card = ["D/C1.MP4", "E/C1.NEV", "D/C1.WAV", "D/C3.MOV"];

        assert_eq!(placed_as_on_card(&card), card);
    }

    #[test]
    fn previews_resolve_cannot_link_stay() {
        let card = ["W/CAM_1.LRF", "W/CAM_1.OSV", "G/GX010001.LRV", "G/C1.NEV"];

        assert_eq!(placed_as_on_card(&card), card);
    }

    #[test]
    fn the_proxy_follows_its_original_over_midnight() {
        assert_eq!(
            placed(&[
                ("D/C1.NEV", "2026-12-06/A/C1.NEV"),
                ("D/C1.MP4", "2026-12-07/A/C1.MP4"),
            ]),
            ["2026-12-06/A/C1.NEV", "2026-12-06/A/Proxy/C1.MP4"]
        );
    }

    /// Resolve compares names as the file system does: the proxy takes the original's.
    #[test]
    fn the_proxy_takes_the_spelling_of_its_original() {
        assert_eq!(
            placed_as_on_card(&["DSC_1.NEV", "dsc_1.mp4"]),
            ["DSC_1.NEV", "Proxy/DSC_1.mp4"]
        );
    }
}
