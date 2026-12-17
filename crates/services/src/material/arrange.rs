//! Sorting the files of a source into folders (D-68, M4): the plan of `material`, carried out
//! by `store`, with a log to undo it.
//!
//! ```text
//! template, proxies ──► material::arrange ──► moves ─► log written ─► files renamed ─► settle
//!                                                                                      │
//! settle: ask the disk where each file of the log is ─► catalogue follows ─► log done ◄┘
//! ```
//!
//! `settle` also ends a run that a crash cut off, before anything else reads or moves files.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use klappe_material::{
    arrange, ArrangeRules, Arrangement, Camera, Catalog, FileInfo, FolderTemplate, PathChange,
    Placeholder, ProxyPlace, Recording, RoleList,
};
use klappe_store::{FileMove, FilePlace, KlecksRun, MoveLog, MoveState, SortSettings};

use super::view::{clock, recorded_at, MaterialScene, DAY_FORMAT};
use super::{roles, text, MaterialProblem, Materials};
use crate::catalog::Language;
use crate::error::ServiceError;

/// The template of a project that never sorted: day, then role.
pub(super) const DEFAULT_TEMPLATE: &str = "{tag}/{rolle}/{datei}";
/// Klecks renews its sign of life every 30 s; after this long without it the run is over.
const KLECKS_SILENCE: SignedDuration = SignedDuration::from_mins(2);

/// How to sort: the template as typed, and where proxies go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortOptions {
    pub template: String,
    pub proxies: ProxyPlace,
}

impl SortOptions {
    fn of(settings: Option<SortSettings>) -> Self {
        let Some(settings) = settings else {
            return SortOptions {
                template: DEFAULT_TEMPLATE.to_string(),
                proxies: ProxyPlace::default(),
            };
        };

        SortOptions {
            template: settings.template,
            proxies: match settings.proxy_folder {
                true => ProxyPlace::Subfolder,
                false => ProxyPlace::AsTheyLie,
            },
        }
    }

    fn settings(&self) -> SortSettings {
        SortSettings::new(&self.template, self.proxies == ProxyPlace::Subfolder)
    }
}

/// A plan with the catalogue it is for.
pub(super) struct Planned {
    pub(super) catalog: Catalog,
    pub(super) plan: Arrangement,
    pub(super) runs: Vec<KlecksRun>,
}

impl Materials {
    /// How the project sorted last; the default before the first run.
    pub fn sort_options(&self) -> Result<SortOptions, ServiceError> {
        Ok(SortOptions::of(klappe_store::read_sort_settings(
            &self.dir,
        )?))
    }

    /// What sorting source `id` would do. Roles name folders as `language` words them.
    pub(super) fn plan_sort(
        &self,
        language: Language,
        id: &str,
        options: &SortOptions,
    ) -> Result<Planned, ServiceError> {
        let template =
            FolderTemplate::parse(&options.template).map_err(MaterialProblem::Template)?;
        let catalog = self.load(id)?;
        let runs = klappe_store::read_klecks_runs(&self.dir)?;
        let in_use = in_use(&runs, &catalog);
        let values = Values {
            language,
            roles: roles(),
            scenes: &self.scenes,
            days: self.set.day_names(),
            source: &catalog.source.name,
            files: catalog.files.iter().map(|f| (f.path.as_str(), f)).collect(),
        };

        let plan = arrange(
            &catalog,
            &ArrangeRules {
                template: &template,
                proxies: options.proxies,
                value: &|recording, placeholder| values.of(recording, placeholder),
                in_use: &in_use,
            },
        );

        Ok(Planned {
            catalog,
            plan,
            runs,
        })
    }

