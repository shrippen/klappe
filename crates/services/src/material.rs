//! The material management of a project (D-68, stage 1b): sources, their recordings, roles and
//! suggestions. Material is not part of `Project` and not of `save`: each call here reads and
//! writes the source's catalogue (`material/<source>.yaml`) at once.
//!
//! ```text
//! Session::materials() -> Materials ──► store: catalogues (bytes), quellen.yaml, scan, probe
//!                              └──────► material: parse, refresh, suggest, accept
//! ```
//!
//! A change is written when it is made; only sorting files into folders can be undone (arrange.rs).

mod arrange;
mod arrange_view;
mod listing;
mod offload;
mod problem;
mod resolve;
mod rows;
mod scan;
mod text;
mod view;

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use klappe_material::{Catalog, FileInfo, MaterialError, Source};
use klappe_model::{random_id, Project};
use klappe_store::{MoveLog, SourcePaths};

pub use arrange::{
    CopyCount, CopyMiss, CopyReport, CopyRequest, CopyWatch, ListReport, MissReason, OnFile,
    SortOptions, WaitingChange,
};
pub use arrange_view::{
    copied_text, copy_progress_text, list_progress_text, list_warning, sorted_text,
    undone_copy_text, unsorted_text, SortLine, SortPreview, SortRun, SortTemplate,
};
pub use klappe_material::{Assignment, MediaKind, Part, Proposal, ProxyPlace, Reason, RoleList};
pub use klappe_material::{Role as MaterialRole, Task as MaterialTask};
pub use klappe_store::Tool as ProbeTool;
pub use offload::{offload_text, waiting_text, Offload, Pending, Waiting};
pub use problem::MaterialProblem;
pub use rows::{CatalogueFault, FileRow, RecordingRow, SourceRow, SuggestionRow};
pub use text::{missing_tool_text, part_text, reason_text, role_name, task_name};
pub use view::MaterialView;

use crate::catalog::Language;
use crate::error::ServiceError;
use crate::set_data::SetData;
use listing::{Loaded, Names};
use resolve::Slates;

/// How often a folder is read again because the material changed meanwhile.
const RESCAN_TRIES: usize = 3;

/// The material of a source when the reading of its folder began.
struct Before {
    /// The source's folder: a copy changes it.
    folder: PathBuf,
    catalog: Catalog,
    runs: Vec<MoveLog>,
}

/// The material of one project folder on this machine.
#[derive(Debug)]
pub struct Materials {
    dir: PathBuf,
    sources_file: PathBuf,
    slates: Slates,
    names: Names,
    scenes: Vec<view::MaterialScene>,
    /// The data sheet names the shooting days.
    set: SetData,
    /// What became of checksum lists, until `take_list_report`.
    list: RefCell<ListReport>,
    /// The copy the last undo left, until `take_copy_left`.
    left: RefCell<Option<PathBuf>>,
}

impl Materials {
    /// `dir` is the project folder, `sources_file` the machine's `quellen.yaml`; the project
    /// gives the scenes and shots a slate is resolved against.
    pub fn new(dir: &Path, sources_file: &Path, project: &Project) -> Self {
        let config = sources_file.parent().unwrap_or(Path::new(""));

        Materials {
            dir: dir.to_path_buf(),
            sources_file: sources_file.to_path_buf(),
            slates: Slates::of(project),
            names: Names::of(project),
            scenes: view::scenes_of(project),
            set: SetData::new(dir, config, project),
            list: RefCell::default(),
            left: RefCell::default(),
        }
    }

    /// Names each scene to assign to by the number it is shown with; `shown` gives it by
    /// scene id, with the heading.
    pub(crate) fn show_numbers(&mut self, shown: impl Fn(&str) -> Option<(String, String)>) {
        for scene in &mut self.scenes {
            let Some((number, heading)) = shown(&scene.id) else {
                continue;
            };
            scene.label = view::scene_label(&number, &heading);
            scene.shown = number;
        }
    }

