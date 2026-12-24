//! Reads and writes a Klappe project folder (FORMAT.md).
//!
//! ```text
//! save(dir, project, script) ──► store ──► projekt.toml, figuren.toml, drehorte/, szenen.toml, szenen/, breakdown/, personen.toml, kontakte.toml, drehplan/
//! load(dir)                  ◄──         drehbuch.fountain
//! convert_older(dir)         ──►         format 5 or agency texts in today's form (convert.rs); load and check_format refuse both
//! add_image(dir, file)       ───►         bilder/ (the user's images; `save` never deletes them)
//! add_photo(dir, jpeg)       ───►         fotos/ (photos; `save` never deletes them)
//! save_backup(dir, ..)       ──► store ──► .sicherung/ (the same files; load_backup, drop_backup)
//! load_places, save_places   ◄──►          orte.toml (the scripted locations; never part of a save)
//! load_library, save_library ◄──►          bibliothek.toml, or any library file to pass on
//!                            builtin_templates, vorlagen.toml (the project's own templates)
//! load_template_file, save_template_file ◄──► vorlagen.toml, or any template file to pass on
//! read_tree, encode_tree, load_tree, write_changes   a folder as bytes, what a save writes, reading such bytes as a project, writing only what changed (disk.rs)
//! read_catalogs, write_catalog, read_source_paths, scan_folder, probe_folder   the material sources (material.rs): the catalogues of `material/` as bytes, this machine's folders for them, the scan and the metadata of a source folder; read_offload_runs, read_taken_runs, write_taken_runs, offload_stamp: the report of klappe-abzug and the runs taken from it
//! read_move_logs, write_move_log, remove_move_log, move_file, file_place, sync_moves, lock_moves, Spelling   files of a source moved into other folders, with the log that undoes it and the lock against a second window, and how the project sorts (material/arrange.rs); read_source_tree, copy_checked, folders_overlap, free_bytes, read_copy_logs, write_copy_log, remove_copy_log: a source copied to another folder, each copy proven, and the log of the change (material/arrange/copy.rs); read_klecks_runs, remove_klecks_run: the recordings Klecks is reading (material/klecks.rs)
//! sync_files, read_sync_file, write_sync_file, remove_sync_file, state_file, read_state, write_state, remove_state, konto_file, read_konto, write_konto, remove_konto, sync_key, move_sync_files, SyncFile   the WebDAV sync's files (abgleich.rs): the project's files with hashes, one file by its plain relative path, the sync state and the account outside the project
//! read_device_files, write_device_file, this_device, take_replaced_device   the files of Klappe Companion's modules in `unterwegs/` as bytes, and this machine's device id (unterwegs.rs)
//! write_atomic, write_tree, project_mtime, ..  whole-folder file operations (tree.rs)
//! read_files, folder_size, free_sibling, free_numbered, set_aside, move_folder, move_to_trash   a folder as bytes, its size, a free name beside it, renamed to one, moved (copied and trashed across disks), the system trash (folder.rs)
//! keep_replaced(dir, at, files) ──► .verdraengt/<at>/ (outside files a save replaces or removes)
//! ```
//!
//! Depends on the model only; knows nothing of Stellprobe or the script parser.

mod abgleich;
mod breakdown;
mod camera;
mod characters;
mod checks;
mod convert;
mod disk;
mod error;
mod files;
mod folder;
mod images;
mod library;
mod light;
mod lock;
mod material;
mod partial;
mod photos;
mod places;
mod register;
mod schedule;
mod sun;
mod team;
mod template;
mod tree;
mod unterwegs;
mod versions;
mod vfx;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use klappe_model::{
    Autocorrect, Element, FormatChecks, LineTemplate, Location, Look, Numbering, PageLines,
    PaperSetup, Project, SavedView, Scene, ScriptSetup, Strand, Team, VfxPoint, WordLists,
    FORMAT_VERSION,
};
use serde::{Deserialize, Serialize};

