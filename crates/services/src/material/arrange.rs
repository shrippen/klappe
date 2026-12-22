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
//! Sorting onto another drive copies instead (copy.rs).

mod copy;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use jiff::{SignedDuration, Timestamp};
use klappe_material::{
    arrange, ArrangeRules, Arrangement, Camera, Catalog, FileInfo, FolderTemplate, Part,
    PathChange, Placeholder, ProxyPlace, Recording, RoleList, Version,
};
use klappe_mhl::{Author, Process, Renamed};
use klappe_store::{
    CopyLog, FileMove, FilePlace, KlecksRun, MoveLock, MoveLog, MoveState, SortSettings, Spelling,
};

pub use copy::{
    CopyCount, CopyMiss, CopyReport, CopyRequest, CopyWatch, MissReason, WaitingChange,
};

use super::view::{clock, recorded_at, MaterialScene, DAY_FORMAT};
use super::{roles, text, MaterialProblem, Materials};
use crate::catalog::Language;
use crate::error::ServiceError;

/// The template of a project that never sorted: day, then role.
pub(super) const DEFAULT_TEMPLATE: &str = "{tag}/{rolle}/{datei}";
/// Klecks renews its sign of life every 30 s; after this long without it the run is over.
const KLECKS_SILENCE: SignedDuration = SignedDuration::from_mins(2);

/// Who continues the checksum list.
const MHL_AUTHOR: Author = Author {
    tool: "klappe",
    process: Process::InPlace,
};

/// Called before each file that is read for the checksum list: files read, and all of them.
pub type OnFile<'a> = &'a mut dyn FnMut(usize, usize);

/// What became of the checksum list (ASC MHL) an offload left in the source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListReport {
    /// It names the new paths.
    pub continued: bool,
    /// Files whose bytes are not those of the offload any more.
    pub changed: Vec<String>,
    /// Files whose name it cannot hold.
    pub left_out: Vec<String>,
    /// Files that could not be read: it still names their old paths.
    pub unread: Vec<String>,
    /// Why it was not continued.
    pub fault: Option<String>,
    /// A copy that was cut off and lacks files: the source went back to its old folder.
    pub taken_back: Option<PathBuf>,
    /// A change of folder that could not end, found when reading.
    pub waiting: Option<WaitingChange>,
}

impl ListReport {
    fn add(&mut self, other: ListReport) {
        self.continued |= other.continued;
        self.changed.extend(other.changed);
        self.left_out.extend(other.left_out);
        self.unread.extend(other.unread);
        self.fault = other.fault.or(self.fault.take());
        self.taken_back = other.taken_back.or(self.taken_back.take());
        self.waiting = other.waiting.or(self.waiting.take());
    }
}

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

/// What an undo would take back.
pub(super) enum Sorting {
    Moved(MoveLog),
    Copied(CopyLog),
}

