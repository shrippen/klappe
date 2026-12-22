//! Sorting a source onto another drive (D-80, 6): every file is copied and proven, then the
//! source is the copy. The old folder is only read; it is never changed or deleted.
//!
//! The writes, in their order:
//!
//! ```text
//! 1  target/…           each file: part file, sync, read back, then its name   source untouched
//! 2  …/kopie-….yaml     state: switching    only once every file is proven
//! 3  quellen.yaml       the source is the new folder
//! 4  material/<id>.yaml the catalogue names the new paths
//! 5  …/kopie-….yaml     state: listing      from here on never taken back
//! 6  target/ascmhl/     the checksum list, if one came along, names them too
//! 7  …/kopie-….yaml     state: done
//!
//! undo  state: undoing ─► quellen.yaml ─► catalogue ─► log removed     the copy stays
//! ```
//!
//! Step 2 waits for a look at every file in the target once more, in the folder the run began
//! with. Cut off before 2: nothing changed; a new run finds the finished files by their
//! content. A failed step 3 or 4 goes back to the old folder.
//!
//! `end_open_copy` ends what was cut off, before anything reads or moves files. Undoing: the
//! rest, each step once or again alike. Switching, cut off between 2 and 5:
//!
//! ```text
//! new folder holds every file (name, size) ─► steps 3 to 7
//! else, old folder holds every one         ─► undo; `ListReport::taken_back` says so
//! else (e.g. both drives out)              ─► the log waits
//! ```
//!
//! System files (`.DS_Store`, …) count neither here nor for an undo.
//!
//! Listing: with the new folder here, 6 and 7, whatever it lacks; else the log waits.
//!
//! While a log waits, the source is not read, sorted or copied: the log's paths are those of
//! now, and folder and catalogue may not belong together.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use klappe_material::{Catalog, PathChange};
use klappe_mhl::Renamed;
use klappe_store::{
    CopiedFile, CopyFault, CopyJob, CopyLog, CopyPlan, CopyState, FileMove, FolderId, SourceTree,
    Spelling, TreeFile,
};

use super::{continue_list, is_here, plan_key, ListReport, OnFile, SortOptions};
use crate::catalog::Language;
use crate::error::ServiceError;
use crate::material::{MaterialProblem, Materials};

/// The names of macOS' and Windows' own files.
const SYSTEM_FILES: [&str; 2] = [".DS_Store", "Thumbs.db"];
/// macOS keeps what a drive cannot hold of `x` in `._x`.
const APPLE_DOUBLE: &str = "._";

/// What to copy, as the user saw it.
#[derive(Debug, Clone)]
pub struct CopyRequest {
    pub source: String,
    pub options: SortOptions,
    /// `SortPreview::plan`: when the plan is another one by now, nothing is copied.
    pub shown: String,
    pub target: PathBuf,
}

/// How far a copy is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CopyCount {
    pub files: usize,
    pub all_files: usize,
    pub bytes: u64,
    pub all_bytes: u64,
}

/// What the caller holds of a running copy.
pub struct CopyWatch<'a> {
    /// Set to stop before the source changes.
    pub cancel: &'a AtomicBool,
    pub on_count: &'a mut dyn FnMut(CopyCount),
    /// Called while the checksum list is continued.
    pub on_file: OnFile<'a>,
}

impl std::fmt::Debug for CopyWatch<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CopyWatch").finish_non_exhaustive()
    }
}

/// A copy that became the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyReport {
    pub files: usize,
    pub old_folder: PathBuf,
    pub new_folder: PathBuf,
    /// Links and special files, which are not copied.
    pub left_out: Vec<String>,
}

/// A change of folder that cannot end yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingChange {
    pub old_folder: PathBuf,
    pub new_folder: PathBuf,
    /// One file the new folder lacks, or that folder when it is not there.
    pub missing: PathBuf,
    /// The same of the old folder, while its return would still take the change back.
    pub lost: Option<PathBuf>,
}

impl WaitingChange {
    fn of(log: CopyLog) -> Self {
        let missing = lacking(&log.new_folder, first_missing(&log));
        // Once switched, only the new folder counts.
        let lost = (log.state == CopyState::Switching).then(|| {
            let file = first_lost(&log.old_folder, &log.files);
            lacking(&log.old_folder, file.map(|f| f.path.as_str()))
        });

        WaitingChange {
            missing,
            lost,
            old_folder: log.old_folder,
            new_folder: log.new_folder,
        }
    }
}

