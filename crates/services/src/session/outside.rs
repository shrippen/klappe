//! Changes made to the project folder outside the session (the terminal beside the window, a
//! Git pull, a text editor), and what a save writes of its own.
//!
//! ```text
//!            disk (last read or written)      own (the session's encoding at that moment)
//! check:     disk_now != disk  ──► changed outside
//!            encode(now) != own ─► changed by the session
//!            outside only ──► taken over     both ──► asked (`Saved::Conflict`)
//!            deleted outside ──► asked; then nothing of this check is taken over
//! save:      writes the files where encode(now) != disk, nothing else
//! overwrite: first copies to `.verdraengt/<time>/` each outside version `check` came across
//!            (`noted`) that differs from encode(now)
//! ```
//!
//! A file is a unit of change (`klappe_store::read_tree`). Normalisation on load (a hand
//! formatted file written the way the program writes it) is no own change: it counts against
//! `own`, which is taken after it. `orte.toml` and `nummern.toml` are read along, never own.
//! The list of versions is watched, but never own: no save writes or removes it.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Zoned;
use klappe_model::Version;
use klappe_store::{file_name, kind_of, FileKind, Loaded, Tree};

use super::settle::{self, Sides, Verdict};
use super::word_lists;
use super::Session;
use crate::error::ServiceError;
use crate::figure_file;
use crate::shot_edit;

pub(super) const PROJECT_FILE: &str = single(FileKind::Project);
pub(super) const FIGURES_FILE: &str = single(FileKind::Figures);
pub(super) const REGISTER_FILE: &str = single(FileKind::Register);
pub(super) const SCRIPT_FILE: &str = single(FileKind::Script);
pub(super) const VERSIONS_FILE: &str = single(FileKind::Versions);
/// The local time naming a folder of `.verdraengt/`; no `:`, which Windows forbids.
const REPLACED_STAMP: &str = "%Y-%m-%d-%H%M%S";

/// The store's name for a kind with one file; the store alone knows file names. A kind with
/// many files gets "", which `kind_of` never matches (guarded by `single_files_are_named`).
const fn single(kind: FileKind) -> &'static str {
    match file_name(kind) {
        Some(name) => name,
        None => "",
    }
}

/// What `save` does when a file changed outside and in the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnOutside {
    /// Writes nothing and says so (`Saved::Conflict`).
    Ask,
    /// Writes the session's version of that file.
    Overwrite,
}

/// What `save` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saved {
    Done,
    /// A file changed outside and in the session; nothing was written (`OnOutside::Ask`).
    Conflict,
}

/// What happened to a file outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutsideChange {
    Edited,
    Deleted,
}

/// A file of the project folder, named for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideFile {
    pub kind: FileKind,
    /// Below the project folder, `/` between the parts (`szenen/ab12.json`).
    pub name: String,
    pub change: OutsideChange,
}

/// What `check` found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outside {
    /// Changed outside only: now the session's.
    pub taken: Vec<OutsideFile>,
    /// Held: changed outside and in the session, or deleted outside; with a deletion, every
    /// other outside change too. The session's version stays, nothing is lost yet.
    pub both: Vec<OutsideFile>,
}

/// What a writer of one file knows before it writes (`Session::before`).
#[derive(Debug, Clone, Copy)]
pub(super) struct Before {
    /// The session had changed the file itself.
    mine: bool,
    /// The file differs from what the session last saw and was not taken over: an open conflict.
    held: bool,
}

/// What the session had last seen of the folder, and of it as its own, at one moment.
#[derive(Debug)]
pub(super) struct Baseline {
    disk: Tree,
    own: Tree,
    figures: figure_file::Figures,
}

/// A file as another program left it, kept until a save of the whole project: the session
/// may count it as seen without holding its content (a sheet of a deleted scene, a second
/// figure of one name, hand formatting).
#[derive(Debug)]
pub(super) struct Noted {
    outside: Vec<u8>,
    /// What the folder was last found or left to hold; other bytes are a newer outside version.
    on_disk: Vec<u8>,
}

/// By file name.
pub(super) type NotedFiles = BTreeMap<String, Noted>;

/// The list of versions as it changed outside, read but not yet the session's.
struct ListRead {
    name: String,
    /// `None` for a list that was deleted.
    bytes: Option<Vec<u8>>,
    versions: Vec<Version>,
    differs: bool,
}