pub use abgleich::{
    konto_file, move_sync_files, read_konto, read_state, read_sync_file, remove_konto,
    remove_state, remove_sync_file, state_file, sync_files, sync_hash, sync_key, write_konto,
    write_state, write_sync_file, SyncFile,
};
pub use camera::builtin_camera_presets;
use characters::{encode_characters, load_characters};
pub use characters::{load_figures, save_characters};
use checks::{check_gazes, check_labels, check_sets, check_shot_images};
pub use convert::{convert_older, convert_people, TEXT_AGENCY_VERSION};
pub use disk::{
    encode_tree, file_name, kind_of, load_tree, read_tree, write_changes, FileKind, Tree,
};
pub use error::StoreError;
pub use files::{load_fadein_file, load_script_file};
use files::{Dir, Kind};
pub use folder::{
    folder_size, free_numbered, free_sibling, keep_replaced, move_folder, move_to_trash,
    read_files, set_aside,
};
pub use images::{
    add_image, add_image_bytes, image_size, image_stamp, is_image_path, read_image, ImageStamp,
};
pub use klappe_imagehead::Unprintable;
pub use library::{builtin_forms, builtin_library, load_library, save_library};
pub use light::builtin_lights;
pub use lock::{load_lock, save_lock};
pub use material::{
    config_dir, copy_checked, file_place, folder_id, folders_overlap, free_bytes,
    has_offload_lists, holds_file, lock_moves, move_file, offload_stamp, probe_folder,
    read_catalogs, read_copy_logs, read_klecks_runs, read_move_logs, read_offload_runs,
    read_sort_settings, read_source_paths, read_source_tree, read_taken_runs, remove_copy_log,
    remove_klecks_run, remove_move_log, scan_folder, sources_file, sync_moves, write_catalog,
    write_copy_log, write_move_log, write_sort_settings, write_source_paths, write_taken_runs,
    CopiedFile, CopyFault, CopyJob, CopyLog, CopyPlan, CopyState, FileMove, FilePlace, FileProbe,
    FolderId, KlecksRun, MoveLock, MoveLog, MoveState, OffloadRun, Probe, RunState, Scanned,
    SortSettings, SourcePaths, SourceTree, Spelling, Tool, TreeFile,
};
pub use partial::{
    save_autocorrect, save_contd, save_continued, save_page_lines, save_register,
    save_scene_numbering, save_script, save_settings,
};
pub use photos::{add_photo, is_photo_path};
pub use places::{load_places, save_places};
pub use template::{builtin_templates, check_template, load_template_file, save_template_file};
pub use tree::{is_empty_dir, project_mtime, remove_prefixed, write_atomic, write_new, write_tree};
pub use unterwegs::{read_device_files, take_replaced_device, this_device, write_device_file};
pub use versions::{
    load_version_text, load_versions, remove_version_text, save_version_text, save_versions,
};
pub use vfx::builtin_vfx;

/// Whether `id` may name a location or scene file on every system (FORMAT.md, Ids).
pub fn is_safe_id(id: &str) -> bool {
    files::safe_name(id)
}

/// The screenplay file of the project folder `dir`.
pub fn script_path(dir: &Path) -> PathBuf {
    dir.join(SCRIPT_FILE)
}