/// Why a file keeps the source from changing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MissReason {
    /// The catalogue has it, the folder does not.
    Gone,
    /// The source changed while it was copied.
    Changed,
    /// Another file is at its place in the target.
    Taken,
    Differs,
    Unlisted,
    /// Proven, then gone from the target or another by the end.
    Lost,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyMiss {
    pub path: String,
    pub reason: MissReason,
}

impl CopyMiss {
    fn new(path: &str, reason: MissReason) -> Self {
        CopyMiss {
            path: path.to_string(),
            reason,
        }
    }
}

impl Materials {
    /// Copies every file of a source into `target`, the recordings where the template puts
    /// them, and makes the copy the source. Nothing changes unless every file is proven.
    pub fn copy_source(
        &self,
        language: Language,
        request: &CopyRequest,
        watch: CopyWatch,
    ) -> Result<CopyReport, ServiceError> {
        let id = &request.source;
        let _lock = self.lock()?;
        self.end_open_runs(id, watch.on_file)?;
        self.check_waiting(id)?;
        self.check_target(id, &request.target)?;

        let root = self.folder(id)?;
        let planned = self.plan_sort(language, id, &request.options)?;
        if plan_key(&planned.plan.moves) != request.shown {
            return Err(MaterialProblem::PlanChanged.into());
        }
        klappe_store::write_sort_settings(&self.dir, &request.options.settings())?;
        let proof = Proof {
            root: &root,
            target: &request.target,
            moves: &planned.plan.moves,
            begun: klappe_store::folder_id(&request.target),
        };
        let proven = proof.run(&planned.catalog, watch.cancel, watch.on_count)?;

        let log = CopyLog::new(id, &self.device()?, proof.plan(&proven));
        klappe_store::write_copy_log(&self.dir, &log)?;
        self.switch_or_stay(&log)?;
        // One given up just before is no news now: the source is at the new folder.
        self.list.borrow_mut().taken_back = None;
        self.list.borrow_mut().add(ListReport {
            fault: proven.list_fault,
            ..ListReport::default()
        });
        self.end_switched(log, watch.on_file)?;

        Ok(CopyReport {
            files: proven.tree.files.len(),
            old_folder: root,
            new_folder: request.target.clone(),
            left_out: proven.tree.left_out,
        })
    }

    /// The new folder left by the last undo of a copy, since the last time asked.
    pub fn take_copy_left(&self) -> Option<PathBuf> {
        self.left.take()
    }

    /// Refuses a target that is no folder, or one with this or another source in or around it.
    pub(in crate::material) fn check_target(
        &self,
        id: &str,
        target: &Path,
    ) -> Result<(), ServiceError> {
        if !target.is_absolute() || !target.is_dir() {
            return Err(MaterialProblem::TargetNoFolder.into());
        }
        // The source itself first: the clearer word when both overlap.
        let own = self.paths()?.remove(id);
        if own.is_some_and(|own| klappe_store::folders_overlap(&own, target)) {
            return Err(MaterialProblem::TargetInSource.into());
        }

        self.check_others(id, target)
    }

    /// Refuses a folder with another source in or around it.
    fn check_others(&self, id: &str, folder: &Path) -> Result<(), ServiceError> {
        let paths = self.paths()?;
        let used = paths
            .iter()
            .find(|(other, used)| *other != id && klappe_store::folders_overlap(used, folder));

        match used {
            Some((_, used)) => {
                Err(MaterialProblem::TargetIsSource(used.display().to_string()).into())
            }
            None => Ok(()),
        }
    }

    /// The copies of this machine that did not end.
    pub(super) fn open_copies(&self, id: &str) -> Result<Vec<CopyLog>, ServiceError> {
        let mut logs = klappe_store::read_copy_logs(&self.dir, id)?;
        logs.retain(|log| log.state != CopyState::Done);
        if logs.is_empty() {
            return Ok(logs);
        }
        let device = self.device()?;
        logs.retain(|log| log.device == device);

        Ok(logs)
    }