/// The files that differ between two trees, by what each side holds.
struct Scan {
    disk_now: Tree,
    own_now: Tree,
    /// Changed in the session since `own`, by name.
    mine: BTreeSet<String>,
    taken: Vec<String>,
    both: Vec<String>,
    /// Deleted outside, the session still has them; part of `both`.
    gone: Vec<String>,
}

impl Session {
    /// Compares the folder with what the session last saw of it. A file changed outside that
    /// the session did not change becomes the session's (undo is cleared, a screenplay or
    /// plan edit would not fit the new state); one both changed is reported in `both` and
    /// stays as the session has it, until `save` or `reload` settles it. So is a file deleted
    /// outside (`Scan::hold_all`). An unreadable
    /// outside file is an error and changes nothing.
    pub fn check(&mut self) -> Result<Outside, ServiceError> {
        self.check_format()?;
        self.settle_figures()?;
        let mut scan = self.scan()?;
        // Before anything is taken, written or can fail.
        self.note_outside(&scan.disk_now);
        let both = self.held(&scan);
        // The folder lacks what the session holds: not saved, and worth a backup.
        if !scan.gone.is_empty() {
            self.dirty = true;
            self.unbacked = true;
        }
        // Only read so far: taken once the rest worked, so a failed check changes nothing.
        let list = self.read_versions(&mut scan)?;

        if scan.taken.is_empty() {
            self.conflicts.clone_from(&both);
            self.agree(&scan);
            self.reload_places()?;
            let listed = self.take_versions(list);

            return Ok(Outside {
                taken: self.files(&listed),
                both,
            });
        }

        let changed = self.take_outside(&scan)?;
        let listed = self.take_versions(list);
        self.conflicts.clone_from(&both);
        if changed {
            self.settle_book()?;
        }

        // A file written differently (another program's formatting) that reads the same is no
        // change to tell about.
        let mut names = listed;
        if changed {
            names.extend(scan.taken);
        }
        let taken = self.files(&names);

        Ok(Outside { taken, both })
    }

    /// Reads the list of versions on its own if it changed outside, and takes it out of
    /// `scan`: it is no part of the project, so reading it must not touch undo or typed text.
    fn read_versions(&self, scan: &mut Scan) -> Result<Option<ListRead>, ServiceError> {
        let Some(at) = scan.taken.iter().position(|n| n == VERSIONS_FILE) else {
            return Ok(None);
        };

        let versions = klappe_store::load_versions(&self.dir)?;
        let name = scan.taken.remove(at);

        Ok(Some(ListRead {
            differs: self.versions != versions,
            bytes: scan.disk_now.get(&name).cloned(),
            name,
            versions,
        }))
    }

    /// Takes the list `read_versions` read. Returns its name if it lists other versions than
    /// before; what is drawn from them (the print preview) is then out of date (`edits`).
    fn take_versions(&mut self, list: Option<ListRead>) -> Vec<String> {
        let Some(list) = list else {
            return Vec::new();
        };

        match list.bytes {
            Some(bytes) => self.disk.insert(list.name.clone(), bytes),
            None => self.disk.remove(&list.name),
        };
        self.versions = list.versions;
        if !list.differs {
            return Vec::new();
        }
        self.edits = super::undo::next_edit();

        vec![list.name]
    }

    /// The files `check` found changed outside and in the session, not yet settled.
    pub fn outside(&self) -> &[OutsideFile] {
        &self.conflicts
    }

    pub(super) fn baseline(&self) -> Baseline {
        Baseline {
            disk: self.disk.clone(),
            own: self.own.clone(),
            figures: self.file_figures.clone(),
        }
    }

    /// Forgets what was seen of the folder since `seen`: the next `check` finds it again.
    pub(super) fn rewind(&mut self, seen: Baseline) {
        self.disk = seen.disk;
        self.own = seen.own;
        self.file_figures = seen.figures;
    }

    /// Drops the session's own changes and reads the folder again; undo is cleared. A backup
    /// not yet answered (`Found`, `Unreadable`) stays, as with a save.
    pub fn reload(&mut self) -> Result<(), ServiceError> {
        self.check_format()?;
        let disk = klappe_store::read_tree(&self.dir)?;
        let loaded = crate::load::load_project(&self.dir)?;

        self.take(loaded)?;
        self.know_figures();
        self.disk = disk;
        self.own = self.encode()?;
        self.conflicts.clear();
        self.noted.clear();
        self.forget_history();
        self.disk_step = None;
        self.dirty = false;
        self.unbacked = false;
        self.project_changed = false;
        if self.backup != super::BackupState::None {
            return Ok(());
        }

        klappe_store::drop_backup(&self.dir)?;

        Ok(())
    }

