//! What the sorting dialog shows (D-68, M4): the way of every file, what stays and why, and
//! what to know before the files move. Words in the surface's language.

use std::path::Path;

use jiff::tz::TimeZone;
use jiff::Timestamp;
use klappe_material::{
    Catalog, FolderTemplate, Part, Placeholder, ProxyPlace, Recording, Stay, TemplateError,
};
use klappe_store::KlecksRun;
use serde::Serialize;

use super::arrange::{
    is_silent, plan_key, CopyCount, CopyMiss, CopyReport, ListReport, MissReason, Planned,
    SortOptions, Sorting, WaitingChange, DEFAULT_TEMPLATE,
};
use super::{MaterialProblem, Materials};
use crate::catalog::Language;
use crate::error::ServiceError;

/// The templates offered: the key of the name, and the template.
const TEMPLATES: &[(&str, &str)] = &[
    ("material.sort.template.dayRole", DEFAULT_TEMPLATE),
    (
        "material.sort.template.sceneShot",
        "Szene {szene}/{shot}/{rolle}/{datei}",
    ),
    (
        "material.sort.template.dayScene",
        "{tag}/Szene {szene}/{rolle}/{datei}",
    ),
];
const LIST_SEPARATOR: &str = ", ";
/// How many names a warning lists.
const NAMES_SHOWN: usize = 5;
/// How many files a failed copy lists.
const MISSES_SHOWN: usize = 10;
/// The units of a size, each a thousand of the one before.
const SIZE_UNITS: &[&str] = &["B", "kB", "MB", "GB", "TB"];
const SIZE_STEP: f64 = 1000.0;
/// `2026-12-17 10:00`: when a sorting was done.
const DONE_FORMAT: &str = "%Y-%m-%d %H:%M";

/// A template on offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SortTemplate {
    pub label: String,
    pub template: String,
}

/// A line of the preview: a file with its new path, or a recording that stays (`to` is empty).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SortLine {
    pub from: String,
    pub to: String,
    /// Why it stays.
    pub why: String,
}

/// Klecks reads recordings of this source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SortRun {
    pub device: String,
    pub text: String,
    /// No sign of life: the user can give it up.
    pub silent: bool,
}

/// The sorting dialog's data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SortPreview {
    pub template: String,
    pub proxy_folder: bool,
    pub templates: Vec<SortTemplate>,
    /// What is wrong with the template; empty when nothing is.
    pub fault: String,
    pub lines: Vec<SortLine>,
    /// How many files move.
    pub moves: usize,
    /// Names the ways of the files, for `sort_files`.
    pub plan: String,
    pub summary: String,
    /// What to know before; empty for none.
    pub notice: String,
    pub runs: Vec<SortRun>,
    /// Of a copy: how many files it takes, and why the target does not do (empty when it does).
    pub files: usize,
    pub refusal: String,
}

impl Materials {
    /// What sorting source `id` by `options` would do; nothing moves. `None` takes the
    /// project's own options. A template with a mistake is a fault in the preview.
    pub fn sort_preview(
        &self,
        language: Language,
        id: &str,
        options: Option<SortOptions>,
    ) -> Result<SortPreview, ServiceError> {
        let root = self.folder(id)?;
        let options = match options {
            Some(options) => options,
            None => self.sort_options()?,
        };
        let mut preview = SortPreview {
            template: options.template.clone(),
            proxy_folder: options.proxies == ProxyPlace::Subfolder,
            templates: TEMPLATES
                .iter()
                .map(|(key, template)| SortTemplate {
                    label: language.text(key),
                    template: (*template).to_string(),
                })
                .collect(),
            fault: String::new(),
            lines: Vec::new(),
            moves: 0,
            plan: String::new(),
            summary: String::new(),
            notice: String::new(),
            runs: Vec::new(),
            files: 0,
            refusal: String::new(),
        };
        if let Err(error) = FolderTemplate::parse(&options.template) {
            preview.fault = template_text(language, &error);
            return Ok(preview);
        }

        let planned = self.plan_sort(language, id, &options)?;
        preview.moves = planned.plan.moves.len();
        preview.plan = plan_key(&planned.plan.moves);
        preview.summary = summary(language, &planned);
        preview.lines = lines(language, &planned);
        preview.runs = runs(language, &planned, Timestamp::now());
        if preview.moves > 0 {
            preview.notice = list_notice(language, &root);
        }

        Ok(preview)
    }