    /// Refuses source `id` while a change of its folder waits, once `end_open_runs` did what it
    /// could.
    pub(super) fn check_waiting(&self, id: &str) -> Result<(), ServiceError> {
        match self.open_copies(id)?.into_iter().next() {
            Some(log) => Err(MaterialProblem::ChangeWaits(Box::new(WaitingChange::of(log))).into()),
            None => Ok(()),
        }
    }

    /// Does the rest of a change of folder that was cut off. Needs the lock.
    pub(super) fn end_open_copy(&self, log: CopyLog, on_file: OnFile) -> Result<(), ServiceError> {
        match log.state {
            CopyState::Switching if all_arrived(&log) => {
                self.switch(&log)?;
                self.end_switched(log, on_file)
            }
            CopyState::Switching if first_lost(&log.old_folder, &log.files).is_none() => {
                self.give_up(log)
            }
            // Neither folder is whole: to decide when one is.
            CopyState::Switching => Ok(()),
            CopyState::Listing => self.end_switched(log, on_file),
            CopyState::Undoing => self.end_undone(&log),
            CopyState::Done => Ok(()),
        }
    }

    /// Takes a change back whose new folder lacks files.
    fn give_up(&self, mut log: CopyLog) -> Result<(), ServiceError> {
        log.state = CopyState::Undoing;
        klappe_store::write_copy_log(&self.dir, &log)?;
        self.end_undone(&log)?;
        self.list.borrow_mut().add(ListReport {
            taken_back: Some(log.new_folder),
            ..ListReport::default()
        });

        Ok(())
    }

    /// The source becomes the new folder of `log`: `quellen.yaml`, then the catalogue.
    fn switch(&self, log: &CopyLog) -> Result<(), ServiceError> {
        self.point_at(&log.source, &log.new_folder)?;

        self.follow(&log.source, &log.moves, Direction::There)
    }

    /// `switch`; on a failure the source is the old folder again and the log is gone.
    fn switch_or_stay(&self, log: &CopyLog) -> Result<(), ServiceError> {
        let Err(error) = self.switch(log) else {
            return Ok(());
        };
        // Where even this fails, the log stays and the change is finished later.
        if self.point_at(&log.source, &log.old_folder).is_ok() {
            klappe_store::remove_copy_log(&self.dir, log)?;
        }

        Err(error)
    }

    fn point_at(&self, id: &str, folder: &Path) -> Result<(), ServiceError> {
        let mut paths = self.paths()?;
        paths.insert(id.to_string(), folder.to_path_buf());

        Ok(klappe_store::write_source_paths(
            &self.sources_file,
            &paths,
        )?)
    }

    fn follow(&self, id: &str, moves: &[FileMove], way: Direction) -> Result<(), ServiceError> {
        let changes: Vec<PathChange> = moves.iter().map(|step| way.change(step)).collect();
        let mut catalog = self.load(id)?;
        catalog.relocate(&changes);

        self.save(&catalog)
    }

    /// Marks the source as changed for good, continues the checksum list that came along and
    /// ends the log. With the new folder out, the log stays open for the list.
    fn end_switched(&self, mut log: CopyLog, on_file: OnFile) -> Result<(), ServiceError> {
        if log.state != CopyState::Listing {
            log.state = CopyState::Listing;
            klappe_store::write_copy_log(&self.dir, &log)?;
        }
        let root = &log.new_folder;
        let here = || -> Result<bool, ServiceError> {
            Ok(all_arrived(&log) || is_here(root, &self.load(&log.source)?))
        };
        if !log.moves.is_empty() && !here()? {
            return Ok(());
        }
        let renamed: Vec<Renamed> = log
            .moves
            .iter()
            .map(|step| Renamed {
                from: step.from.clone(),
                to: step.to.clone(),
            })
            .collect();
        let report = continue_list(root, &renamed, on_file);
        self.list.borrow_mut().add(report);

        log.state = CopyState::Done;
        Ok(klappe_store::write_copy_log(&self.dir, &log)?)
    }

