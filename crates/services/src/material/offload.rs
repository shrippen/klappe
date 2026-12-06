//! Card offloads of `klappe-abzug` as material (D-70 A3): the first target of a run becomes a
//! source, if none is yet, and is read in. Only the report of this machine is read.
//!
//! ```text
//! unterwegs/abzug/<device>.yaml            runs (klappe-abzug) ──► pending_offloads ──► source per target
//! unterwegs/abzug/<device>.genommen.yaml   ids of the runs taken, so a run is read in once
//! ```

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use klappe_store::{OffloadRun, RunState};

use super::Materials;
use crate::catalog::Language;
use crate::error::ServiceError;

/// A run of the report that is to be read in; its source exists, it is not read yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offload {
    pub run: String,
    pub source: String,
    pub card: String,
    pub file_count: u64,
}

/// What the report asks for now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub offloads: Vec<Offload>,
    /// Runs whose target folder is not there (a drive that is out).
    pub waiting: Vec<Waiting>,
}

/// A run that waits for its target folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub run: String,
    pub card: String,
    pub target: PathBuf,
}

impl Materials {
    /// The runs of this machine's report that are not read in yet and did not fail, each with
    /// the source of its first target: a source of the project that has that folder, else a
    /// new one (made here, so asking again finds it and makes no second). A run whose target
    /// is not there (`waiting`) or not an absolute path is left out. Nothing is scanned and
    /// nothing marked: a run counts as read in only after `mark_offloads_read`, so a read
    /// that did not finish is asked for again.
    pub fn pending_offloads(&self) -> Result<Pending, ServiceError> {
        let runs = klappe_store::read_offload_runs(&self.dir, &self.sources_file)?;
        let done = klappe_store::read_taken_runs(&self.dir, &self.sources_file)?;
        let mut folders = self.source_folders()?;
        let mut pending = Pending {
            offloads: Vec::new(),
            waiting: Vec::new(),
        };

        for run in runs.iter().filter(|r| is_new(r, &done)) {
            let Some(target) = run.targets.first().filter(|t| t.is_absolute()) else {
                continue;
            };
            if !target.is_dir() {
                pending.waiting.push(Waiting {
                    run: run.id.clone(),
                    card: run.card.clone(),
                    target: target.clone(),
                });
                continue;
            }

            let source = match find(&folders, target) {
                Some(id) => id,
                None => {
                    let id = self.add_source(&name_of(target, &run.card), target)?;
                    folders.push((id.clone(), target.clone()));
                    id
                }
            };
            pending.offloads.push(Offload {
                run: run.id.clone(),
                source,
                card: run.card.clone(),
                file_count: run.file_count,
            });
        }

        Ok(pending)
    }

    /// Records the runs as read in, so they are not asked for again. Call it after the
    /// source's `rescan` succeeded.
    pub fn mark_offloads_read(&self, runs: &[String]) -> Result<(), ServiceError> {
        if runs.is_empty() {
            return Ok(());
        }
        let mut done = klappe_store::read_taken_runs(&self.dir, &self.sources_file)?;
        let fresh: Vec<String> = runs.iter().filter(|r| !done.contains(r)).cloned().collect();
        done.extend(fresh);

        Ok(klappe_store::write_taken_runs(
            &self.dir,
            &self.sources_file,
            &done,
        )?)
    }

    /// When this machine's report was last written; a change since the last look is news.
    pub fn offload_stamp(&self) -> Option<SystemTime> {
        klappe_store::offload_stamp(&self.dir, &self.sources_file)
    }

    /// `(id, folder)` of the project's sources that have a folder on this machine.
    fn source_folders(&self) -> Result<Vec<(String, PathBuf)>, ServiceError> {
        let rows = self.sources()?;

        Ok(rows
            .into_iter()
            .filter_map(|row| row.path.map(|path| (row.id, path)))
            .collect())
    }
}

/// What the status line says of a card read in: `files` is the count the report names.
pub fn offload_text(language: Language, card: &str, files: u64) -> String {
    language
        .text("material.offloadTaken")
        .replace("{card}", card)
        .replace("{count}", &files.to_string())
}

/// What the material notice says of a run that waits: "Abzug A001 wartet auf /mnt/shuttle".
pub fn waiting_text(language: Language, waiting: &Waiting) -> String {
    language
        .text("material.offloadWaits")
        .replace("{card}", &waiting.card)
        .replace("{path}", &waiting.target.to_string_lossy())
}

fn is_new(run: &OffloadRun, done: &[String]) -> bool {
    run.state != RunState::Failed && !done.contains(&run.id)
}

/// The source whose folder is `target`, as the file system resolves both.
fn find(folders: &[(String, PathBuf)], target: &Path) -> Option<String> {
    let resolved = resolve(target);

    folders
        .iter()
        .find(|(_, folder)| resolve(folder) == resolved)
        .map(|(id, _)| id.clone())
}

/// The folder without symlinks and `..`; as given when it cannot be resolved.
fn resolve(folder: &Path) -> PathBuf {
    folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf())
}

/// A new source is named after its folder, as one added by hand; the card name only stands in for a folder without one.
fn name_of(target: &Path, card: &str) -> String {
    match target.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => card.to_string(),
    }
}