const PROJECT_FILE: &str = "projekt.toml";
const CHARACTERS_FILE: &str = "figuren.toml";
const PLACES_FILE: &str = "orte.toml";
const LIBRARY_FILE: &str = "bibliothek.toml";
const TEMPLATES_FILE: &str = "vorlagen.toml";
const SCRIPT_FILE: &str = "drehbuch.fountain";
const LOCK_FILE: &str = "nummern.toml";
/// The locked versions of the screenplay: the list, and the folder of their texts.
const VERSIONS_FILE: &str = "drehbuch/fassungen.toml";
const VERSIONS_DIR: &str = "drehbuch/fassungen";
const VERSION_EXT: &str = "fountain";
const LOCATIONS_DIR: &str = "drehorte";
const SCENES_DIR: &str = "szenen";
const SCENES_FILE: &str = "szenen.toml";
/// The breakdown (D-22): its elements, and a sheet file per scene named by the scene.
const ELEMENTS_FILE: &str = "breakdown/elemente.toml";
/// The looks' file (`looks.toml`), also in the breakdown folder.
const LOOKS_FILE: &str = "breakdown/looks.toml";
const SHEETS_DIR: &str = "breakdown/szenen";
/// The team (Besetzung/Team): persons and casting, and the contacts apart from them.
const PEOPLE_FILE: &str = "personen.toml";
const CONTACTS_FILE: &str = "kontakte.toml";
/// The shooting schedule: a file per version, named by its id.
const SCHEDULES_DIR: &str = "drehplan";
const IMAGES_DIR: &str = "bilder";
/// Folder of the unsaved-changes backup inside a project folder (FORMAT.md).
const BACKUP_DIR: &str = ".sicherung";
/// Where a new backup is built; it replaces `BACKUP_DIR` as a whole.
const BACKUP_NEW_DIR: &str = ".sicherung.neu";
/// Written last into `BACKUP_NEW_DIR`: only then the folder is complete.
const BACKUP_DONE_FILE: &str = "fertig";
/// The old backup while a finished `BACKUP_NEW_DIR` takes its place.
const BACKUP_OLD_DIR: &str = ".sicherung.alt";
const TOML_EXT: &str = "toml";
const JSON_EXT: &str = "json";

/// What a project folder holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub project: Project,
    /// The screenplay as Fountain text; `None` if the folder has no `drehbuch.fountain`.
    pub script: Option<String>,
    /// What loaded but is odd (see `LoadNote`); empty for a sound project.
    pub notes: Vec<LoadNote>,
}

/// Something odd about a project that still loaded, for the surface to tell the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadNote {
    /// `szenen/<id>.json` has no entry in `szenen.toml`; it was taken in as a scene that is
    /// not in the book.
    OrphanScene { id: String },
    /// The conversion (`convert_older`) found the agency text `text` at `person`, who has the
    /// agency `kept` already: that one stays, `text` is in the list of agencies.
    AgencyText {
        person: String,
        text: String,
        kept: String,
    },
}

/// `projekt.toml`.
#[derive(Serialize, Deserialize)]
struct Header {
    format_version: u32,
    title: String,
    /// The id of the active version of the shooting schedule; left out while none is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    aktiver_drehplan: Option<String>,
    /// The schedule's free lines kept to insert again, each a `[[drehplan_vorlage]]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    drehplan_vorlage: Vec<LineTemplate>,
    /// Left out while it is the default, so older projects save unchanged.
    #[serde(default, skip_serializing_if = "is_default_paper")]
    paper: PaperSetup,
    /// Left out while it is the default (LH-76).
    #[serde(default, skip_serializing_if = "is_default_numbering")]
    numbering: Numbering,
    /// A table of its own, left out while it is the default.
    #[serde(default, skip_serializing_if = "is_default_script")]
    script: ScriptSetup,
    /// Which format checks run; a table of its own, left out while all are on (K-23).
    #[serde(default, skip_serializing_if = "is_default_checks")]
    format_checks: FormatChecks,
    /// What typing corrects; a table of its own, left out while all are on (K-25).
    #[serde(default, skip_serializing_if = "is_default_autocorrect")]
    autocorrect: Autocorrect,
    /// The project's own words; a table of its own, left out while empty (K-24).
    #[serde(default, skip_serializing_if = "WordLists::is_empty")]
    words: WordLists,
    /// The screenplay PDF's head and foot; a table of its own, left out while the default (K-38).
    #[serde(default, skip_serializing_if = "is_default_lines")]
    page_lines: PageLines,
    /// The saved views (LH-119), each an `[[ansicht]]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ansicht: Vec<SavedView>,
    /// The threads of the story (K-43), each a `[[strang]]`, in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    strang: Vec<Strand>,
    /// The project's own VFX checklist (LH-125), each point a `[[vfx]]`; left out while the
    /// project uses the standard list, so an emptied list is `vfx = []`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vfx: Option<Vec<VfxPoint>>,
}