    /// Takes a copy back: the source is the old folder again, the copy stays.
    pub(super) fn leave_copy(&self, mut log: CopyLog) -> Result<usize, ServiceError> {
        let id = log.source.clone();
        let old = log.old_folder.clone();
        if let Some(file) = first_lost(&old, &log.files) {
            let lost = old.join(&file.path).display().to_string();
            return Err(MaterialProblem::OldFolderGone(lost).into());
        }
        // It may have become another source meanwhile.
        self.check_others(&id, &old)?;
        if let Some(path) = taken_back(&self.load(&id)?, &log.moves) {
            return Err(MaterialProblem::PlaceTaken(path).into());
        }

        let was = log.state;
        log.state = CopyState::Undoing;
        klappe_store::write_copy_log(&self.dir, &log)?;
        if let Err(error) = self.end_undone(&log) {
            if self.point_at(&id, &log.new_folder).is_ok() {
                log.state = was;
                klappe_store::write_copy_log(&self.dir, &log)?;
            }
            return Err(error);
        }
        *self.left.borrow_mut() = Some(log.new_folder);

        Ok(log.files.len())
    }

    fn end_undone(&self, log: &CopyLog) -> Result<(), ServiceError> {
        self.point_at(&log.source, &log.old_folder)?;
        self.follow(&log.source, &log.moves, Direction::Back)?;

        Ok(klappe_store::remove_copy_log(&self.dir, log)?)
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    There,
    Back,
}

impl Direction {
    fn change(self, step: &FileMove) -> PathChange {
        let (from, to) = match self {
            Direction::There => (&step.from, &step.to),
            Direction::Back => (&step.to, &step.from),
        };

        PathChange {
            from: from.clone(),
            to: to.clone(),
        }
    }
}

/// What one run of copies goes by.
struct Proof<'a> {
    root: &'a Path,
    target: &'a Path,
    /// The files the template moves; all others keep their path.
    moves: &'a [PathChange],
    /// The folder at the target's path when the run began.
    begun: Option<FolderId>,
}

/// A source whose every file is proven at the target.
struct Proven {
    tree: SourceTree,
    /// The files whose path at the target is another, as the target spells it.
    moves: Vec<FileMove>,
    /// Why the checksum list could not be compared with.
    list_fault: Option<String>,
}