impl Sorting {
    pub(super) fn at(&self) -> Timestamp {
        match self {
            Sorting::Moved(log) => log.at,
            Sorting::Copied(log) => log.at,
        }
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
    /// cannot be moved, those before it go back and the error is returned. Where an offload left
    /// its checksum list, each moved file is read whole to continue it (`on_file`); what became
    /// of the list is in `take_list_report`, the files stay sorted either way.
    pub fn sort_files(
        &self,
        language: Language,
        id: &str,
        options: &SortOptions,
        shown: &str,
        on_file: OnFile,
    ) -> Result<usize, ServiceError> {
        let _lock = self.lock()?;
        self.end_open_runs(id, on_file)?;
        self.check_waiting(id)?;
        let root = self.folder(id)?;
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
        self.end_open_runs(id, on_file)?;
        moved?;

        Ok(log.moves.len())
    }

    /// Takes the last sorting of source `id` on this machine back; the result counts the files
    /// that went back. A copy is left where it is (`take_copy_left`). `shown` is `MaterialView::undo_id`: when another sorting is the last by now,
    /// nothing moves. A file that is gone is passed over; one whose old place is taken stays,
    /// as an error after the others went back, and can be taken back later.
    pub fn undo_sort(&self, id: &str, shown: &str, on_file: OnFile) -> Result<usize, ServiceError> {
        let _lock = self.lock()?;
        self.end_open_runs(id, on_file)?;
        let Some(last) = self.last_sort(id)? else {
            return Err(MaterialProblem::NothingSorted.into());
        };
        if undo_id(&last) != shown {
            return Err(MaterialProblem::UndoChanged.into());
        }
        let in_use = in_use(&klappe_store::read_klecks_runs(&self.dir)?, &self.load(id)?);
        if !in_use.is_empty() {
            return Err(MaterialProblem::InUse.into());
        }

        match last {
            Sorting::Moved(log) => self.take_back(id, &self.folder(id)?, log, on_file),
            Sorting::Copied(log) => self.leave_copy(log),
        }
    }

    /// Moves the files of a finished run back, see `undo_sort`.
    fn take_back(
        &self,
        id: &str,
        root: &Path,
        mut log: MoveLog,
        on_file: OnFile,
    ) -> Result<usize, ServiceError> {
        let places = log
            .moves
            .iter()
            .map(|step| klappe_store::file_place(root, step))
            .collect::<Result<Vec<_>, _>>()?;
        if places.iter().all(|place| *place == FilePlace::Gone) {
            if !is_here(root, &self.load(id)?) {
                return Err(MaterialProblem::SortedGone.into());
            }
            klappe_store::remove_move_log(&self.dir, &log)?;
            return Err(MaterialProblem::SortedDeleted.into());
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
        self.end_open_runs(id, on_file)?;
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
    pub(super) fn last_sort(&self, id: &str) -> Result<Option<Sorting>, ServiceError> {
        let moves = klappe_store::read_move_logs(&self.dir, id)?;
        let copies = klappe_store::read_copy_logs(&self.dir, id)?;
        if moves.is_empty() && copies.is_empty() {
            return Ok(None);
        }
        let device = self.device()?;
        let moved = moves.into_iter().filter(|log| log.device == device);
        let copied = copies.into_iter().filter(|log| log.device == device);

        Ok(moved
            .map(Sorting::Moved)
            .chain(copied.map(Sorting::Copied))
            .max_by_key(Sorting::at))
    }

    /// Ends the runs of this machine that a crash left open; see `end_open_runs`.
    pub(super) fn settle(&self, id: &str) -> Result<(), ServiceError> {
        if self.open_runs(id)?.is_empty() && self.open_copies(id)?.is_empty() {
            return Ok(());
        }
        // Open and locked is a run that still moves files.
        let _lock = self.lock()?;

        self.end_open_runs(id, &mut |_, _| {})?;
        let waiting = self.waiting(id)?;
        self.list.borrow_mut().add(ListReport {
            waiting,
            ..ListReport::default()
        });

        Ok(())
    }

    /// The catalogue takes each file's path from the disk, the checksum list is continued, and
    /// the log keeps what is at its new place, to undo it. Needs the lock.
    fn end_open_runs(&self, id: &str, on_file: OnFile) -> Result<(), ServiceError> {
        for log in self.open_runs(id)? {
            self.end_run(id, log, on_file)?;
        }
        for log in self.open_copies(id)? {
            self.end_open_copy(log, on_file)?;
        }

        Ok(())
    }

    /// What became of checksum lists in the calls on this handle since the last time asked.
    /// Apart from their results: files moved, and a changed one was found, also where an undo
    /// was refused for another file or a rescan ended a run that was cut off.
    pub fn take_list_report(&self) -> ListReport {
        self.list.take()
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

    fn end_run(&self, id: &str, mut log: MoveLog, on_file: OnFile) -> Result<(), ServiceError> {
        let root = self.folder(id)?;
        let places = places_of(&root, &log)?;
        let mut catalog = self.load(id)?;
        let none_found = places.gone == log.moves.len() && places.gone > 0;
        if none_found && !is_here(&root, &catalog) {
            // The drive is out: the log stays open until it is back.
            return Ok(());
        }
        klappe_store::sync_moves(&root, &log.moves);

        catalog.relocate(&places.now);
        self.save(&catalog)?;
        // Before the log ends: a list cut off here is continued with it.
        let report = continue_list(&root, &places.renamed, on_file);
        self.list.borrow_mut().add(report);

        log.moves = places.kept;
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

/// Whether the source is at `root`: one of its files is, with its size, as cards of other
/// drives name theirs alike. The folder alone says nothing, a mount point stays when the drive
/// is out.
fn is_here(root: &Path, catalog: &Catalog) -> bool {
    catalog.files.iter().any(|file| {
        let found = std::fs::metadata(root.join(&file.path));
        found.is_ok_and(|meta| meta.is_file() && meta.len() == file.size)
    })
}

/// What the disk says about the files of an open run.
#[derive(Default)]
struct Places {
    /// The paths the files have, for the catalogue.
    now: Vec<PathChange>,
    /// What the run renamed; a file that stayed, or went back at once, is no news.
    renamed: Vec<Renamed>,
    /// What an undo would take back.
    kept: Vec<FileMove>,
    /// How many files are at neither path.
    gone: usize,
}

fn places_of(root: &Path, log: &MoveLog) -> Result<Places, ServiceError> {
    let undoing = log.state == MoveState::Undoing;
    let mut places = Places::default();
    let mut spelling = Spelling::new(root);
    for step in &log.moves {
        match klappe_store::file_place(root, step)? {
            FilePlace::New => {
                let to = spelling.of(&step.to);
                places.came(&step.from, &to, !undoing);
                places.kept.push(FileMove {
                    from: step.from.clone(),
                    to,
                });
            }
            // It was sorted; to undo once the old place is free.
            FilePlace::Both if undoing => places.kept.push(step.clone()),
            // On the way there a file at both is one that never moved: the other was in the way.
            FilePlace::Old | FilePlace::Both => {
                places.came(&step.to, &spelling.of(&step.from), undoing);
            }
            FilePlace::Gone => places.gone += 1,
        }
    }

    Ok(places)
}

impl Places {
    /// A file is at `to`; `by_run` when this run brought it there.
    fn came(&mut self, from: &str, to: &str, by_run: bool) {
        self.now.push(PathChange {
            from: from.to_string(),
            to: to.to_string(),
        });
        if by_run {
            self.renamed.push(Renamed {
                from: from.to_string(),
                to: to.to_string(),
            });
        }
    }
}

/// Continues the checksum list in `root`, if there is one, for the files that moved.
fn continue_list(root: &Path, renamed: &[Renamed], on_file: OnFile) -> ListReport {
    match klappe_mhl::follow_renames(root, renamed, MHL_AUTHOR, Timestamp::now(), on_file) {
        Ok(None) => ListReport::default(),
        Ok(Some(written)) => ListReport {
            continued: written.listed > 0,
            changed: written.failed,
            left_out: written.left_out,
            unread: written.unread,
            fault: None,
            taken_back: None,
            waiting: None,
        },
        Err(error) => ListReport {
            fault: Some(error.to_string()),
            ..ListReport::default()
        },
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
pub(super) fn undo_id(last: &Sorting) -> String {
    last.at().to_string()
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
