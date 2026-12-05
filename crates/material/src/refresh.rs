//! Bring a catalog up to date with a new scan.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::catalog::Catalog;
use crate::file::FileInfo;
use crate::group::{group, Group, GroupRules};
use crate::recording::{Recording, Version};

/// Merge a scan into `old`.
///
/// Recordings keep id, role, assignment and rejected suggestions. A new file whose stem, chapter
/// or series belongs to a recording joins it; other new files become recordings. A file that
/// vanished is listed in `missing` and stays in its recording until the caller removes it.
/// Running it twice on the same scan changes nothing the second time.
pub fn refresh(
    old: &Catalog,
    scanned: Vec<FileInfo>,
    new_id: &mut dyn FnMut() -> String,
) -> Catalog {
    let mut catalog = old.clone();
    let recorded: HashSet<&str> = old
        .recordings
        .iter()
        .flat_map(|r| r.files.iter().map(|v| v.path.as_str()))
        .collect();
    let present: HashSet<&str> = scanned.iter().map(|f| f.path.as_str()).collect();

    // Vanished files stay in `files` so grouping still sees them.
    let gone: Vec<FileInfo> = old
        .files
        .iter()
        .filter(|f| recorded.contains(f.path.as_str()) && !present.contains(f.path.as_str()))
        .cloned()
        .collect();
    catalog.missing = recorded
        .iter()
        .filter(|p| !present.contains(*p))
        .map(|p| p.to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let mut files = scanned;
    files.extend(gone);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files.dedup_by(|b, a| a.path == b.path);

    let groups = group(&files, &GroupRules::default());
    catalog.files = files;
    place(&mut catalog.recordings, groups, new_id);
    catalog
}

/// Put each group into the recording that holds one of its files, or into a new one.
fn place(recordings: &mut Vec<Recording>, groups: Vec<Group>, new_id: &mut dyn FnMut() -> String) {
    let mut index: HashMap<String, usize> = HashMap::new();
    for (i, recording) in recordings.iter().enumerate() {
        for version in &recording.files {
            index.insert(version.path.clone(), i);
        }
    }

    for group in groups {
        let home = group.iter().find_map(|v| index.get(&v.path)).copied();
        let Some(home) = home else {
            let id = new_id();
            let at = recordings.len();
            for version in &group {
                index.insert(version.path.clone(), at);
            }
            recordings.push(Recording::new(id, group));
            continue;
        };

        let added = join(&mut recordings[home], group, &index);
        for path in added {
            index.insert(path, home);
        }
    }
}

/// Add the unknown files of `group` to `recording`; returns their paths. When something joined,
/// the parts of the files already there follow the group (a lone image becomes a frame).
fn join(recording: &mut Recording, group: Group, index: &HashMap<String, usize>) -> Vec<String> {
    let fresh: Vec<Version> = group
        .iter()
        .filter(|v| !index.contains_key(&v.path))
        .cloned()
        .collect();
    if fresh.is_empty() {
        return Vec::new();
    }

    for version in &mut recording.files {
        if let Some(same) = group.iter().find(|v| v.path == version.path) {
            version.part = same.part;
        }
    }
    let paths = fresh.iter().map(|v| v.path.clone()).collect();
    recording.files.extend(fresh);
    paths
}