    /// `sort_preview` for copying the source into `target`: also how much that is, the room
    /// there, and why the target does not do.
    pub fn copy_preview(
        &self,
        language: Language,
        id: &str,
        options: Option<SortOptions>,
        target: &Path,
    ) -> Result<SortPreview, ServiceError> {
        let mut preview = self.sort_preview(language, id, options)?;
        if !preview.fault.is_empty() {
            return Ok(preview);
        }
        if let Err(ServiceError::Material(problem)) = self.check_target(id, target) {
            preview.refusal = problem.text(language);
            return Ok(preview);
        }

        let root = self.folder(id)?;
        let tree = klappe_store::read_source_tree(&root)?;
        let bytes: u64 = tree.files.iter().map(|f| f.size).sum();
        let free = klappe_store::free_bytes(target);
        preview.files = tree.files.len();
        preview.summary = copy_summary(language, &preview.summary, (tree.files.len(), bytes), free);

        let mut notices = Vec::new();
        if free.is_some_and(|free| free < bytes) {
            notices.push(language.text("material.copy.tight"));
        }
        if holds_anything(target) {
            notices.push(language.text("material.copy.notEmpty"));
        }
        if !tree.left_out.is_empty() {
            notices.push(links_text(language, &tree.left_out));
        }
        notices.push(list_notice(language, &root));
        notices.retain(|notice| !notice.is_empty());
        preview.notice = notices.join(" ");

        Ok(preview)
    }
}

/// Whether the folder has an entry: what lies there is read in with the copy.
fn holds_anything(folder: &Path) -> bool {
    std::fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_some())
}

/// `3 file(s) move · 12 file(s), 4.2 GB to copy · 120 GB free there`.
fn copy_summary(
    language: Language,
    ways: &str,
    (files, bytes): (usize, u64),
    free: Option<u64>,
) -> String {
    let all = language
        .text("material.copy.all")
        .replace("{n}", &files.to_string())
        .replace("{size}", &size_text(language, bytes));
    let mut parts = vec![ways.to_string(), all];
    if let Some(free) = free {
        let free = size_text(language, free);
        parts.push(language.text("material.copy.free").replace("{size}", &free));
    }

    parts.join(" · ")
}

/// `4.2 GB`, `4,2 GB` in German; whole bytes without a fraction.
fn size_text(language: Language, bytes: u64) -> String {
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= SIZE_STEP && unit + 1 < SIZE_UNITS.len() {
        size /= SIZE_STEP;
        unit += 1;
    }
    let number = match unit {
        0 => bytes.to_string(),
        _ => format!("{size:.1}"),
    };
    let number = match language {
        Language::German => number.replace('.', ","),
        Language::English => number,
    };

    format!("{number} {}", SIZE_UNITS[unit])
}

/// What the window shows while files are copied.
pub fn copy_progress_text(language: Language, count: &CopyCount) -> String {
    language
        .text("material.copy.progress")
        .replace("{n}", &count.files.to_string())
        .replace("{all}", &count.all_files.to_string())
        .replace("{size}", &size_text(language, count.bytes))
        .replace("{allSize}", &size_text(language, count.all_bytes))
}