    /// Sorts source `id` and returns how many files moved. `shown` is the number of files the
    /// user saw; another one means the source changed since, and nothing moves. When a file
    /// cannot be moved, those before it go back and the error is returned.
    pub fn sort_files(
        &self,
        language: Language,
        id: &str,
        options: &SortOptions,
        shown: usize,
    ) -> Result<usize, ServiceError> {
        let root = self.folder(id)?;
        self.settle(id)?;
        let moves = self.plan_sort(language, id, options)?.plan.moves;
        if moves.len() != shown {
            return Err(MaterialProblem::PlanChanged.into());
        }
        if moves.is_empty() {
            return Ok(0);
        }
        klappe_store::write_sort_settings(&self.dir, &options.settings())?;

        let moves: Vec<FileMove> = moves
            .into_iter()
            .map(|c| FileMove {
                from: c.from,
                to: c.to,
            })
            .collect();
        let log = MoveLog::new(id, &self.device()?, moves);
        klappe_store::write_move_log(&self.dir, &log)?;

        let moved = move_all(&root, &log.moves);
        self.settle(id)?;
        moved?;

        Ok(log.moves.len())
    }

    /// Takes the last sorting of source `id` on this machine back; returns how many files went
    /// back. A file that is no longer where it was sorted to is passed over.
    pub fn undo_sort(&self, id: &str) -> Result<usize, ServiceError> {
        let root = self.folder(id)?;
        self.settle(id)?;
        let Some(mut log) = self.last_sort(id)? else {
            return Err(MaterialProblem::NothingSorted.into());
        };
        let in_use = in_use(&klappe_store::read_klecks_runs(&self.dir)?, &self.load(id)?);
        if !in_use.is_empty() {
            return Err(MaterialProblem::InUse.into());
        }

        log.state = MoveState::Running;
        klappe_store::write_move_log(&self.dir, &log)?;
        let mut back = 0;
        let mut failed = Ok(());
        for step in log.moves.iter().rev() {
            if klappe_store::file_place(&root, step)? != FilePlace::New {
                continue;
            }
            failed = klappe_store::move_file(&root, &reversed(step));
            if failed.is_err() {
                break;
            }
            back += 1;
        }
        self.settle(id)?;
        failed?;

        Ok(back)
    }

    /// Gives up a run of Klecks that ended without saying so.
    pub fn drop_klecks_run(&self, device: &str) -> Result<(), ServiceError> {
        Ok(klappe_store::remove_klecks_run(&self.dir, device)?)
    }

    /// The last sorting of source `id` this machine did; the others moved files elsewhere.
    pub(super) fn last_sort(&self, id: &str) -> Result<Option<MoveLog>, ServiceError> {
        let mut logs = klappe_store::read_move_logs(&self.dir, id)?;
        if logs.is_empty() {
            return Ok(None);
        }
        let device = self.device()?;
        logs.retain(|log| log.device == device);

        Ok(logs.pop())
    }

    /// Ends the runs of this machine that are still open: the catalogue takes each file's path
    /// from the disk, and the log keeps what is at its new place, to undo it.
    pub(super) fn settle(&self, id: &str) -> Result<(), ServiceError> {
        let logs = klappe_store::read_move_logs(&self.dir, id)?;
        if logs.iter().all(|log| log.state == MoveState::Done) {
            return Ok(());
        }
        let device = self.device()?;
        let root = self.folder(id)?;

        let open = |log: &MoveLog| log.state == MoveState::Running && log.device == device;
        for log in logs.into_iter().filter(open) {
            self.settle_log(id, &root, log)?;
        }

        Ok(())
    }

    /// Ends one open run, see `settle`.
    fn settle_log(&self, id: &str, root: &Path, mut log: MoveLog) -> Result<(), ServiceError> {
        let mut now = Vec::new();
        let mut kept = Vec::new();
        for step in log.moves {
            match klappe_store::file_place(root, &step)? {
                FilePlace::New => {
                    now.push(change(&step));
                    kept.push(step);
                }
                FilePlace::Old => now.push(change(&reversed(&step))),
                FilePlace::Unclear => {}
            }
        }

        let mut catalog = self.load(id)?;
        catalog.relocate(&now);
        self.save(&catalog)?;

        log.moves = kept;
        log.state = MoveState::Done;
        if log.moves.is_empty() {
            klappe_store::remove_move_log(&self.dir, &log)?;
        } else {
            klappe_store::write_move_log(&self.dir, &log)?;
        }

        Ok(())
    }