fn is_default_numbering(numbering: &Numbering) -> bool {
    *numbering == Numbering::default()
}

fn is_default_script(script: &ScriptSetup) -> bool {
    *script == ScriptSetup::default()
}

fn is_default_autocorrect(rules: &Autocorrect) -> bool {
    *rules == Autocorrect::default()
}

fn is_default_checks(checks: &FormatChecks) -> bool {
    *checks == FormatChecks::default()
}

fn is_default_lines(lines: &PageLines) -> bool {
    *lines == PageLines::default()
}

fn is_default_paper(paper: &PaperSetup) -> bool {
    *paper == PaperSetup::default()
}

/// Only the version of `projekt.toml`: read first, so a newer file reports its version even
/// if its other fields changed.
#[derive(Deserialize)]
struct Version {
    format_version: u32,
}

/// `projekt.toml` read and checked.
fn read_header(dir: &Path) -> Result<Header, StoreError> {
    let path = dir.join(PROJECT_FILE);
    let header: Header = files::read_toml(&path)?;
    let checked = check_views(&header.ansicht)
        .and_then(|()| header.vfx.as_deref().map_or(Ok(()), vfx::check_vfx))
        .and_then(|()| check_strands(&header.strang));
    checked.map_err(|message| StoreError::Parse { path, message })?;

    Ok(header)
}

/// Only the current format version is read: a newer one belongs to a newer program, and an older
/// one is not migrated here. A folder `convert_older` still has to convert counts as format 5.
fn check_version(dir: &Path, found: u32) -> Result<(), StoreError> {
    let supported = FORMAT_VERSION;
    if let Some(path) = convert::unconverted(dir, found) {
        return Err(StoreError::OlderFormat {
            path,
            found: TEXT_AGENCY_VERSION,
            supported,
        });
    }

    let path = dir.join(PROJECT_FILE);
    match found.cmp(&supported) {
        std::cmp::Ordering::Greater => Err(StoreError::NewerFormat {
            path,
            found,
            supported,
        }),
        std::cmp::Ordering::Less => Err(StoreError::OlderFormat {
            path,
            found,
            supported,
        }),
        std::cmp::Ordering::Equal => Ok(()),
    }
}

/// Refuses the folder `dir` when its `projekt.toml` names another format version, e.g. brought
/// back by an older program while the project is open: nothing may be written into it. A file
/// that is gone or cannot be read passes: whoever reads it says what is wrong.
pub fn check_format(dir: &Path) -> Result<(), StoreError> {
    match files::read_toml::<Version>(&dir.join(PROJECT_FILE)) {
        Ok(version) => check_version(dir, version.format_version),
        Err(_) => Ok(()),
    }
}

/// Reads the project folder `dir`. Locations come back sorted by id, scenes in the order of
/// `szenen.toml`. A project of another format version, or with Git conflict markers in
/// `szenen.toml`, is refused.
pub fn load(dir: &Path) -> Result<Loaded, StoreError> {
    let version: Version = files::read_toml(&dir.join(PROJECT_FILE))?;
    check_version(dir, version.format_version)?;
    let header = read_header(dir)?;

    let characters = load_characters(dir)?;

    let library_path = dir.join(LIBRARY_FILE);
    let library = match files::exists(&library_path)? {
        true => load_library(&library_path)?,
        false => Vec::new(),
    };

    let templates = template::load_templates(&dir.join(TEMPLATES_FILE))?;

    let locations = load_all::<Location>(&dir.join(LOCATIONS_DIR), Kind::Toml, |l| &l.id)?;
    check_sets(&dir.join(LOCATIONS_DIR), &locations)?;
    let (mut scenes, notes) = load_scenes(dir)?;
    let (elements, looks, team) = load_production(dir, &mut scenes)?;
    let script = files::read_optional(&dir.join(SCRIPT_FILE))?;

    Ok(Loaded {
        project: Project {
            title: header.title,
            paper: header.paper,
            numbering: header.numbering,
            script: header.script,
            format_checks: header.format_checks,
            autocorrect: header.autocorrect,
            words: header.words,
            page_lines: header.page_lines,
            views: header.ansicht,
            strands: header.strang,
            vfx: header.vfx,
            elements,
            team,
            looks,
            schedules: schedule::load(dir)?,
            active_schedule: header.aktiver_drehplan,
            line_templates: header.drehplan_vorlage,
            characters: characters.figur,
            not_figures: characters.not_figures,
            locations,
            scenes,
            library,
            templates,
        },
        script,
        notes,
    })
}