    /// Writes the project back to its folder and removes the backup: only the files that
    /// differ from what is on disk. A file changed outside and in the session is `Conflict`
    /// with `Ask` and written over with `Overwrite`; one changed outside only was taken over
    /// first. Names of the book that cannot be mixed up become characters and scripted
    /// locations first (`settle_book`), which writes `figuren.toml` and `orte.toml` at once.
    /// An unanswered backup (`Found`, `Unreadable`) stays: the user decides on it.
    /// `Overwrite` copies the outside files it replaces or removes aside first (`copy_aside`).
    pub fn save(&mut self, on: OnOutside) -> Result<Saved, ServiceError> {
        self.check_writable()?;

        if self.check_for_save(on)? == Saved::Conflict {
            return Ok(Saved::Conflict);
        }
        // A save neither reads nor writes the list of versions: what was seen of it stays.
        let listed = self.disk.get(VERSIONS_FILE).cloned();
        if on == OnOutside::Overwrite {
            let tree = klappe_store::read_tree(&self.dir)?;
            // Before the save writes anything; `settle_book` already does.
            self.copy_aside(&tree)?;
            self.disk = tree;
            self.conflicts.clear();
        }

        self.number_script();
        // So the register holds the book as saved: the next outside change aligns against it.
        self.reconcile();
        self.settle_book()?;
        let now = self.encode()?;
        klappe_store::write_changes(&self.dir, &changes(&self.disk, &now))?;
        self.disk.clone_from(&now);
        self.disk
            .extend(listed.map(|bytes| (VERSIONS_FILE.to_owned(), bytes)));
        self.own = now;
        self.know_figures();
        self.write_lock()?;
        self.noted.clear();
        self.dirty = false;
        self.unbacked = false;
        self.project_changed = false;
        if self.backup != super::BackupState::None {
            return Ok(Saved::Done);
        }

        klappe_store::drop_backup(&self.dir)?;

        Ok(Saved::Done)
    }

    /// Remembers each file of `tree` (the folder now) that changed outside. No save writes
    /// the list of versions.
    fn note_outside(&mut self, tree: &Tree) {
        for (name, bytes) in tree {
            let known = self.noted.get(name).is_some_and(|n| n.on_disk == *bytes);
            if known || name == VERSIONS_FILE || self.disk.get(name) == Some(bytes) {
                continue;
            }
            let noted = Noted {
                outside: bytes.clone(),
                on_disk: bytes.clone(),
            };
            self.noted.insert(name.clone(), noted);
        }
    }

    /// Keeps what an overwrite would lose: each outside version noted, or in `tree` (the
    /// folder now), that the session does not write byte for byte.
    fn copy_aside(&mut self, tree: &Tree) -> Result<(), ServiceError> {
        self.note_outside(tree);
        let own = self.encode()?;
        let lost: Vec<(&str, &[u8])> = self
            .noted
            .iter()
            .filter(|(name, noted)| own.get(*name) != Some(&noted.outside))
            .map(|(name, noted)| (name.as_str(), noted.outside.as_slice()))
            .collect();
        let at = Zoned::now().strftime(REPLACED_STAMP).to_string();

        Ok(klappe_store::keep_replaced(&self.dir, &at, &lost)?)
    }

    /// `check` before a save: `Conflict` or an error stops it, `Done` lets it write.
    fn check_for_save(&mut self, on: OnOutside) -> Result<Saved, ServiceError> {
        match (self.check(), on) {
            (Ok(outside), OnOutside::Ask) if !outside.both.is_empty() => Ok(Saved::Conflict),
            (Err(error), OnOutside::Ask) => Err(error),
            // A broken list is nothing a save writes, so overwriting repairs nothing: it must
            // not be why a file only the other side wrote gets written over.
            (Err(error), OnOutside::Overwrite) if self.list_blocks()? => Err(error),
            _ => Ok(Saved::Done),
        }
    }

