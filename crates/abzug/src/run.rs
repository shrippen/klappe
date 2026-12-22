//! One offload run: scan, copy to all targets, verify, write the reports.

use crate::copy::{copy_file, scan, FileOutcome, SourceFile, TargetState};
use crate::device::device_id;
use crate::error::{io_at, AbzugError};
use crate::proxy::{place_proxies, ProxyPlace};
use crate::report::{
    merge_project, report_dir, write_manifest, FileState, Manifest, ManifestFile, ProjectFile,
    ProjectRun, SCHEMA,
};
use crate::template::{FileFacts, Template};
use crate::verify::{verify_all, ALGORITHM};
use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};
use klappe_mhl::{hex, history_dir, write_generation, Author, Entry, Process};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

const MHL_AUTHOR: Author = Author {
    tool: "klappe-abzug",
    process: Process::Transfer,
};
const FALLBACK_CARD: &str = "karte";
const DATE_FORMAT: &str = "%Y-%m-%d";
const STAMP_FORMAT: &str = "%Y%m%d-%H%M%S";
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

/// Whether a run with a single target is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleTarget {
    Refuse,
    Allow,
}

/// What to offload.
#[derive(Debug, Clone)]
pub struct Config {
    pub source: PathBuf,
    pub targets: Vec<PathBuf>,
    pub template: Template,
    pub proxies: ProxyPlace,
    /// Card label; the source folder's name when `None`.
    pub card: Option<String>,
    /// A Klappe project folder to report to.
    pub project: Option<PathBuf>,
    pub single_target: SingleTarget,
}

/// A step of the run, for the progress line.
#[derive(Debug, Clone)]
pub enum Progress {
    Copy {
        /// 1-based number of the file in progress.
        file: usize,
        files: usize,
        name: String,
        bytes_done: u64,
        bytes_total: u64,
        bytes_per_s: u64,
    },
    Verify {
        file: usize,
        files: usize,
        name: String,
    },
}

/// The result of a run.
#[derive(Debug, Clone)]
pub struct Summary {
    pub files: usize,
    pub bytes: u64,
    /// Counted per file and target.
    pub copied: usize,
    pub skipped: usize,
    pub conflicts: usize,
    pub failures: usize,
    pub state: FileState,
    /// One line per conflict or failure.
    pub problems: Vec<String>,
    pub manifests: Vec<PathBuf>,
    pub project_report: Option<PathBuf>,
    /// The copy of an unusable device id that was replaced for the report; no problem of the
    /// run.
    pub replaced_device: Option<PathBuf>,
}

fn file_state(state: &TargetState) -> FileState {
    match state {
        TargetState::Written | TargetState::Skipped => FileState::Ok,
        TargetState::Conflict => FileState::Conflict,
        TargetState::Failed(_) => FileState::Failed,
    }
}

fn day(ts: Timestamp) -> String {
    ts.to_zoned(TimeZone::system())
        .strftime(DATE_FORMAT)
        .to_string()
}

fn card_label(cfg: &Config) -> String {
    if let Some(card) = &cfg.card {
        return card.clone();
    }
    let name = cfg
        .source
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
    name.unwrap_or_else(|| FALLBACK_CARD.to_string())
}

fn facts(file: &SourceFile, card: &str) -> FileFacts {
    FileFacts {
        datum: day(file.modified),
        karte: card.to_string(),
        pfad: file.dir.clone(),
        datei: file.name.clone(),
    }
}

/// Refuses a run that would not leave the copies it promises: no target, fewer than two
/// unless allowed, one folder named twice (one copy, counted as two), a target on the card.
fn check(cfg: &Config) -> Result<(), AbzugError> {
    let n = cfg.targets.len();
    if n == 0 || (n < 2 && cfg.single_target == SingleTarget::Refuse) {
        return Err(AbzugError::TooFewTargets(n));
    }
    if !cfg.source.is_dir() {
        return Err(AbzugError::BadSource(cfg.source.clone()));
    }

    // Compared without case: on exFAT, NTFS or APFS `Dreh` and `dreh` are one folder.
    let card = folded(&resolved(&cfg.source)?);
    let mut seen: Vec<PathBuf> = Vec::new();
    for target in &cfg.targets {
        if climbs(target) {
            return Err(AbzugError::BadTarget(target.clone()));
        }
        let place = folded(&resolved(target)?);
        if place.starts_with(&card) || card.starts_with(&place) {
            return Err(AbzugError::BadTarget(target.clone()));
        }
        if seen
            .iter()
            .any(|s| s.starts_with(&place) || place.starts_with(s))
        {
            return Err(AbzugError::BadTarget(target.clone()));
        }
        seen.push(place);
    }
    check_project(cfg.project.as_deref(), &card)
}