/// The breakdown's elements and looks and the team: what the production adds to the book.
fn load_production(
    dir: &Path,
    scenes: &mut [Scene],
) -> Result<(Vec<Element>, Vec<Look>, Team), StoreError> {
    let (elements, looks) = breakdown::load(dir, scenes)?;

    Ok((elements, looks, team::load(dir)?))
}

/// Writes `project` into `dir`, creating it if needed (the one write that makes a project folder). Each file is replaced atomically;
/// location and scene files of other ids are removed, and `bibliothek.toml` and `vorlagen.toml`
/// when the project has no own objects or templates. `script: None` leaves an existing
/// `drehbuch.fountain` untouched. `orte.toml` is not the project's: only `save_places` writes
/// it, from the file as it is, so a save never undoes an answer another program gave.
pub fn save(dir: &Path, project: &Project, script: Option<&str>) -> Result<(), StoreError> {
    // Encode everything first: a document that cannot be encoded fails before any file changes.
    let (writes, optional) = encode_project(dir, project)?;

    for (path, bytes) in &writes {
        files::write_atomic(path, bytes)?;
    }

    // None left: the file goes, so the folder shows what the project holds.
    for (path, _) in optional.iter().filter(|(_, bytes)| bytes.is_none()) {
        files::remove_file(path)?;
    }

    let keep: HashSet<&str> = project.locations.iter().map(|l| l.id.as_str()).collect();
    Dir::new(dir.join(LOCATIONS_DIR), Kind::Toml).remove_except(&keep)?;
    let keep: HashSet<&str> = project.scenes.iter().map(|s| s.id.as_str()).collect();
    Dir::new(dir.join(SCENES_DIR), Kind::Json).remove_except(&keep)?;
    Dir::new(dir.join(SHEETS_DIR), Kind::Toml).remove_except(&breakdown::kept(project))?;
    Dir::new(dir.join(SCHEDULES_DIR), Kind::Toml).remove_except(&schedule::kept(project))?;

    if let Some(text) = script {
        files::write_atomic(&dir.join(SCRIPT_FILE), text.as_bytes())?;
    }

    Ok(())
}

/// Every file of `project` with its content, and the optional files (`None`: to be removed).
fn encode_project(
    dir: &Path,
    project: &Project,
) -> Result<(Vec<FileWrite>, Vec<OptionalFile>), StoreError> {
    // Ids become file names: check all before the first write.
    check_ids(project.locations.iter().map(|l| l.id.as_str()))?;
    check_ids(project.scenes.iter().map(|s| s.id.as_str()))?;

    let mut writes = Vec::new();

    writes.push(encode_header(dir, project)?);

    writes.push(encode_characters(dir, project)?);

    let optional = optional_files(dir, project)?;
    writes.extend(optional.iter().filter_map(|(path, bytes)| {
        let bytes = bytes.clone()?;
        Some((path.clone(), bytes))
    }));

    let locations = Dir::new(dir.join(LOCATIONS_DIR), Kind::Toml);
    for location in &project.locations {
        writes.push(locations.encode(&location.id, location)?);
    }

    writes.extend(register::encode(dir, &project.scenes)?);
    writes.extend(schedule::encode(dir, project)?);

    Ok((writes, optional))
}