    /// Adds a source named `name` for `folder` on this machine; returns its id. Nothing is
    /// scanned yet (`rescan`).
    pub fn add_source(&self, name: &str, folder: &Path) -> Result<String, ServiceError> {
        let taken: Vec<String> = klappe_store::read_catalogs(&self.dir)?
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let id = loop {
            let id = random_id();
            if !taken.contains(&id) {
                break id;
            }
        };

        let mut paths = self.paths()?;
        paths.insert(id.clone(), folder.to_path_buf());
        klappe_store::write_source_paths(&self.sources_file, &paths)?;
        self.save(&Catalog::new(Source {
            id: id.clone(),
            name: name.to_string(),
        }))?;

        Ok(id)
    }

    /// The roles and tasks recordings can have.
    pub fn roles(&self) -> RoleList {
        roles()
    }

    /// The sources of the project, by name.
    pub fn sources(&self) -> Result<Vec<SourceRow>, ServiceError> {
        let paths = self.paths()?;
        let mut rows = Vec::new();
        // One catalogue that cannot be read hides only its own source.
        for (id, bytes) in klappe_store::read_catalogs(&self.dir)? {
            let path = paths.get(&id);
            match Catalog::from_yaml(&String::from_utf8_lossy(&bytes)) {
                Ok(catalog) => rows.push(SourceRow::of(&catalog, paths.get(&catalog.source.id))),
                Err(err) => rows.push(SourceRow::unreadable(&id, path, fault_of(&err))),
            }
        }
        rows.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(rows)
    }

    /// What the window shows: the sources and, of the source `source` (the first when it is
    /// empty or unknown), its filters and recordings, worded in `language`.
    pub fn view(&self, language: Language, source: &str) -> Result<MaterialView, ServiceError> {
        let sources = self.sources()?;
        let current = sources
            .iter()
            .find(|row| row.id == source)
            .or(sources.first())
            .map(|row| self.load(&row.id))
            .transpose()?;
        let roles = roles();
        let context = view::Context {
            language,
            roles: &roles,
            scenes: &self.scenes,
        };

        let here = sources
            .iter()
            .find(|row| Some(&row.id) == current.as_ref().map(|c| &c.source.id))
            .is_some_and(|row| row.path.is_some());
        let last = match &current {
            // A log that cannot be read costs the undo, not the view; the undo says why.
            Some(catalog) if here => self.last_sort(&catalog.source.id).ok().flatten(),
            _ => None,
        };

        Ok(view::build(
            &context,
            &sources,
            current.as_ref(),
            last.as_ref(),
        ))
    }

    /// Every source with its recordings and the project's characters as YAML, for other
    /// programs (`klappe-cli material`). Read-only.
    pub fn listing_yaml(&self) -> Result<String, ServiceError> {
        let paths = self.paths()?;
        let mut sources = Vec::new();
        // One catalogue that cannot be read is listed empty with its fault; the others stay.
        for (id, bytes) in klappe_store::read_catalogs(&self.dir)? {
            let folder = paths.get(&id).cloned();
            let (catalog, fault) = match Catalog::from_yaml(&String::from_utf8_lossy(&bytes)) {
                Ok(catalog) => (catalog, None),
                Err(err) => (empty_catalog(&id), Some(fault_of(&err))),
            };
            sources.push(Loaded {
                catalog,
                folder,
                fault,
            });
        }
        sources.sort_by(|a, b| a.catalog.source.name.cmp(&b.catalog.source.name));

        listing::yaml(sources, &roles(), &self.names, jiff::Timestamp::now())
    }

    /// Reads the source's folder again and brings the catalogue up to date. Returns the
    /// programs that are not installed, so the surface can say what gets thinner. A sorting that
    /// was cut off ends first (`take_list_report`).
    pub fn rescan(&self, id: &str) -> Result<Vec<ProbeTool>, ServiceError> {
        self.load(id)?;
        self.folder(id)?;
        for _ in 0..RESCAN_TRIES {
            // A sorting that was cut off first: its files would read as gone and as new.
            self.settle(id)?;
            let before = Before {
                folder: self.folder(id)?,
                catalog: self.load(id)?,
                runs: self.open_runs(id)?,
            };
            let (files, missing) = read_folder(&before.folder)?;
            if self.keep_scan(id, &before, files)? {
                return Ok(missing);
            }
        }

        Err(MaterialProblem::MovingElsewhere.into())
    }

