//! Card offloads of `klappe-abzug` as material (D-70 A3): the first target of a run becomes a
//! source, if none is yet, and is read in. Only the report of this machine is read.
//!
//! ```text
//! unterwegs/abzug/<device>.yaml            runs (klappe-abzug) ──► take_offloads ──► source per target
//! unterwegs/abzug/<device>.genommen.yaml   ids of the runs taken, so a run is read in once
//! ```

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use klappe_store::{OffloadRun, RunState};

use super::Materials;
use crate::catalog::Language;
use crate::error::ServiceError;

/// A source made ready by offload runs; it still has to be read (`Materials::rescan`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    pub source: String,
    /// The card of the latest run onto the source.
    pub card: String,
    /// Files of all the runs taken onto it.
    pub file_count: u64,
}

impl Materials {
    /// Takes every run of this machine's report that was not taken yet and did not fail: its
    /// first target becomes a source if none of the project has that folder. One entry per
    /// source. A run whose target folder is not there (a drive that is out) is left for later;
    /// a failed run is never taken. Nothing is scanned.
    pub fn take_offloads(&self) -> Result<Vec<Taken>, ServiceError> {
        let runs = klappe_store::read_offload_runs(&self.dir, &self.sources_file)?;
        let mut done = klappe_store::read_taken_runs(&self.dir, &self.sources_file)?;
        let mut folders = self.source_folders()?;
        let mut taken: Vec<Taken> = Vec::new();

        let fresh: Vec<&OffloadRun> = runs.iter().filter(|r| is_new(r, &done)).collect();
        for run in fresh {
            let Some(target) = run.targets.first() else {
                continue;
            };
            if !target.is_dir() {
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
            add(&mut taken, source, run);
            done.push(run.id.clone());
        }
        if !taken.is_empty() {
            klappe_store::write_taken_runs(&self.dir, &self.sources_file, &done)?;
        }

        Ok(taken)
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

/// What the status line says of a source made ready.
pub fn offload_text(language: Language, taken: &Taken) -> String {
    language
        .text("material.offloadTaken")
        .replace("{card}", &taken.card)
        .replace("{count}", &taken.file_count.to_string())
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

/// Counts `run` for `source`, in the entry the source has or a new one.
fn add(taken: &mut Vec<Taken>, source: String, run: &OffloadRun) {
    let Some(entry) = taken.iter_mut().find(|t| t.source == source) else {
        taken.push(Taken {
            source,
            card: run.card.clone(),
            file_count: run.file_count,
        });
        return;
    };
    entry.card = run.card.clone();
    entry.file_count += run.file_count;
}