    /// Whether the broken list of versions kept a file changed outside only from being
    /// taken over.
    fn list_blocks(&self) -> Result<bool, ServiceError> {
        if klappe_store::load_versions(&self.dir).is_ok() {
            return Ok(false);
        }

        let scan = self.scan()?;

        Ok(!scan.gone.is_empty() || scan.taken.iter().any(|n| n != VERSIONS_FILE))
    }

    /// Makes `loaded` the project and the screenplay, and brings what follows from them in
    /// line: the numbers of the lock file, the places, the register against the book, the
    /// view (it stays on the scene and plan it showed), a look through a camera that is gone.
    /// Used by `open`, `reload` and a take-over. Fails before anything changes.
    pub(super) fn take(&mut self, mut loaded: Loaded) -> Result<(), ServiceError> {
        let lock = klappe_store::load_lock(&self.dir)?;
        let versions = klappe_store::load_versions(&self.dir)?;
        let places = klappe_store::load_places(&self.dir)?;
        let (scene, plan) = self.ids_on_view();

        shot_edit::clear_orphans(&mut loaded.project);
        word_lists::activate(&loaded.project);
        self.script = loaded
            .script
            .as_deref()
            .map(klappe_script::parse)
            .unwrap_or_default();
        self.project = loaded.project;
        self.script_text = loaded.script;
        self.load_notes = loaded.notes;
        self.lock = lock;
        self.versions = versions;
        self.places = places;
        self.follow_scene(scene, plan);
        self.reconcile();
        self.end_stale_look();
        self.edits = super::undo::next_edit();

        Ok(())
    }

    /// The tree of what the session holds now.
    pub(super) fn encode(&self) -> Result<Tree, ServiceError> {
        Ok(klappe_store::encode_tree(
            &self.project,
            self.script_text.as_deref(),
        )?)
    }

    /// Tells the files apart: changed outside, changed by the session, both.
    fn scan(&self) -> Result<Scan, ServiceError> {
        let disk_now = klappe_store::read_tree(&self.dir)?;
        let own_now = self.encode()?;
        let mut scan = Scan {
            disk_now,
            own_now,
            mine: BTreeSet::new(),
            taken: Vec::new(),
            both: Vec::new(),
            gone: Vec::new(),
        };

        let names: BTreeSet<&String> = [&scan.disk_now, &scan.own_now, &self.disk, &self.own]
            .into_iter()
            .flat_map(|tree| tree.keys())
            .collect();
        for name in names {
            let verdict = settle::decide(Sides {
                seen: entry(&self.disk, name),
                outside: entry(&scan.disk_now, name),
                base: entry(&self.own, name),
                own: entry(&scan.own_now, name),
            });
            if matches!(verdict, Verdict::Mine | Verdict::Agreed | Verdict::Both) {
                scan.mine.insert(name.clone());
            }
            match verdict {
                Verdict::Outside => scan.taken.push(name.clone()),
                Verdict::Both => scan.both.push(name.clone()),
                Verdict::Gone => scan.gone.push(name.clone()),
                Verdict::Unchanged | Verdict::Mine | Verdict::Agreed => {}
            }
        }
        scan.hold_all();

        Ok(scan)
    }

    /// Settles the files both sides changed to the same bytes: nothing to ask or write.
    fn agree(&mut self, scan: &Scan) {
        for name in &scan.mine {
            let same = scan.disk_now.get(name) == scan.own_now.get(name);
            if !same || scan.both.contains(name) {
                continue;
            }
            copy_entry(&mut self.disk, &scan.disk_now, name);
            copy_entry(&mut self.own, &scan.own_now, name);
        }
    }

    /// Takes over what changed outside and the session did not change; the files it changed
    /// itself stay as they are.
    /// Returns whether the project or the screenplay is another than before.
    fn take_outside(&mut self, scan: &Scan) -> Result<bool, ServiceError> {
        let loaded = match scan.mine.is_empty() {
            true => crate::load::load_project(&self.dir)?,
            false => crate::load::load_overlay(&self.dir, &self.overlay(scan))?,
        };
        let taken_figures = scan
            .taken
            .iter()
            .any(|n| kind_of(n) == Some(FileKind::Figures));

        let (project, text) = (self.project.clone(), self.script_text.clone());
        self.take(loaded)?;
        let changed = self.project != project || self.script_text != text;
        if taken_figures {
            self.know_figures();
        }

        // What the folder holds now; the files both changed keep the answer they were asked.
        let mut disk = scan.disk_now.clone();
        for name in &scan.both {
            copy_entry(&mut disk, &self.disk, name);
        }
        self.disk = disk;

        // Own is what the session encodes now, except in the files it changed itself before:
        // a change that follows from the take-over (the register against a new screenplay) is
        // none of the session's.
        let now = self.encode()?;
        let names: BTreeSet<String> = now.keys().chain(self.own.keys()).cloned().collect();
        for name in names.iter().filter(|n| !scan.mine.contains(*n)) {
            copy_entry(&mut self.own, &now, name);
        }

        if changed {
            self.forget_history();
        }
        let own_changes: Vec<&String> = names
            .iter()
            .filter(|n| now.get(*n) != self.own.get(*n))
            .collect();
        self.dirty = !own_changes.is_empty();
        self.unbacked = self.dirty;
        self.project_changed = own_changes
            .iter()
            .any(|n| kind_of(n) != Some(FileKind::Script));

        Ok(changed)
    }