/// `projekt.toml` of `project` with its path.
fn encode_header(dir: &Path, project: &Project) -> Result<(PathBuf, Vec<u8>), StoreError> {
    let header = Header {
        format_version: FORMAT_VERSION,
        title: project.title.clone(),
        aktiver_drehplan: schedule::active(project).map(str::to_owned),
        drehplan_vorlage: project.line_templates.clone(),
        paper: project.paper,
        numbering: project.numbering,
        script: project.script,
        format_checks: project.format_checks,
        autocorrect: project.autocorrect,
        words: project.words.clone(),
        page_lines: project.page_lines.clone(),
        ansicht: project.views.clone(),
        strang: project.strands.clone(),
        vfx: project.vfx.clone(),
    };
    let path = dir.join(PROJECT_FILE);
    check_strands(&project.strands).map_err(|message| StoreError::Encode {
        path: path.clone(),
        message,
    })?;
    if let Some(points) = &project.vfx {
        vfx::check_vfx(points).map_err(|message| StoreError::Encode {
            path: path.clone(),
            message,
        })?;
    }
    let bytes = files::encode_toml(&path, &header)?;

    Ok((path, bytes))
}

/// A file's path with the content to write.
type FileWrite = (PathBuf, Vec<u8>);

/// A file's path with its content, or `None` when there is to be no file.
type OptionalFile = (PathBuf, Option<Vec<u8>>);

/// The files that exist only while there are entries: own objects and own templates, each
/// with its content, or `None` when there are none.
fn optional_files(dir: &Path, project: &Project) -> Result<Vec<OptionalFile>, StoreError> {
    let library_path = dir.join(LIBRARY_FILE);
    let templates_path = dir.join(TEMPLATES_FILE);
    let library = match project.library.is_empty() {
        true => None,
        false => Some(library::encode(&library_path, &project.library)?),
    };
    let templates = match project.templates.is_empty() {
        true => None,
        false => Some(template::encode(&templates_path, &project.templates)?),
    };

    let sheets = breakdown::encode(dir, project)?;
    let mut files = vec![(library_path, library), (templates_path, templates)];
    files.extend(sheets);
    files.extend(team::encode(dir, &project.team)?);

    Ok(files)
}

/// Writes `project` as a backup into `dir/.sicherung`, in the project format. The project
/// files stay as they are, so the user alone decides what a save changes (LH-05).
///
/// A backup folder counts only with its marker `fertig`: it is written last and removed
/// first, so a crash while writing or deleting never leaves a readable half.
///
/// ```text
/// 1. promote a finished .sicherung.neu left by a crash (see 3.)
/// 2. build .sicherung.neu/, last file `fertig`   (crash: old .sicherung stays valid)
/// 3. promote: .sicherung -> .sicherung.alt       (crash: .sicherung.neu is finished)
///             .sicherung.neu -> .sicherung
///             remove .sicherung.alt
/// ```
pub fn save_backup(dir: &Path, project: &Project, script: Option<&str>) -> Result<(), StoreError> {
    files::require_dir(dir)?;
    let new = dir.join(BACKUP_NEW_DIR);

    // A finished leftover may be the only copy: keep it before anything else is deleted.
    promote(dir)?;
    // What is left has no marker: a crashed write.
    remove_backup(&new)?;
    save(&new, project, script)?;
    files::write_atomic(&new.join(BACKUP_DONE_FILE), b"")?;

    promote(dir)
}

/// Older files may give a reflector or flag the power of the lamp it was switched from.
fn clear_passive_power(scenes: &mut [Scene]) {
    let lights = scenes
        .iter_mut()
        .flat_map(|s| &mut s.plans)
        .flat_map(|p| &mut p.lights);
    for light in lights.filter(|l| !l.kind.gives_light()) {
        light.power_w = 0.0;
    }
}

/// Reads the backup of `dir`; `None` if there is none. Only a folder with the marker `fertig`
/// counts. A finished `.sicherung.neu` is newer than `.sicherung` and wins.
pub fn load_backup(dir: &Path) -> Result<Option<Loaded>, StoreError> {
    for name in [BACKUP_NEW_DIR, BACKUP_DIR] {
        let folder = dir.join(name);
        if files::exists(&folder.join(BACKUP_DONE_FILE))? {
            return load(&folder).map(Some);
        }
    }

    Ok(None)
}

