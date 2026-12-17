//! Bring a catalog up to date with a new scan.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::catalog::Catalog;
use crate::file::FileInfo;
use crate::group::{group, Group, GroupRules};
use crate::recording::{Part, Recording, Version};

/// Merge a scan into `old`.
///
/// Recordings keep id, role, assignment and rejected suggestions. A new file whose stem, chapter
/// or series belongs to a recording joins it; a recording the user set nothing on joins it too
/// when the new file links them (DSC_2 between DSC_1 and DSC_3); other new files become
/// recordings. A file that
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
        let mut holders: Vec<usize> = Vec::new();
        // The original's recording is the home, not that of a proxy or sidecar whose path
        // sorts first.
        let (beside, originals): (Vec<_>, Vec<_>) = group
            .iter()
            .partition(|v| matches!(v.part, Part::Proxy | Part::Sidecar));
        for at in originals
            .iter()
            .chain(&beside)
            .filter_map(|v| index.get(&v.path))
        {
            if !holders.contains(at) {
                holders.push(*at);
            }
        }
        let Some(&home) = holders.first() else {
            let id = new_id();
            let at = recordings.len();
            for version in &group {
                index.insert(version.path.clone(), at);
            }
            recordings.push(Recording::new(id, group));
            continue;
        };

        // A recording the user set nothing on, all of whose files are in the group (a filled
        // gap of a series), gives them up; one the user touched stays apart.
        for &other in &holders[1..] {
            let inside = recordings[other]
                .files
                .iter()
                .all(|f| group.iter().any(|v| v.path == f.path));
            if inside && untouched(&recordings[other]) {
                for version in std::mem::take(&mut recordings[other].files) {
                    index.remove(&version.path);
                }
                let (gone, kept) = (recordings[other].id.clone(), recordings[home].id.clone());
                move_witnesses(recordings, &gone, &kept);
            }
        }
        let added = join(&mut recordings[home], group, &index);
        for path in added {
            index.insert(path, home);
        }
    }
    recordings.retain(|r| !r.files.is_empty());
}

/// The witnesses of recording `gone` become witnesses of `kept`, which took its files in.
fn move_witnesses(recordings: &mut [Recording], gone: &str, kept: &str) {
    for recording in recordings {
        if recording.witness_of.as_deref() != Some(gone) {
            continue;
        }
        // No recording witnesses itself.
        recording.witness_of = (recording.id != kept).then(|| kept.to_string());
    }
}

/// Nothing set by the user: no role, assignment, witness or rejected suggestion.
fn untouched(recording: &Recording) -> bool {
    recording.role.is_none()
        && recording.assigned == Default::default()
        && recording.witness_of.is_none()
        && recording.rejected.is_empty()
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
