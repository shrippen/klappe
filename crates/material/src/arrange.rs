//! Sorting the files of a source into folders (D-68, M4): what would move where, and what
//! stays and why. Nothing is moved here.
//!
//! ```text
//! recording ─► template.folder(values) ─► DT01/Hauptshot
//!   A001/C1.NEV        ─► DT01/Hauptshot/C1.NEV
//!   A001/C1.MP4 (proxy) ─► DT01/Hauptshot/Proxy/C1.MP4   on request, for DaVinci Resolve
//! ```
//!
//! A recording moves whole or not at all. Two recordings never come to lie side by side under
//! one name (`C0001` of two cards): the next reading would take them for one.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::catalog::Catalog;
use crate::file::{split_name, split_path};
use crate::group::{CONTAINER_EXT, PROXY_DIR, PROXY_FOLDER};
use crate::recording::{Part, Recording};
use crate::template::{FolderTemplate, Placeholder};

/// Where camera proxies go.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProxyPlace {
    /// With their original, as they lie now.
    #[default]
    AsTheyLie,
    /// In a folder `Proxy` beside the original, where DaVinci Resolve looks for them.
    Subfolder,
}

/// One file's old and new path below the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathChange {
    pub from: String,
    pub to: String,
}

/// Why a recording stays where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stay {
    /// The template asks for what the recording does not have.
    Lacks(Vec<Placeholder>),
    /// This file of it was gone at the last reading.
    Missing(String),
    /// Another recording has this name there.
    Taken(String),
    /// Another program is reading it.
    InUse,
}

/// What sorting would do; a recording that is in its place already is in neither list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arrangement {
    pub moves: Vec<PathChange>,
    /// Recording id and reason.
    pub stays: Vec<(String, Stay)>,
}

/// What sorting goes by.
pub struct ArrangeRules<'a> {
    pub template: &'a FolderTemplate,
    pub proxies: ProxyPlace,
    /// The value of a placeholder for a recording; `None` when it has none. `Folder` is not asked.
    pub value: &'a dyn Fn(&Recording, Placeholder) -> Option<String>,
    /// Ids of recordings another program is reading.
    pub in_use: &'a HashSet<String>,
}

impl fmt::Debug for ArrangeRules<'_> {
    /// Without `value`, a function.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ArrangeRules")
            .field("template", self.template)
            .field("proxies", &self.proxies)
            .field("in_use", self.in_use)
            .finish_non_exhaustive()
    }
}

/// Folder (without a proxy folder at its end) and stem, in lower case: what makes two files one
/// recording, also on a disk that does not tell `A` from `a`.
type Spot = (String, String);

/// Plans the sorting of every recording in `catalog`.
pub fn arrange(catalog: &Catalog, rules: &ArrangeRules) -> Arrangement {
    let mut taken: HashMap<Spot, &str> = HashMap::new();
    for recording in &catalog.recordings {
        for version in &recording.files {
            taken.insert(spot(&version.path), &recording.id);
        }
    }

    let mut plan = Arrangement::default();
    for recording in &catalog.recordings {
        let changes = match changes(catalog, rules, recording) {
            Ok(changes) if changes.is_empty() => continue,
            Ok(changes) => changes,
            Err(stay) => {
                plan.stays.push((recording.id.clone(), stay));
                continue;
            }
        };
        let clash = clash(&taken, recording, &changes);
        if let Some(path) = clash {
            plan.stays.push((recording.id.clone(), Stay::Taken(path)));
            continue;
        }
        for change in &changes {
            taken.insert(spot(&change.to), &recording.id);
        }
        plan.moves.extend(changes);
    }

    plan
}