    /// The folder as it is, with the files the session changed in their own version.
    fn overlay(&self, scan: &Scan) -> Tree {
        let mut tree = scan.disk_now.clone();
        for name in &scan.mine {
            copy_entry(&mut tree, &scan.own_now, name);
        }

        tree
    }

    /// Clears undo and redo: their steps hold the state from before. The answer an undo just
    /// took back and `save_answer_step` has yet to write stays: the file still needs it.
    fn forget_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// The held files of `scan` for the surface, the deleted ones marked.
    fn held(&self, scan: &Scan) -> Vec<OutsideFile> {
        let mut files = self.files(&scan.both);
        for file in &mut files {
            if scan.gone.contains(&file.name) {
                file.change = OutsideChange::Deleted;
            }
        }

        files
    }

    /// `names` as files for the surface.
    fn files(&self, names: &[String]) -> Vec<OutsideFile> {
        names
            .iter()
            .filter_map(|name| {
                let kind = kind_of(name)?;

                Some(OutsideFile {
                    kind,
                    name: name.clone(),
                    change: OutsideChange::Edited,
                })
            })
            .collect()
    }

    /// Whether any of the files `names` differs on disk from what the session last saw.
    pub(super) fn moved(&self, names: &[&str]) -> Result<bool, ServiceError> {
        let tree = klappe_store::read_tree(&self.dir)?;

        Ok(names.iter().any(|n| tree.get(*n) != self.disk.get(*n)))
    }

    /// The figure rule: `figuren.toml` changed outside by answers alone (new characters, aliases,
    /// not-figures) is adopted into the project and every undo step, whatever the session
    /// changed in it, and is no change to ask about. Anything else is left to `scan`. First
    /// what the session and the file agree on is known (both deleted Bert): only the rest
    /// counts as changed outside.
    fn settle_figures(&mut self) -> Result<(), ServiceError> {
        let tree = klappe_store::read_tree(&self.dir)?;
        self.note_outside(&tree);
        // A deleted file is no answer to adopt: `scan` asks about it.
        if !tree.contains_key(FIGURES_FILE) || tree.get(FIGURES_FILE) == self.disk.get(FIGURES_FILE)
        {
            return Ok(());
        }
        let Ok(on_disk) = klappe_store::load_figures(&self.dir) else {
            return Ok(());
        };
        let own = (
            self.project.characters.clone(),
            self.project.not_figures.clone(),
        );
        self.file_figures = figure_file::settled(&self.file_figures, &own, &on_disk);
        if !figure_file::answers_only(&self.file_figures, &on_disk) {
            return Ok(());
        }

        let mine = self.encode()?.get(FIGURES_FILE) != self.own.get(FIGURES_FILE);
        self.adopt_figures()?;
        copy_entry(&mut self.disk, &tree, FIGURES_FILE);
        if !mine {
            let now = self.encode()?;
            copy_entry(&mut self.own, &now, FIGURES_FILE);
        }

        Ok(())
    }

    /// For a writer of the one file `name`: takes over what changed outside first (`check`) and
    /// notes where `name` stands. A file `check` cannot read is no reason to refuse a writer
    /// that changes only its part of `name`; the register is written whole from the session, so
    /// one that changed outside and was not taken over refuses. Call before the session changes.
    pub(super) fn before(&mut self, name: &str) -> Result<Before, ServiceError> {
        self.check_beside_people()?;
        if let Err(error) = self.check() {
            if name == REGISTER_FILE && self.moved(&[name])? {
                return Err(error);
            }
        }
        let tree = klappe_store::read_tree(&self.dir)?;
        let mine = self
            .encode()
            .map_or(true, |now| now.get(name) != self.own.get(name));

        Ok(Before {
            mine,
            held: tree.get(name) != self.disk.get(name),
        })
    }