/// What stays in view after a copy became the source.
pub fn copied_text(language: Language, report: &CopyReport) -> String {
    let mut text = language
        .text("material.copy.done")
        .replace("{n}", &report.files.to_string())
        .replace("{new}", &report.new_folder.display().to_string())
        .replace("{old}", &report.old_folder.display().to_string());
    if !report.left_out.is_empty() {
        text.push(' ');
        text.push_str(&links_text(language, &report.left_out));
    }

    text
}

/// What stays in view after a copy was undone.
pub fn undone_copy_text(language: Language, left: &Path) -> String {
    language
        .text("material.copy.undone")
        .replace("{name}", &left.display().to_string())
}

fn links_text(language: Language, links: &[String]) -> String {
    language
        .text("material.copy.links")
        .replace("{name}", &some_of(links, NAMES_SHOWN))
}

/// The files that kept the source from changing, one a line.
fn misses_text(language: Language, misses: &[CopyMiss]) -> String {
    let line = |miss: &CopyMiss| {
        let why = match &miss.reason {
            MissReason::Gone => language.text("material.copy.gone"),
            MissReason::Changed => language.text("material.copy.changed"),
            MissReason::Taken => language.text("material.copy.taken"),
            MissReason::Differs => language.text("material.copy.differs"),
            MissReason::Lost => language.text("material.copy.lost"),
            MissReason::Unlisted => language.text("material.copy.unlisted"),
            MissReason::Failed(error) => error.clone(),
        };
        format!("{}: {why}", miss.path)
    };
    let mut lines = vec![language
        .text("material.copy.failed")
        .replace("{n}", &misses.len().to_string())];
    lines.extend(misses.iter().take(MISSES_SHOWN).map(line));
    if let Some(more @ 1..) = misses.len().checked_sub(MISSES_SHOWN) {
        lines.push(format!("… +{more}"));
    }

    lines.join("\n")
}

fn summary(language: Language, planned: &Planned) -> String {
    let count = |key: &str, n: usize| language.text(key).replace("{n}", &n.to_string());
    let (moves, stays) = (planned.plan.moves.len(), planned.plan.stays.len());
    if moves == 0 && stays == 0 {
        return language.text("material.sort.inPlace");
    }

    let mut parts = vec![count("material.sort.moves", moves)];
    if stays > 0 {
        parts.push(count("material.sort.stays", stays));
    }
    parts.join(" · ")
}

/// The files by their old path, the recordings that stay among them.
fn lines(language: Language, planned: &Planned) -> Vec<SortLine> {
    let moving = planned.plan.moves.iter().map(|change| SortLine {
        from: change.from.clone(),
        to: change.to.clone(),
        why: String::new(),
    });
    let staying = planned.plan.stays.iter().map(|(id, stay)| SortLine {
        from: main_path(&planned.catalog, id),
        to: String::new(),
        why: stay_text(language, stay),
    });
    let mut lines: Vec<SortLine> = moving.chain(staying).collect();
    lines.sort_by(|a, b| a.from.cmp(&b.from));

    lines
}

/// The path that names a recording: its original's, else its first file's.
fn main_path(catalog: &Catalog, id: &str) -> String {
    let path = |recording: &Recording| {
        let files = &recording.files;
        let main = files.iter().find(|v| v.part == Part::Original);
        main.or(files.first()).map(|v| v.path.clone())
    };

    catalog
        .recordings
        .iter()
        .find(|r| r.id == id)
        .and_then(path)
        .unwrap_or_else(|| id.to_string())
}

/// The runs of Klecks that keep a recording of this source.
fn runs(language: Language, planned: &Planned, now: Timestamp) -> Vec<SortRun> {
    let here = |run: &&KlecksRun| match &run.recordings {
        Some(ids) => planned
            .catalog
            .recordings
            .iter()
            .any(|r| ids.contains(&r.id)),
        None => true,
    };

    planned
        .runs
        .iter()
        .filter(here)
        .map(|run| {
            let silent = is_silent(run, now);
            let key = match silent {
                true => "material.sort.runSilent",
                false => "material.sort.run",
            };
            SortRun {
                device: run.device.clone(),
                text: language.text(key).replace("{device}", &run.device),
                silent,
            }
        })
        .collect()
}