/// The files of `recording` that change their path, or why it stays.
fn changes(
    catalog: &Catalog,
    rules: &ArrangeRules,
    recording: &Recording,
) -> Result<Vec<PathChange>, Stay> {
    if rules.in_use.contains(&recording.id) {
        return Err(Stay::InUse);
    }
    let gone = recording
        .files
        .iter()
        .find(|v| catalog.missing.contains(&v.path));
    if let Some(version) = gone {
        return Err(Stay::Missing(version.path.clone()));
    }

    let main = recording
        .files
        .iter()
        .find(|v| !matches!(v.part, Part::Proxy | Part::Sidecar))
        .or(recording.files.first());
    let Some(main) = main else {
        return Ok(Vec::new());
    };
    let home = split_path(&main.path).0;
    let value = |placeholder| match placeholder {
        Placeholder::Folder => Some(home.to_string()),
        other => (rules.value)(recording, other).filter(|v| !v.trim().is_empty()),
    };
    let folder = rules.template.folder(&value).map_err(Stay::Lacks)?;

    let mut changes = Vec::new();
    for version in &recording.files {
        let (dir, name) = split_path(&version.path);
        let (_, ext) = split_name(name);
        let is_clip = CONTAINER_EXT.contains(&ext.to_lowercase().as_str());
        let to = if rules.proxies == ProxyPlace::Subfolder && version.part == Part::Proxy && is_clip
        {
            // Resolve compares names letter by letter: the proxy takes its original's.
            let stem = original_stem(recording, split_name(name).0);
            join(&[&folder, PROXY_FOLDER, &format!("{stem}.{ext}")])
        } else {
            let sub = proxy_folder(dir).filter(|(above, _)| *above == home);
            join(&[&folder, sub.map_or("", |(_, name)| name), name])
        };
        // Only another spelling is no move: some disks hold both for one.
        if to.to_lowercase() != version.path.to_lowercase() {
            changes.push(PathChange {
                from: version.path.clone(),
                to,
            });
        }
    }

    Ok(changes)
}

/// The stem of the original the proxy `stem` belongs to, spelled as there; a recording of
/// several chapters has one for each. Without such an original the proxy keeps its own.
fn original_stem<'a>(recording: &'a Recording, stem: &'a str) -> &'a str {
    recording
        .files
        .iter()
        .filter(|v| !matches!(v.part, Part::Proxy | Part::Sidecar))
        .map(|v| split_name(split_path(&v.path).1).0)
        .find(|original| original.to_lowercase() == stem.to_lowercase())
        .unwrap_or(stem)
}

/// The path of the first change that leads to a name another recording has, or that two files
/// of this one would share.
fn clash(
    taken: &HashMap<Spot, &str>,
    recording: &Recording,
    changes: &[PathChange],
) -> Option<String> {
    let own: HashSet<String> = recording
        .files
        .iter()
        .map(|v| v.path.to_lowercase())
        .collect();
    let mut new = HashSet::new();

    changes
        .iter()
        .find(|change| {
            let to = change.to.to_lowercase();
            let other = taken
                .get(&spot(&change.to))
                .is_some_and(|id| *id != recording.id);
            other || own.contains(&to) || !new.insert(to)
        })
        .map(|change| change.to.clone())
}

fn spot(path: &str) -> Spot {
    let (dir, name) = split_path(path);
    let dir = proxy_folder(dir).map_or(dir, |(above, _)| above);

    (dir.to_lowercase(), split_name(name).0.to_lowercase())
}

/// `a/Proxy` becomes (`a`, `Proxy`); `None` for a folder that holds no proxies.
fn proxy_folder(dir: &str) -> Option<(&str, &str)> {
    let (above, name) = split_path(dir);

    name.eq_ignore_ascii_case(PROXY_DIR)
        .then_some((above, name))
}

/// The parts that are not empty, with `/` between.
fn join(parts: &[&str]) -> String {
    let parts: Vec<&str> = parts.iter().copied().filter(|p| !p.is_empty()).collect();

    parts.join("/")
}

impl Catalog {
    /// Gives moved files their new paths, in the scan, among the missing and in their
    /// recordings. A path the catalogue does not have is passed over, so doing it twice is fine.
    pub fn relocate(&mut self, moved: &[PathChange]) {
        let new: HashMap<&str, &str> = moved
            .iter()
            .map(|c| (c.from.as_str(), c.to.as_str()))
            .collect();
        let change = |path: &mut String| {
            if let Some(to) = new.get(path.as_str()) {
                *path = to.to_string();
            }
        };

        self.files.iter_mut().for_each(|f| change(&mut f.path));
        self.files.sort_by(|a, b| a.path.cmp(&b.path));
        self.missing.iter_mut().for_each(change);
        self.missing.sort();
        for recording in &mut self.recordings {
            recording.files.iter_mut().for_each(|v| change(&mut v.path));
        }
    }
}