    /// This machine's device id, which lies beside `quellen.yaml`.
    fn device(&self) -> Result<String, ServiceError> {
        let config = self.sources_file.parent().unwrap_or(Path::new(""));

        Ok(klappe_store::this_device(config)?)
    }
}

/// Moves every file, or none: what moved before a failure goes back.
fn move_all(root: &Path, moves: &[FileMove]) -> Result<(), ServiceError> {
    for (at, step) in moves.iter().enumerate() {
        let Err(error) = klappe_store::move_file(root, step) else {
            continue;
        };
        for done in moves[..at].iter().rev() {
            // What cannot go back stays in the log: `settle` finds it at its new place.
            let _ = klappe_store::move_file(root, &reversed(done));
        }
        return Err(error.into());
    }

    Ok(())
}

fn reversed(step: &FileMove) -> FileMove {
    FileMove {
        from: step.to.clone(),
        to: step.from.clone(),
    }
}

fn change(step: &FileMove) -> PathChange {
    PathChange {
        from: step.from.clone(),
        to: step.to.clone(),
    }
}

/// The recordings of `catalog` a run of Klecks reads; all of them for a run that cannot be read.
fn in_use(runs: &[KlecksRun], catalog: &Catalog) -> HashSet<String> {
    let reads = |id: &String| {
        runs.iter()
            .any(|run| run.recordings.as_ref().is_none_or(|ids| ids.contains(id)))
    };

    catalog
        .recordings
        .iter()
        .map(|r| r.id.clone())
        .filter(reads)
        .collect()
}

/// Whether the run gave no sign of life for so long that it is over.
pub(super) fn is_silent(run: &KlecksRun, now: Timestamp) -> bool {
    run.alive
        .is_none_or(|alive| now.duration_since(alive) > KLECKS_SILENCE)
}

/// What the placeholders of a template stand for.
struct Values<'a> {
    language: Language,
    roles: RoleList,
    scenes: &'a [MaterialScene],
    /// Date (`YYYY-MM-DD`) to the name of the shooting day, from the data sheet.
    days: BTreeMap<String, String>,
    source: &'a str,
    files: HashMap<&'a str, &'a FileInfo>,
}

impl Values<'_> {
    fn of(&self, recording: &Recording, placeholder: Placeholder) -> Option<String> {
        let infos = || {
            recording
                .files
                .iter()
                .filter_map(|v| self.files.get(v.path.as_str()).copied())
        };
        let date = || recorded_at(infos()).map(|(at, offset)| clock(at, offset, DAY_FORMAT));
        let scene = || {
            let id = recording.assigned.scene.as_ref()?;
            self.scenes.iter().find(|s| s.id == *id)
        };

        match placeholder {
            Placeholder::Day => date().map(|date| self.days.get(&date).cloned().unwrap_or(date)),
            Placeholder::Date => date(),
            Placeholder::Scene => scene().map(|s| s.number.clone()),
            Placeholder::Shot => {
                let id = recording.assigned.shot.as_ref()?;
                let shot = scene()?.shots.iter().find(|s| s.id == *id)?;
                Some(shot.label.clone())
            }
            Placeholder::Take => recording.assigned.take.map(|take| take.to_string()),
            Placeholder::Role => {
                let id = recording.role.as_ref()?;
                let role = self.roles.roles.iter().find(|r| r.id == *id)?;
                Some(text::role_name(self.language, role))
            }
            Placeholder::Camera => infos()
                .find_map(|f| f.meta.camera.as_ref())
                .map(camera_name),
            Placeholder::Source => Some(self.source.to_string()),
            // The folder is the plan's own.
            Placeholder::Folder => None,
        }
    }
}

fn camera_name(camera: &Camera) -> String {
    format!("{} {}", camera.make, camera.model)
        .trim()
        .to_string()
}