    /// Saves what a reading of the folder found, if the material is still as `before`:
    /// another window may have sorted files meanwhile, and the old paths would undo that. A run
    /// that was open before, its files gone, is no change. `false` when
    /// the folder has to be read again.
    fn keep_scan(
        &self,
        id: &str,
        before: &Before,
        files: Vec<FileInfo>,
    ) -> Result<bool, ServiceError> {
        let _lock = self.lock()?;
        if self.folder(id)? != before.folder
            || self.load(id)? != before.catalog
            || self.open_runs(id)? != before.runs
        {
            return Ok(false);
        }

        // A clash of two random ids is as unlikely as with scenes: not checked.
        let catalog = klappe_material::refresh(&before.catalog, files, &mut random_id);
        self.save(&catalog)?;

        Ok(true)
    }

    /// The recordings of a source with their files and current suggestions.
    pub fn recordings(&self, id: &str) -> Result<Vec<RecordingRow>, ServiceError> {
        let catalog = self.load(id)?;

        Ok(rows::recordings(&catalog, &roles()))
    }

    /// Takes the suggestion `key` of a recording. A slate that names a scene or shot the
    /// project lacks is refused and stays a suggestion.
    pub fn accept(&self, id: &str, recording: &str, key: &str) -> Result<(), ServiceError> {
        let mut catalog = self.load(id)?;
        resolve::accept(&mut catalog, &roles(), &self.slates, recording, key)?;

        self.save(&catalog)
    }

    /// Turns the suggestion `key` down for good.
    pub fn reject(&self, id: &str, recording: &str, key: &str) -> Result<(), ServiceError> {
        let mut catalog = self.load(id)?;
        klappe_material::reject(&mut catalog, recording, key)?;

        self.save(&catalog)
    }

    /// Sets the role of a recording, or clears it.
    pub fn set_role(
        &self,
        id: &str,
        recording: &str,
        role: Option<&str>,
    ) -> Result<(), ServiceError> {
        if let Some(role) = role.filter(|r| !roles().roles.iter().any(|known| known.id == *r)) {
            return Err(MaterialProblem::NoRole(role.to_string()).into());
        }
        let mut catalog = self.load(id)?;
        resolve::recording_mut(&mut catalog, recording)?.role = role.map(str::to_string);

        self.save(&catalog)
    }

    /// Sets where a recording belongs; the scene and shot must exist in the project.
    pub fn set_assignment(
        &self,
        id: &str,
        recording: &str,
        assigned: Assignment,
    ) -> Result<(), ServiceError> {
        self.slates
            .check(assigned.scene.as_deref(), assigned.shot.as_deref())?;
        let mut catalog = self.load(id)?;
        resolve::recording_mut(&mut catalog, recording)?.assigned = assigned;

        self.save(&catalog)
    }

    /// Sets scene, shot and take of a recording, as `set_assignment` checks them, and keeps its
    /// day, splat and location.
    pub fn set_slate(
        &self,
        id: &str,
        recording: &str,
        scene: Option<&str>,
        shot: Option<&str>,
        take: Option<u32>,
    ) -> Result<(), ServiceError> {
        let mut assigned = resolve::recording_mut(&mut self.load(id)?, recording)?
            .assigned
            .clone();
        assigned.scene = scene.map(str::to_string);
        assigned.shot = shot.map(str::to_string);
        assigned.take = take;

        self.set_assignment(id, recording, assigned)
    }

    /// Gives up a file the scan did not find: out of its recording and the catalogue.
    pub fn forget_file(&self, id: &str, path: &str) -> Result<(), ServiceError> {
        let mut catalog = self.load(id)?;
        if !catalog.missing.iter().any(|p| p == path) {
            return Err(MaterialProblem::NotMissing(path.to_string()).into());
        }
        catalog.forget(path);

        self.save(&catalog)
    }