    /// After a writer wrote `name`: the folder and the session agree on it again. A file still
    /// in conflict stays so (`disk` is left as it is, the conflict stays visible), and what the
    /// session changed in it before stays its own change.
    pub(super) fn rebase(&mut self, name: &str, before: Before) -> Result<(), ServiceError> {
        let tree = klappe_store::read_tree(&self.dir)?;
        if before.held {
            // What the writer left is no newer outside version of the file.
            if let (Some(noted), Some(bytes)) = (self.noted.get_mut(name), tree.get(name)) {
                noted.on_disk.clone_from(bytes);
            }
            return Ok(());
        }

        copy_entry(&mut self.disk, &tree, name);
        let now = self.encode()?;
        if !before.mine || tree.get(name) == now.get(name) {
            copy_entry(&mut self.own, &now, name);
        }
        if name == FIGURES_FILE {
            if let Ok(figures) = klappe_store::load_figures(&self.dir) {
                self.file_figures = figures;
            }
        }

        Ok(())
    }

    /// The file `name`, no part of what `save` encodes, was just written: the folder as it
    /// is now is what the session saw.
    pub(super) fn saw(&mut self, name: &str) -> Result<(), ServiceError> {
        let tree = klappe_store::read_tree(&self.dir)?;
        copy_entry(&mut self.disk, &tree, name);

        Ok(())
    }

    /// The files `names` were just written whole from the session's state (`save_script`):
    /// the folder and the session agree on them.
    pub(super) fn wrote(&mut self, names: &[&str]) -> Result<(), ServiceError> {
        let now = self.encode()?;
        for name in names {
            copy_entry(&mut self.disk, &now, name);
            copy_entry(&mut self.own, &now, name);
        }

        Ok(())
    }
}

impl Scan {
    /// With a deletion nothing is taken over: files refer to each other (a removed scene
    /// changes the register too), and a part of such a change would not fit the files held.
    /// The list of versions refers to nothing and is only read.
    fn hold_all(&mut self) {
        if self.gone.is_empty() {
            return;
        }

        let (list, held): (Vec<_>, Vec<_>) = std::mem::take(&mut self.taken)
            .into_iter()
            .partition(|n| n == VERSIONS_FILE);
        self.taken = list;
        self.both.extend(held);
        self.both.extend(self.gone.iter().cloned());
        self.both.sort();
    }
}

/// The bytes of the file `name` in `tree`, `None` if it is not there.
fn entry<'a>(tree: &'a Tree, name: &str) -> Option<&'a [u8]> {
    tree.get(name).map(Vec::as_slice)
}

/// Makes the entry `name` of `to` the one of `from`, absent if it is absent there.
fn copy_entry(to: &mut Tree, from: &Tree, name: &str) {
    match from.get(name) {
        Some(bytes) => to.insert(name.to_owned(), bytes.clone()),
        None => to.remove(name),
    };
}

/// What to write to turn `disk` into `now`: the files that differ, and the files that are gone.
/// The screenplay is never removed: the session not holding one is no wish to delete it. Nor is
/// the list of versions, which `encode` never holds.
fn changes(disk: &Tree, now: &Tree) -> Vec<(String, Option<Vec<u8>>)> {
    let written = now
        .iter()
        .filter(|(name, bytes)| disk.get(*name) != Some(bytes))
        .map(|(name, bytes)| (name.clone(), Some(bytes.clone())));
    let removed = disk
        .keys()
        .filter(|name| !now.contains_key(*name))
        .filter(|name| !matches!(kind_of(name), Some(FileKind::Script | FileKind::Versions)))
        .map(|name| (name.clone(), None));

    written.chain(removed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_files_are_named() {
        let files = [
            (PROJECT_FILE, FileKind::Project),
            (FIGURES_FILE, FileKind::Figures),
            (REGISTER_FILE, FileKind::Register),
            (SCRIPT_FILE, FileKind::Script),
            (VERSIONS_FILE, FileKind::Versions),
        ];

        for (name, kind) in files {
            assert_eq!(kind_of(name), Some(kind));
        }
    }
}