fn stay_text(language: Language, stay: &Stay) -> String {
    let named = |key: &str, name: &str| language.text(key).replace("{name}", name);

    match stay {
        Stay::Lacks(placeholders) => {
            let names: Vec<String> = placeholders
                .iter()
                .map(|p| language.text(value_key(*p)))
                .collect();
            named("material.sort.lacks", &names.join(LIST_SEPARATOR))
        }
        Stay::Missing(path) => named("material.sort.missing", path),
        Stay::Taken(path) => named("material.sort.taken", path),
        Stay::InUse => language.text("material.sort.inUse"),
    }
}

/// The key of what a recording lacks. Day and date both come from the time it was recorded.
fn value_key(placeholder: Placeholder) -> &'static str {
    match placeholder {
        Placeholder::Day | Placeholder::Date => "material.col.time",
        Placeholder::Scene => "material.col.scene",
        Placeholder::Shot => "material.col.shot",
        Placeholder::Take => "material.col.take",
        Placeholder::Role => "material.col.role",
        Placeholder::Camera => "material.file.camera",
        // Both are always there.
        Placeholder::Source | Placeholder::Folder => "material.sources",
    }
}

/// What is wrong with a template, in words.
pub(super) fn template_text(language: Language, error: &TemplateError) -> String {
    let named = |key: &str, name: &str| language.text(key).replace("{name}", name);

    match error {
        TemplateError::Unknown(name) => named("material.sort.unknown", name),
        TemplateError::Unclosed => language.text("material.sort.unclosed"),
        TemplateError::FileInside => language.text("material.sort.fileInside"),
        TemplateError::BadFolder(name) => named("material.sort.badFolder", name),
    }
}

/// What "undo" would take back: `Last sorted: 12 file(s), 2026-12-17 10:00`.
pub(super) fn undo_text(language: Language, last: &Sorting) -> String {
    let at = last.at().to_zoned(TimeZone::system());
    let (key, files) = match last {
        Sorting::Moved(log) => ("material.sort.last", log.moves.len()),
        Sorting::Copied(log) => ("material.copy.last", log.files.len()),
    };

    language
        .text(key)
        .replace("{n}", &files.to_string())
        .replace("{time}", &at.strftime(DONE_FORMAT).to_string())
}

/// What the status line says after a run.
pub fn sorted_text(language: Language, files: usize, list: &ListReport) -> String {
    done_text(language, "material.sort.done", files, list)
}

/// What the status line says after an undo.
pub fn unsorted_text(language: Language, files: usize, list: &ListReport) -> String {
    done_text(language, "material.sort.undone", files, list)
}

/// What the status line says while files are read for the checksum list.
pub fn list_progress_text(language: Language, done: usize, all: usize) -> String {
    language
        .text("material.sort.listProgress")
        .replace("{n}", &(done + 1).to_string())
        .replace("{all}", &all.to_string())
}

fn done_text(language: Language, key: &str, files: usize, list: &ListReport) -> String {
    let mut parts = vec![language.text(key).replace("{n}", &files.to_string())];
    if list.continued {
        parts.push(language.text("material.sort.listDone"));
    }

    parts.join(" · ")
}