/// A project must be one (it holds `projekt.toml`) and lie off the card: a typo must not
/// make a report in a new folder.
fn check_project(project: Option<&Path>, card: &Path) -> Result<(), AbzugError> {
    let Some(project) = project else {
        return Ok(());
    };
    // The report folder too: `unterwegs` as a link onto the card would put the report there.
    let reports = report_dir(project);
    let on_card = climbs(project)
        || folded(&resolved(project)?).starts_with(card)
        || folded(&resolved(&reports)?).starts_with(card);
    if on_card || !project.join(PROJECT_FILE).is_file() {
        return Err(AbzugError::BadProject(project.to_path_buf()));
    }
    Ok(())
}

/// The file every Klappe project folder holds.
const PROJECT_FILE: &str = "projekt.toml";

/// Where `path` really is: its longest existing head resolved by the system (links
/// included), the parts not made yet appended as they are. Callers refuse `..` first, so the
/// parts appended cannot climb back into a folder that exists.
fn resolved(path: &Path) -> Result<PathBuf, AbzugError> {
    let absolute = std::path::absolute(path).map_err(io_at(path))?;
    let mut rest = Vec::new();
    let mut head = absolute.as_path();
    loop {
        if let Ok(real) = head.canonicalize() {
            return Ok(rest
                .iter()
                .rev()
                .fold(real, |acc: PathBuf, part| acc.join(part)));
        }
        let (Some(parent), Some(name)) = (head.parent(), head.file_name()) else {
            return Ok(absolute.clone());
        };
        rest.push(name.to_os_string());
        head = parent;
    }
}

/// `path` in lower case letter by letter, as exFAT and NTFS compare (`Σ` is `σ` also at a
/// word's end, unlike `str::to_lowercase`).
fn folded(path: &Path) -> PathBuf {
    let text: String = path
        .to_string_lossy()
        .chars()
        .flat_map(char::to_lowercase)
        .collect();
    PathBuf::from(text)
}

/// A target or project given with `..`: refused. Through a folder made only while copying,
/// or a link, `..` can end up anywhere, also on the card; no offload needs it.
fn climbs(path: &Path) -> bool {
    path.components().any(|part| part == Component::ParentDir)
}

/// Copies every file to all targets, then verifies what was written.
fn copy_and_verify(
    cfg: &Config,
    files: &[SourceFile],
    rels: &[PathBuf],
    progress: &mut dyn FnMut(&Progress),
) -> Vec<FileOutcome> {
    let bytes_total: u64 = files.iter().map(|f| f.size).sum();
    let begin = Instant::now();
    let mut last = begin;
    let mut done = 0u64;
    let mut outcomes = Vec::with_capacity(files.len());
    for (index, (file, rel)) in files.iter().zip(rels).enumerate() {
        let mut report = |done: u64, force: bool| {
            if !force && last.elapsed() < PROGRESS_EVERY {
                return;
            }
            last = Instant::now();
            let secs = begin.elapsed().as_secs_f64().max(f64::EPSILON);
            progress(&Progress::Copy {
                file: index + 1,
                files: files.len(),
                name: file.name.clone(),
                bytes_done: done,
                bytes_total,
                bytes_per_s: (done as f64 / secs) as u64,
            });
        };
        report(done, true);
        let dests = cfg.targets.iter().map(|t| t.join(rel)).collect();
        let before = done;
        let copied = copy_file(file, dests, &mut |n| {
            done += n;
            report(done, false);
        });
        done = before + file.size;
        outcomes.push(outcome(cfg, file, rel, copied));
    }
    verify_all(&cfg.targets, &mut outcomes, &mut |index, name| {
        progress(&Progress::Verify {
            file: index + 1,
            files: files.len(),
            name: name.to_string(),
        });
    });
    outcomes
}