impl Proof<'_> {
    /// Copies every file and looks at the source once more; a file that failed, is gone or
    /// changed meanwhile is an error, as is a cancel.
    fn run(
        &self,
        catalog: &Catalog,
        cancel: &AtomicBool,
        on_count: &mut dyn FnMut(CopyCount),
    ) -> Result<Proven, ServiceError> {
        let tree = klappe_store::read_source_tree(self.root)?;
        if tree.files.is_empty() {
            return Err(MaterialProblem::NothingToCopy.into());
        }
        let mut list_fault = None;
        let listed = klappe_mhl::listed_hashes(self.root).unwrap_or_else(|error| {
            list_fault = Some(error.to_string());
            HashMap::new()
        });

        let mut misses = gone(catalog, &tree);
        self.copy_all(&tree, &listed, cancel, on_count, &mut misses)?;
        misses.extend(changed(&tree, &klappe_store::read_source_tree(self.root)?));
        if !misses.is_empty() {
            return Err(MaterialProblem::CopyFailed(misses).into());
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(MaterialProblem::CopyCancelled.into());
        }
        self.look_again(&tree)?;
        // Each new folder level up to the target, before the log relies on the files.
        klappe_store::sync_moves(self.target, &steps(&tree, self.moves));
        let mut spelling = Spelling::new(self.target);
        let moves = as_spelled(&steps(&tree, self.moves), |path| spelling.of(path))?;

        Ok(Proven {
            tree,
            moves,
            list_fault,
        })
    }

    /// The last look before the log: the folder the run began with still holds every file.
    fn look_again(&self, tree: &SourceTree) -> Result<(), ServiceError> {
        self.same_target()?;

        let lost: Vec<CopyMiss> = tree
            .files
            .iter()
            .zip(&steps(tree, self.moves))
            .filter(|(file, step)| !klappe_store::holds_file(self.target, &step.to, file.size))
            .map(|(_, step)| CopyMiss::new(&step.from, MissReason::Lost))
            .collect();
        match lost.is_empty() {
            true => Ok(()),
            false => Err(MaterialProblem::CopyFailed(lost).into()),
        }
    }

    /// Refuses another folder at the target's path, as the mount point an unplugged drive
    /// leaves: nothing is written there.
    fn same_target(&self) -> Result<(), MaterialProblem> {
        match self.begun.is_some() && klappe_store::folder_id(self.target) == self.begun {
            true => Ok(()),
            false => Err(MaterialProblem::TargetGone),
        }
    }

    fn plan(&self, proven: &Proven) -> CopyPlan {
        CopyPlan {
            old_folder: self.root.to_path_buf(),
            new_folder: self.target.to_path_buf(),
            moves: proven.moves.clone(),
            files: proven
                .tree
                .files
                .iter()
                .map(|f| CopiedFile {
                    path: f.path.clone(),
                    size: f.size,
                })
                .collect(),
        }
    }

    /// Copies every file; a failure is noted and the others go on, a cancel stops.
    fn copy_all(
        &self,
        tree: &SourceTree,
        listed: &HashMap<String, u128>,
        cancel: &AtomicBool,
        on_count: &mut dyn FnMut(CopyCount),
        misses: &mut Vec<CopyMiss>,
    ) -> Result<(), ServiceError> {
        let mut count = CopyCount {
            all_files: tree.files.len(),
            all_bytes: tree.files.iter().map(|f| f.size).sum(),
            ..CopyCount::default()
        };
        let mut places = HashSet::new();
        let mut before = 0;
        for (file, step) in tree.files.iter().zip(&steps(tree, self.moves)) {
            on_count(count);
            if !places.insert(step.to.clone()) {
                misses.push(CopyMiss::new(&step.from, MissReason::Taken));
                continue;
            }
            self.same_target()?;
            let job = CopyJob {
                source: self.root,
                target: self.target,
                step,
                listed: listed.get(&step.from).copied(),
                cancel,
            };
            let done = klappe_store::copy_checked(&job, &mut |read| {
                count.bytes += read;
                on_count(count);
            });
            before += file.size;
            count.bytes = before;
            let reason = match done {
                Ok(()) => {
                    count.files += 1;
                    continue;
                }
                Err(CopyFault::Cancelled) => return Err(MaterialProblem::CopyCancelled.into()),
                Err(CopyFault::TargetGone) => return Err(MaterialProblem::TargetGone.into()),
                Err(CopyFault::Full) => return Err(MaterialProblem::TargetFull.into()),
                Err(CopyFault::Taken) => MissReason::Taken,
                Err(CopyFault::Differs) => MissReason::Differs,
                Err(CopyFault::Unlisted) => MissReason::Unlisted,
                Err(CopyFault::Io(error)) => MissReason::Failed(error.to_string()),
            };
            misses.push(CopyMiss::new(&step.from, reason));
        }
        on_count(count);

        Ok(())
    }
}

/// The way of every file: a recording's where the plan puts it, the others' as they are.
fn steps(tree: &SourceTree, moves: &[PathChange]) -> Vec<FileMove> {
    let new: HashMap<&str, &str> = moves
        .iter()
        .map(|c| (c.from.as_str(), c.to.as_str()))
        .collect();

    tree.files
        .iter()
        .map(|file| FileMove {
            from: file.path.clone(),
            to: new
                .get(file.path.as_str())
                .map_or_else(|| file.path.clone(), |to| (*to).to_string()),
        })
        .collect()
}

/// The steps that give a file another path, by how `spell` says the target calls it: with
/// `ton/` there already, exFAT and NTFS put `Ton/T1.WAV` into `ton/`. Two files under one name
/// there are only one file.
fn as_spelled(
    steps: &[FileMove],
    mut spell: impl FnMut(&str) -> String,
) -> Result<Vec<FileMove>, MaterialProblem> {
    let mut names = HashSet::new();
    let mut moves = Vec::new();
    let mut twins = Vec::new();
    for step in steps {
        let to = spell(&step.to);
        if !names.insert(to.clone()) {
            twins.push(CopyMiss::new(&step.from, MissReason::Taken));
        }
        if to != step.from {
            moves.push(FileMove {
                from: step.from.clone(),
                to,
            });
        }
    }

    match twins.is_empty() {
        true => Ok(moves),
        false => Err(MaterialProblem::CopyFailed(twins)),
    }
}

/// Files the catalogue counts as there that the folder lacks: it is not all of the source.
fn gone(catalog: &Catalog, tree: &SourceTree) -> Vec<CopyMiss> {
    let here: HashSet<&str> = tree.files.iter().map(|f| f.path.as_str()).collect();

    catalog
        .files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|path| !here.contains(path) && !catalog.missing.iter().any(|m| m == path))
        .map(|path| CopyMiss::new(path, MissReason::Gone))
        .collect()
}