/// What went wrong with the checksum list, to stay in view after the status line moved on;
/// empty for nothing.
pub fn list_warning(language: Language, list: &ListReport) -> String {
    let named = |key: &str, name: &str| language.text(key).replace("{name}", name);
    let mut parts = Vec::new();
    if let Some(copy) = &list.taken_back {
        let copy = copy.display().to_string();
        parts.push(named("material.copy.takenBack", &copy));
    }
    if !list.changed.is_empty() {
        let changed = some_of(&list.changed, NAMES_SHOWN);
        parts.push(named("material.sort.listChanged", &changed));
    }
    if let Some(fault) = &list.fault {
        parts.push(named("material.sort.listFault", fault));
    }
    if !list.unread.is_empty() {
        let unread = some_of(&list.unread, NAMES_SHOWN);
        parts.push(named("material.sort.listUnread", &unread));
    }
    if !list.left_out.is_empty() {
        let left_out = some_of(&list.left_out, NAMES_SHOWN);
        parts.push(named("material.sort.listLeftOut", &left_out));
    }

    parts.join("\n")
}

/// Why a source is not read, sorted or copied for now.
fn waiting_change(language: Language, change: &WaitingChange) -> String {
    let (key, lost) = match &change.lost {
        Some(lost) => ("material.copy.waitsBoth", lost.display().to_string()),
        None => ("material.copy.waits", String::new()),
    };

    language
        .text(key)
        .replace("{old}", &change.old_folder.display().to_string())
        .replace("{new}", &change.new_folder.display().to_string())
        .replace("{lost}", &lost)
        .replace("{name}", &change.missing.display().to_string())
}

/// The first names, and how many more: "A.NEV, B.NEV … +12".
fn some_of(names: &[String], most: usize) -> String {
    let shown = names[..names.len().min(most)].join(LIST_SEPARATOR);
    match names.len().saturating_sub(most) {
        0 => shown,
        more => format!("{shown} … +{more}"),
    }
}

/// What to know about the lists an offload left in `root`; empty when there are none.
fn list_notice(language: Language, root: &Path) -> String {
    let mut parts = Vec::new();
    if klappe_mhl::has_history(root) {
        parts.push(language.text("material.sort.continues"));
    }
    if klappe_store::has_offload_lists(root) {
        parts.push(language.text("material.sort.lists"));
    }

    parts.join(" ")
}

impl MaterialProblem {
    /// The words of a refusal of sorting; `None` for another problem.
    pub(super) fn sort_text(&self, language: Language) -> Option<String> {
        Some(match self {
            MaterialProblem::Template(error) => template_text(language, error),
            MaterialProblem::PlanChanged => language.text("error.sortChanged"),
            MaterialProblem::NothingSorted => language.text("error.nothingSorted"),
            MaterialProblem::UndoChanged => language.text("error.undoChanged"),
            MaterialProblem::MovingElsewhere => language.text("error.movingElsewhere"),
            MaterialProblem::SortedGone => language.text("error.sortedGone"),
            MaterialProblem::SortedDeleted => language.text("error.sortedDeleted"),
            MaterialProblem::PlaceTaken(path) => {
                language.text("error.placeTaken").replace("{name}", path)
            }
            MaterialProblem::InUse => language.text("error.sortInUse"),
            _ => return self.copy_refusal(language),
        })
    }

    /// The words of a refusal of copying; `None` for another problem.
    fn copy_refusal(&self, language: Language) -> Option<String> {
        let named = |key: &str, name: &str| language.text(key).replace("{name}", name);

        Some(match self {
            MaterialProblem::TargetNoFolder => language.text("error.copyNoFolder"),
            MaterialProblem::TargetInSource => language.text("error.copyInSource"),
            MaterialProblem::TargetIsSource(folder) => named("error.copyIsSource", folder),
            MaterialProblem::NothingToCopy => language.text("error.copyNothing"),
            MaterialProblem::CopyFailed(misses) => misses_text(language, misses),
            MaterialProblem::CopyCancelled => language.text("error.copyCancelled"),
            MaterialProblem::TargetGone => language.text("error.copyTargetGone"),
            MaterialProblem::TargetFull => language.text("error.copyTargetFull"),
            MaterialProblem::OldFolderGone(path) => named("error.oldFolderGone", path),
            MaterialProblem::ChangeWaits(change) => waiting_change(language, change),
            _ => return None,
        })
    }
}