fn outcome(
    cfg: &Config,
    file: &SourceFile,
    rel: &std::path::Path,
    copied: Result<(u128, Vec<TargetState>), AbzugError>,
) -> FileOutcome {
    let (hash, targets) = match copied {
        Ok((hash, states)) => (Some(hash), states),
        Err(err) => {
            let failed = TargetState::Failed(err.to_string());
            (None, vec![failed; cfg.targets.len()])
        }
    };
    FileOutcome {
        name: file.name.clone(),
        rel: rel.to_path_buf(),
        size: file.size,
        hash,
        modified: file.modified,
        targets,
    }
}

fn manifest_for(target: usize, outcomes: &[FileOutcome], head: &Manifest) -> Manifest {
    let files = outcomes
        .iter()
        .map(|o| ManifestFile {
            path: o.rel.to_string_lossy().replace('\\', "/"),
            size: o.size,
            algorithm: ALGORITHM.to_string(),
            hash: o.hash.map(hex).unwrap_or_default(),
            modified: o.modified.to_string(),
            state: file_state(&o.targets[target]),
        })
        .collect();
    Manifest {
        files,
        ..head.clone()
    }
}

/// Adds this run's files that are right at `target` to its ASC MHL history. A problem is
/// the run's, like a manifest that fails: the copies are made.
fn write_mhl(
    target: &Path,
    index: usize,
    outcomes: &[FileOutcome],
    at: Timestamp,
    sum: &mut Summary,
) {
    let entries: Vec<Entry> = outcomes
        .iter()
        .filter(|o| file_state(&o.targets[index]) == FileState::Ok)
        .filter_map(|o| {
            Some(Entry {
                path: o.rel.to_string_lossy().replace('\\', "/"),
                hash: o.hash?,
                previous: None,
            })
        })
        .collect();
    if entries.is_empty() {
        return;
    }
    let at_target = |path: &str| target.join(path).display().to_string();
    match write_generation(target, &entries, MHL_AUTHOR, at) {
        Ok(written) => {
            for path in &written.failed {
                let line = format!(
                    "ASC MHL: hash differs from an earlier generation: {}",
                    at_target(path)
                );
                sum.problems.push(line);
            }
            for path in &written.left_out {
                let line = format!(
                    "ASC MHL: left out, name not fit for XML: {}",
                    at_target(path)
                );
                sum.problems.push(line);
            }
            if !written.failed.is_empty() || !written.left_out.is_empty() {
                sum.state = FileState::Failed;
            }
        }
        Err(err) => {
            sum.problems.push(format!("ASC MHL not written: {err}"));
            sum.state = FileState::Failed;
        }
    }
}

fn summarize(cfg: &Config, outcomes: &[FileOutcome]) -> Summary {
    let mut sum = Summary {
        files: outcomes.len(),
        bytes: outcomes.iter().map(|o| o.size).sum(),
        copied: 0,
        skipped: 0,
        conflicts: 0,
        failures: 0,
        state: FileState::Ok,
        problems: Vec::new(),
        manifests: Vec::new(),
        project_report: None,
        replaced_device: None,
    };
    for o in outcomes {
        for (target, state) in cfg.targets.iter().zip(&o.targets) {
            let at = target.join(&o.rel).display().to_string();
            match state {
                TargetState::Written => sum.copied += 1,
                TargetState::Skipped => sum.skipped += 1,
                TargetState::Conflict => {
                    sum.conflicts += 1;
                    sum.problems.push(format!("conflict, left alone: {at}"));
                }
                TargetState::Failed(why) => {
                    sum.failures += 1;
                    sum.problems.push(format!("failed: {at}: {why}"));
                }
            }
            sum.state = sum.state.max(file_state(state));
        }
    }
    sum
}

fn project_run(
    cfg: &Config,
    head: &Manifest,
    outcomes: &[FileOutcome],
    sum: &Summary,
    id: String,
) -> Result<ProjectRun, AbzugError> {
    // Klappe reads the targets as folders of this machine: absolute, as typed or not.
    let targets = cfg
        .targets
        .iter()
        .map(|t| Ok(resolved(t)?.display().to_string()))
        .collect::<Result<Vec<_>, AbzugError>>()?;
    let files = outcomes
        .iter()
        .filter(|o| o.targets.iter().all(|t| file_state(t) == FileState::Ok))
        .filter_map(|o| {
            Some(ProjectFile {
                path: o.rel.to_string_lossy().replace('\\', "/"),
                hash: hex(o.hash?),
            })
        })
        .collect();
    Ok(ProjectRun {
        id,
        started: head.started.clone(),
        finished: head.finished.clone(),
        card: head.card.clone(),
        targets,
        file_count: sum.files as u64,
        bytes: sum.bytes,
        state: sum.state,
        files,
    })
}