    fn paths(&self) -> Result<SourcePaths, ServiceError> {
        Ok(klappe_store::read_source_paths(&self.sources_file)?)
    }

    /// The source's folder on this machine.
    fn folder(&self, id: &str) -> Result<PathBuf, ServiceError> {
        let folder = self.paths()?.remove(id);

        Ok(folder.ok_or_else(|| MaterialProblem::SourceNotHere(id.to_string()))?)
    }

    fn load(&self, id: &str) -> Result<Catalog, ServiceError> {
        let found = klappe_store::read_catalogs(&self.dir)?
            .into_iter()
            .find(|(source, _)| source == id);
        let (_, bytes) = found.ok_or_else(|| MaterialProblem::NoSource(id.to_string()))?;

        parse(&bytes)
    }

    fn save(&self, catalog: &Catalog) -> Result<(), ServiceError> {
        let text = catalog.to_yaml()?;

        Ok(klappe_store::write_catalog(
            &self.dir,
            &catalog.source.id,
            text.as_bytes(),
        )?)
    }
}

/// The files of a source's folder with their metadata, and the programs that are missing.
fn read_folder(root: &Path) -> Result<(Vec<FileInfo>, Vec<ProbeTool>), ServiceError> {
    let scanned = klappe_store::scan_folder(root)?;
    let probe = klappe_store::probe_folder(root, &scan::is_av);
    let files = scanned
        .iter()
        .map(|s| scan::file_info(s, probe.files.get(&s.path)))
        .collect();

    Ok((files, probe.missing))
}

/// The roles in use: the built-in list (a project's own list follows with D-68 M2).
fn roles() -> RoleList {
    RoleList::standard()
}

/// Why a catalogue could not be read: a newer Klappe wrote it, or it is broken.
fn fault_of(err: &MaterialError) -> CatalogueFault {
    match err {
        MaterialError::NewerSchema { .. } => CatalogueFault::Newer,
        _ => CatalogueFault::Broken,
    }
}

/// The empty catalogue that stands for one that could not be read, named by its id.
fn empty_catalog(id: &str) -> Catalog {
    Catalog::new(Source {
        id: id.to_string(),
        name: id.to_string(),
    })
}

fn parse(bytes: &[u8]) -> Result<Catalog, ServiceError> {
    Ok(Catalog::from_yaml(&String::from_utf8_lossy(bytes))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Another window sorted while this one read the folder: the reading is of before.
    #[test]
    fn a_reading_of_before_is_not_kept() {
        let root = std::env::temp_dir().join(format!("klappe-keep-scan-{}", random_id()));
        std::fs::create_dir_all(root.join("project")).unwrap();
        std::fs::create_dir_all(root.join("card/A")).unwrap();
        std::fs::write(root.join("card/A/T1.WAV"), "one").unwrap();
        let project = Project::new("Test");
        let config = root.join("config/quellen.yaml");
        let materials = Materials::new(&root.join("project"), &config, &project);
        let id = materials.add_source("Karte", &root.join("card")).unwrap();
        materials.rescan(&id).unwrap();

        let as_is = |catalog: &Catalog| Before {
            folder: root.join("card"),
            catalog: catalog.clone(),
            runs: Vec::new(),
        };
        let old = materials.load(&id).unwrap();
        let (files, _) = read_folder(&root.join("card")).unwrap();
        let mut sorted = old.clone();
        sorted.relocate(&[klappe_material::PathChange {
            from: "A/T1.WAV".into(),
            to: "B/T1.WAV".into(),
        }]);
        materials.save(&sorted).unwrap();

        assert!(!materials
            .keep_scan(&id, &as_is(&old), files.clone())
            .unwrap());
        assert_eq!(materials.load(&id).unwrap(), sorted);
        assert!(materials.keep_scan(&id, &as_is(&sorted), files).unwrap());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