/// Removes the backup of `dir` and any leftover of a write; no backup is not an error.
pub fn drop_backup(dir: &Path) -> Result<(), StoreError> {
    for name in [BACKUP_NEW_DIR, BACKUP_DIR, BACKUP_OLD_DIR] {
        remove_backup(&dir.join(name))?;
    }

    Ok(())
}

/// Makes a finished `.sicherung.neu` the backup `.sicherung`; nothing if there is none.
fn promote(dir: &Path) -> Result<(), StoreError> {
    let (new, current, old) = (
        dir.join(BACKUP_NEW_DIR),
        dir.join(BACKUP_DIR),
        dir.join(BACKUP_OLD_DIR),
    );

    remove_backup(&old)?;
    if !files::exists(&new.join(BACKUP_DONE_FILE))? {
        return Ok(());
    }

    if files::exists(&current)? {
        files::rename(&current, &old)?;
    }
    files::rename(&new, &current)?;

    remove_backup(&old)
}

/// Deletes a backup folder: the marker first (atomic, the folder is invalid from then on),
/// then the rest, so a crash in between leaves nothing that reads as a backup.
fn remove_backup(folder: &Path) -> Result<(), StoreError> {
    files::remove_file(&folder.join(BACKUP_DONE_FILE))?;
    files::remove_dir(folder)
}

/// Reads every file of a kind in `dir`, sorted by file name; the id inside must match it.
pub(crate) fn load_all<T>(
    dir: &Path,
    kind: Kind,
    id_of: impl Fn(&T) -> &String,
) -> Result<Vec<T>, StoreError>
where
    T: for<'de> Deserialize<'de>,
{
    let dir = Dir::new(dir.to_path_buf(), kind);
    let mut items = Vec::new();

    for (stem, path) in dir.list()? {
        let item: T = dir.read(&path)?;
        let found = id_of(&item);
        if *found != stem {
            return Err(StoreError::IdMismatch {
                path,
                found: found.clone(),
            });
        }
        items.push(item);
    }

    Ok(items)
}

/// Saved views (LH-119): an id and a name each, and no id twice.
fn check_views(views: &[SavedView]) -> Result<(), String> {
    for (index, view) in views.iter().enumerate() {
        if view.id.trim().is_empty() || view.name.trim().is_empty() {
            return Err("a saved view needs an id and a name".to_owned());
        }
        if views[..index]
            .iter()
            .any(|other| other.id.to_lowercase() == view.id.to_lowercase())
        {
            return Err(format!("{}: saved view twice", view.id));
        }
    }

    Ok(())
}

/// Every strand has an id of its own.
fn check_strands(strands: &[Strand]) -> Result<(), String> {
    let ids = strands.iter().map(|s| s.id.as_str());

    files::check_entry_ids(ids, "a strand has no id")
}

/// The register of the project `dir`, its labels and shot pictures checked.
fn load_scenes(dir: &Path) -> Result<(Vec<Scene>, Vec<LoadNote>), StoreError> {
    let (mut scenes, notes) = register::load(dir)?;

    check_labels(&dir.join(SCENES_DIR), &scenes)?;
    check_gazes(&dir.join(SCENES_DIR), &scenes)?;
    clear_passive_power(&mut scenes);
    check_shot_images(&dir.join(SCENES_DIR), &scenes)?;

    Ok((scenes, notes))
}

/// Rejects ids that are unsafe as file names (path traversal) or used twice.
pub(crate) fn check_ids<'a>(ids: impl Iterator<Item = &'a str>) -> Result<(), StoreError> {
    let mut seen: HashSet<String> = HashSet::new();

    for id in ids {
        if !files::safe_name(id) {
            return Err(StoreError::BadId { id: id.to_owned() });
        }
        // Case-insensitive file systems (macOS, Windows) would merge `A` and `a`.
        if !seen.insert(id.to_lowercase()) {
            return Err(StoreError::DuplicateId { id: id.to_owned() });
        }
    }

    Ok(())
}
