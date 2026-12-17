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
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use klappe_material::{
    arrange, ArrangeRules, Arrangement, Camera, Catalog, FileInfo, FolderTemplate, Part,
    PathChange, Placeholder, ProxyPlace, Recording, RoleList, Version,
};
use klappe_store::{
    FileMove, FilePlace, KlecksRun, MoveLock, MoveLog, MoveState, SortSettings, Spelling,
};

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

    /// Sorts source `id` and returns how many files moved. `shown` is `SortPreview::plan`, what
    /// the user agreed to: when the plan is another one by now, nothing moves. When a file
    /// cannot be moved, those before it go back and the error is returned.
    pub fn sort_files(
        &self,
        language: Language,
        id: &str,
        options: &SortOptions,
        shown: &str,
    ) -> Result<usize, ServiceError> {
        let root = self.folder(id)?;
        let _lock = self.lock()?;
        self.end_open_runs(id)?;
        let moves = self.plan_sort(language, id, options)?.plan.moves;
        if plan_key(&moves) != shown {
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
        self.end_open_runs(id)?;
        moved?;

        Ok(log.moves.len())
    }

    /// Takes the last sorting of source `id` on this machine back; returns how many files went
    /// back. `shown` is `MaterialView::undo_id`: when another sorting is the last by now,
    /// nothing moves. A file that is gone is passed over; one whose old place is taken stays,
    /// as an error after the others went back, and can be taken back later.
    pub fn undo_sort(&self, id: &str, shown: &str) -> Result<usize, ServiceError> {
        let root = self.folder(id)?;
        let _lock = self.lock()?;
        self.end_open_runs(id)?;
        let Some(log) = self.last_sort(id)? else {
            return Err(MaterialProblem::NothingSorted.into());
        };
        if undo_id(&log) != shown {
            return Err(MaterialProblem::UndoChanged.into());
        }
        let in_use = in_use(&klappe_store::read_klecks_runs(&self.dir)?, &self.load(id)?);
        if !in_use.is_empty() {
            return Err(MaterialProblem::InUse.into());
        }

        self.take_back(id, &root, log)
    }

    /// Moves the files of a finished run back, see `undo_sort`.
    fn take_back(&self, id: &str, root: &Path, mut log: MoveLog) -> Result<usize, ServiceError> {
        let places = log
            .moves
            .iter()
            .map(|step| klappe_store::file_place(root, step))
            .collect::<Result<Vec<_>, _>>()?;
        if places.iter().all(|place| *place == FilePlace::Gone) {
            return Err(MaterialProblem::SortedGone.into());
        }
        let with = |wanted| {
            let here = log.moves.iter().zip(&places);
            here.filter(move |(_, place)| **place == wanted)
                .map(|(step, _)| step.clone())
        };
        let taken = with(FilePlace::Both).next().map(|step| step.from);
        let back: Vec<FileMove> = with(FilePlace::New).collect();

        log.state = MoveState::Undoing;
        klappe_store::write_move_log(&self.dir, &log)?;
        let moved = back
            .iter()
            .rev()
            .try_for_each(|step| klappe_store::move_file(root, &reversed(step)));
        self.end_open_runs(id)?;
        moved?;

        match taken {
            Some(path) => Err(MaterialProblem::PlaceTaken(path).into()),
            None => Ok(back.len()),
        }
    }

    /// Gives up a run of Klecks that ended without saying so; one that gave a sign of life
    /// since is kept.
    pub fn drop_klecks_run(&self, device: &str) -> Result<(), ServiceError> {
        let runs = klappe_store::read_klecks_runs(&self.dir)?;
        let now = Timestamp::now();
        if runs
            .iter()
            .any(|r| r.device == device && !is_silent(r, now))
        {
            return Err(MaterialProblem::InUse.into());
        }

        Ok(klappe_store::remove_klecks_run(&self.dir, device)?)
    }

    /// The lock against a second window that moves files.
    pub(super) fn lock(&self) -> Result<MoveLock, ServiceError> {
        let lock = klappe_store::lock_moves(self.config())?;

        Ok(lock.ok_or(MaterialProblem::MovingElsewhere)?)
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

    /// Ends the runs of this machine that a crash left open; see `end_open_runs`.
    pub(super) fn settle(&self, id: &str) -> Result<(), ServiceError> {
        if self.open_runs(id)?.is_empty() {
            return Ok(());
        }
        // Open and locked is a run that still moves files.
        let _lock = self.lock()?;

        self.end_open_runs(id)
    }

    /// The catalogue takes each file's path from the disk, and the log keeps what is at its
    /// new place, to undo it. Needs the lock.
    fn end_open_runs(&self, id: &str) -> Result<(), ServiceError> {
        for log in self.open_runs(id)? {
            self.end_run(id, log)?;
        }

        Ok(())
    }

    /// The runs of this machine that did not end.
    pub(super) fn open_runs(&self, id: &str) -> Result<Vec<MoveLog>, ServiceError> {
        let mut logs = klappe_store::read_move_logs(&self.dir, id)?;
        logs.retain(|log| log.state != MoveState::Done);
        if logs.is_empty() {
            return Ok(logs);
        }
        let device = self.device()?;
        logs.retain(|log| log.device == device);

        Ok(logs)
    }

    fn end_run(&self, id: &str, mut log: MoveLog) -> Result<(), ServiceError> {
        let root = self.folder(id)?;
        let mut now = Vec::new();
        let mut kept = Vec::new();
        let mut found = false;
        let mut spelling = Spelling::new(&root);
        for step in &log.moves {
            let place = klappe_store::file_place(&root, step)?;
            found |= place != FilePlace::Gone;
            match (place, log.state) {
                (FilePlace::New, _) => {
                    let to = spelling.of(&step.to);
                    now.push(PathChange {
                        from: step.from.clone(),
                        to: to.clone(),
                    });
                    kept.push(FileMove {
                        from: step.from.clone(),
                        to,
                    });
                }
                // It was sorted; to undo once the old place is free.
                (FilePlace::Both, MoveState::Undoing) => kept.push(step.clone()),
                // On the way there a file at both is one that never moved: the other was in
                // the way.
                (FilePlace::Old | FilePlace::Both, _) => now.push(PathChange {
                    from: step.to.clone(),
                    to: spelling.of(&step.from),
                }),
                (FilePlace::Gone, _) => {}
            }
        }
        if !found && !log.moves.is_empty() {
            // The drive is out: the log stays open until it is back.
            return Ok(());
        }
        klappe_store::sync_moves(&root, &log.moves);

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

    /// This machine's device id.
    fn device(&self) -> Result<String, ServiceError> {
        Ok(klappe_store::this_device(self.config())?)
    }

    /// The machine's config folder: `quellen.yaml` lies there.
    fn config(&self) -> &Path {
        self.sources_file.parent().unwrap_or(Path::new(""))
    }
}

/// Names a plan by its paths, to tell whether it is still the one shown.
pub(super) fn plan_key(moves: &[PathChange]) -> String {
    let mut hasher = DefaultHasher::new();
    for step in moves {
        (&step.from, &step.to).hash(&mut hasher);
    }

    format!("{:016x}", hasher.finish())
}

/// Names the sorting an undo would take back.
pub(super) fn undo_id(log: &MoveLog) -> String {
    log.at.to_string()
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
        let assigned = &recording.assigned;

        match placeholder {
            Placeholder::Day => {
                let day = assigned.day.clone().or_else(|| self.date(recording))?;
                Some(self.days.get(&day).cloned().unwrap_or(day))
            }
            Placeholder::Date => self.date(recording),
            Placeholder::Scene => self.scene(recording).map(|s| s.number.clone()),
            Placeholder::Shot => {
                let id = assigned.shot.as_ref()?;
                let shot = self.scene(recording)?.shots.iter().find(|s| s.id == *id)?;
                Some(shot.label.clone())
            }
            Placeholder::Take => assigned.take.map(|take| take.to_string()),
            Placeholder::Role => {
                let id = recording.role.as_ref()?;
                let role = self.roles.roles.iter().find(|r| r.id == *id)?;
                Some(text::role_name(self.language, role))
            }
            Placeholder::Camera => self
                .infos(recording)
                .find_map(|(_, info)| info.meta.camera.as_ref())
                .map(camera_name),
            Placeholder::Source => Some(self.source.to_string()),
            // The folder is the plan's own.
            Placeholder::Folder => None,
        }
    }

    /// The scanned files of a recording, each with the part it is.
    fn infos<'a>(&'a self, recording: &'a Recording) -> impl Iterator<Item = (Part, &'a FileInfo)> {
        let info = |v: &'a Version| Some((v.part, *self.files.get(v.path.as_str())?));

        recording.files.iter().filter_map(info)
    }

    /// The day on the camera's clock.
    fn date(&self, recording: &Recording) -> Option<String> {
        let (at, offset) = recorded_at(self.infos(recording))?;

        Some(clock(at, offset, DAY_FORMAT))
    }

    fn scene(&self, recording: &Recording) -> Option<&MaterialScene> {
        let id = recording.assigned.scene.as_ref()?;

        self.scenes.iter().find(|s| s.id == *id)
    }
}

fn camera_name(camera: &Camera) -> String {
    format!("{} {}", camera.make, camera.model)
        .trim()
        .to_string()
}