/// Files that came, went or changed while the others were copied.
fn changed(before: &SourceTree, after: &SourceTree) -> Vec<CopyMiss> {
    let set = |tree: &SourceTree| {
        let key = |f: &TreeFile| (f.path.clone(), f.size, f.modified);
        tree.files.iter().map(key).collect::<HashSet<_>>()
    };
    let (before, after) = (set(before), set(after));
    let mut paths: Vec<&String> = before.symmetric_difference(&after).map(|f| &f.0).collect();
    paths.sort();
    paths.dedup();

    paths
        .into_iter()
        .map(|path| CopyMiss::new(path, MissReason::Changed))
        .collect()
}

/// Whether the new folder of `log` holds every copied file under its new name.
fn all_arrived(log: &CopyLog) -> bool {
    first_missing(log).is_none()
}

/// What to bring back to `folder`: the folder itself when it is gone, else `file` in it.
fn lacking(folder: &Path, file: Option<&str>) -> PathBuf {
    match file {
        Some(file) if folder.is_dir() => folder.join(file),
        _ => folder.to_path_buf(),
    }
}

/// The new name of the first copied file that the new folder of `log` lacks.
fn first_missing(log: &CopyLog) -> Option<&str> {
    let new: HashMap<&str, &str> = log
        .moves
        .iter()
        .map(|step| (step.from.as_str(), step.to.as_str()))
        .collect();
    let root = &log.new_folder;
    // The checksum list grows when it is continued (step 6): there, the name must do.
    let history = klappe_mhl::history_dir(root);

    log.files
        .iter()
        .filter(|file| !is_system_file(&file.path))
        .map(|file| {
            let path = file.path.as_str();
            (new.get(path).copied().unwrap_or(path), file.size)
        })
        .find(|(at, size)| {
            if root.join(at).starts_with(&history) {
                return !root.join(at).is_file();
            }
            !klappe_store::holds_file(root, at, *size)
        })
        .map(|(at, _)| at)
}

/// The first of the copied files that the folder they came from does not hold any more.
fn first_lost<'a>(old: &Path, files: &'a [CopiedFile]) -> Option<&'a CopiedFile> {
    files
        .iter()
        .filter(|file| !is_system_file(&file.path))
        .find(|file| !klappe_store::holds_file(old, &file.path, file.size))
}

/// What file managers write and rewrite on their own: no part of the material.
fn is_system_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);

    SYSTEM_FILES.contains(&name) || name.starts_with(APPLE_DOUBLE)
}

/// An old path of the undo that another file of the catalogue has by now.
fn taken_back(catalog: &Catalog, moves: &[FileMove]) -> Option<String> {
    let leaving: HashSet<&str> = moves.iter().map(|step| step.to.as_str()).collect();
    let taken: HashSet<&str> = catalog
        .files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|path| !leaving.contains(path))
        .collect();

    moves
        .iter()
        .find(|step| taken.contains(step.from.as_str()))
        .map(|step| step.from.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(from: &str, to: &str) -> FileMove {
        FileMove {
            from: from.into(),
            to: to.into(),
        }
    }

    /// A target that holds `ton/` and does not tell case apart.
    fn folded(path: &str) -> String {
        path.replace("Ton/", "ton/")
    }

    #[test]
    fn the_paths_are_those_the_target_has() {
        let steps = [
            step("W01/T1.WAV", "Ton/T1.WAV"),
            step("Ton/T2.WAV", "Ton/T2.WAV"),
            step("ton/T3.WAV", "Ton/T3.WAV"),
            step("A/C1.NEV", "A/C1.NEV"),
        ];

        let moves = as_spelled(&steps, folded).unwrap();

        assert_eq!(
            moves,
            [
                step("W01/T1.WAV", "ton/T1.WAV"),
                step("Ton/T2.WAV", "ton/T2.WAV")
            ]
        );
    }

    #[test]
    fn two_files_under_one_name_are_refused() {
        let steps = [step("Ton/a", "Ton/a"), step("ton/a", "ton/a")];

        let refused = as_spelled(&steps, folded);

        assert!(matches!(refused, Err(MaterialProblem::CopyFailed(m)) if m.len() == 1));
    }
}