/// Refuses a run whose folders in a target lead onto the card: a link already in a target,
/// named as a folder the template makes (`v1/A001 -> <card>/A001`) or as `ascmhl`, would be
/// followed.
fn refuse_folders_on_card(cfg: &Config, rels: &[PathBuf]) -> Result<(), AbzugError> {
    let card = folded(&resolved(&cfg.source)?);
    let folders: std::collections::BTreeSet<&Path> =
        rels.iter().filter_map(|rel| rel.parent()).collect();

    for target in &cfg.targets {
        // The ASC MHL history folder too: `ascmhl` as a link would put it on the card.
        let places = folders
            .iter()
            .map(|folder| target.join(folder))
            .chain(std::iter::once(history_dir(target)));
        for place in places {
            if folded(&resolved(&place)?).starts_with(&card) {
                return Err(AbzugError::LinkOntoCard(place));
            }
        }
    }
    Ok(())
}

/// Refuses paths that put two card files on one: a template (`{karte}/{datei}` with
/// DCIM/100CANON/IMG_0001.JPG and DCIM/101CANON/IMG_0001.JPG), or the sorting of the proxies
/// when the card has the proxy folder already. `advice` says what helps.
fn refuse_shared_paths(rels: &[PathBuf], advice: &str) -> Result<(), AbzugError> {
    let mut seen = std::collections::HashSet::new();
    for rel in rels {
        // `A.MOV` and `a.mov` are one file on a target that ignores case.
        if !seen.insert(folded(rel)) {
            return Err(AbzugError::Template(format!(
                "two card files go to {} (upper and lower case count as one); {advice}",
                rel.display()
            )));
        }
    }
    Ok(())
}

/// Offloads the card as `cfg` says. Conflicts and failed files do not stop the run;
/// they are in the `Summary` and the manifests.
pub fn run(cfg: &Config, progress: &mut dyn FnMut(&Progress)) -> Result<Summary, AbzugError> {
    check(cfg)?;
    let started = Zoned::now();
    let card = card_label(cfg);
    let files = scan(&cfg.source)?;
    let mut rels = files
        .iter()
        .map(|f| cfg.template.render(&facts(f, &card)))
        .collect::<Result<Vec<_>, _>>()?;
    refuse_shared_paths(&rels, "add {pfad}")?;
    if cfg.proxies == ProxyPlace::Subfolder {
        place_proxies(&files, &mut rels);
        refuse_shared_paths(&rels, "do not sort the proxies")?;
    }
    refuse_folders_on_card(cfg, &rels)?;
    let outcomes = copy_and_verify(cfg, &files, &rels, progress);

    let finished = Zoned::now();
    let head = Manifest {
        schema: SCHEMA,
        started: started.timestamp().to_string(),
        finished: finished.timestamp().to_string(),
        card,
        source: cfg.source.display().to_string(),
        files: Vec::new(),
    };
    let stamp = started.strftime(STAMP_FORMAT).to_string();
    let mut sum = summarize(cfg, &outcomes);
    for (index, target) in cfg.targets.iter().enumerate() {
        let manifest = manifest_for(index, &outcomes, &head);
        // A target that fails here keeps no one else from their manifest or the summary.
        match write_manifest(target, &stamp, &manifest) {
            Ok(path) => sum.manifests.push(path),
            Err(err) => {
                sum.problems.push(format!("manifest not written: {err}"));
                sum.state = FileState::Failed;
            }
        }
        write_mhl(target, index, &outcomes, finished.timestamp(), &mut sum);
    }
    if let Some(project) = &cfg.project {
        let id = format!("{stamp}-{:09}", started.subsec_nanosecond());
        let entry = project_run(cfg, &head, &outcomes, &sum, id);
        // Like a manifest: the copies are made, so a report that fails is a problem of the
        // run, and the summary still tells which files are not right everywhere.
        let written = entry.and_then(|entry| {
            let (device, replaced) = device_id()?;
            sum.replaced_device = replaced;
            merge_project(project, &device, entry)
        });
        match written {
            Ok(path) => sum.project_report = Some(path),
            Err(err) => {
                sum.problems
                    .push(format!("project report not written: {err}"));
                sum.state = FileState::Failed;
            }
        }
    }
    Ok(sum)
}
