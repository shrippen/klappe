//! Locked versions of the screenplay (DB-40) and what changed since (DB-41, DB-42, DB-44).
//!
//! ```text
//! lock_version ──► save ──► pages anew ──► numbers locked ──► text + list of the version
//! revision     ──► the book now against the last version ──► Comparison (script/)
//! ```
//!
//! The versions belong to the session like the Sperrstand of the scene numbers: no undo step,
//! no part of the project's save; locking and deleting write them at once. Both read the list
//! from disk first, so what another session or computer added or deleted stays so.

use std::collections::HashMap;

use klappe_model::{free_random_id, IdCase, PageStart, RevisionColor, SceneNumbering, Version};
use klappe_script::{
    compare, lines_text, parse_located, plain_text, unify_newlines, Bare, Comparison,
};

// A child, to read the pages' texts; beside this file, as `session/` is read flat by a test.
#[path = "revision_strip.rs"]
mod strip;

pub(crate) use strip::Strip;

use super::outside::VERSIONS_FILE;
use super::revision_report::number_scenes;
use super::{OnOutside, Saved, Session};
use crate::catalog::Language;
use crate::error::ServiceError;
use crate::script_pages::{Layout, ScriptPrint};
use crate::versions::{check_name, header_text, next_color, text_language, today};

/// A state of the book to compare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Draft {
    /// The locked version with this id.
    Version(String),
    /// The book as the session holds it now.
    Current,
}

/// Whether a screenplay PDF marks what changed since the last locked version (DB-41), and
/// whether it prints only the changed pages (DB-43).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Revisions {
    Off,
    On,
    /// The marks (DB-41), and only the pages that have one (DB-43), without a title page.
    ChangedPages,
}

/// What the revision adds to the pages of a PDF.
pub(crate) struct Revision {
    /// The lines (from 0) of the text that are new or changed.
    pub(crate) marked: std::collections::HashSet<usize>,
    /// What marks each of them in the margin: the mark of the revision's colour.
    pub(crate) mark: &'static str,
    /// The line above the page number.
    pub(crate) header: String,
    /// The numbers of the pages the last version had.
    pub(crate) old_pages: Vec<String>,
    /// The numbers of the pages whose text differs from the page of that number in the last
    /// version (DB-43).
    pub(crate) changed: Vec<String>,
}

impl Session {
    /// The locked versions in the order they were locked.
    pub fn versions(&self) -> &[Version] {
        &self.versions
    }

    /// The colour of the revision since the last version (DB-41), the one the next version
    /// gets; none before the first version.
    pub fn revision_color(&self) -> Option<RevisionColor> {
        self.versions.last()?;

        Some(next_color(&self.versions))
    }

    /// Locks the book as a version called `name` (DB-40): saves the project as Ctrl+S does
    /// (`on` as for `save`; on `Conflict` nothing is locked), lays the pages out anew (DB-34),
    /// locks the scene numbers and keeps the text and the list. The version gets the colour
    /// after the last version's. No undo step: a locked version is as paper. An empty or used
    /// name is refused before anything is written.
    ///
    /// `language` is the surface's, for the pages' words while the project has none.
    pub fn lock_version(
        &mut self,
        name: &str,
        language: Language,
        on: OnOutside,
    ) -> Result<Saved, ServiceError> {
        let name = check_name(name, &klappe_store::load_versions(&self.dir)?)?.to_owned();
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        // Numbers first (a save numbers by the old setting), then the lock on what was saved.
        if self.save(on)? == Saved::Conflict {
            return Ok(Saved::Conflict);
        }
        self.paginate(language);
        let first = self.project.script.first_scene;
        self.set_scene_numbering(SceneNumbering::Locked, first)?;

        // The pages as they were just laid out: they stay as they are from now on (DB-34),
        // scene continuations included (K-40): on locked pages those of the version before.
        let (pages, continued) = match &self.layout {
            Some(layout) => (layout.page_starts(self.script_text()), layout.continued),
            None => (Vec::new(), self.project.script.scene_continued),
        };

        // As the file is now: another session may have locked since the save.
        let mut versions = klappe_store::load_versions(&self.dir)?;
        let taken = versions.iter().map(|v| v.id.as_str());
        let version = Version {
            id: free_random_id(taken, IdCase::Ignored),
            name,
            date: today(),
            color: next_color(&versions),
            pages,
            continued,
        };

        // The text first, so the list never names a text that is not there.
        klappe_store::save_version_text(&self.dir, &version.id, self.script_text())?;
        versions.push(version);
        self.keep_versions(versions)?;

        Ok(Saved::Done)
    }

    /// Deletes version `id` with its text; no undo step. The colours of the others stay.
    pub fn remove_version(&mut self, id: &str) -> Result<(), ServiceError> {
        // A folder that is gone reads as one without versions.
        self.check_folder()?;
        let mut versions = klappe_store::load_versions(&self.dir)?;
        let at = versions
            .iter()
            .position(|v| v.id == id)
            .ok_or_else(|| ServiceError::NoVersion(id.to_owned()))?;
        versions.remove(at);

        // The list first: a text left behind is harmless, a name without text is not.
        self.keep_versions(versions)?;
        klappe_store::remove_version_text(&self.dir, id)?;

        Ok(())
    }

    /// Writes the list, read from disk by the caller just before, and takes it as the session's.
    fn keep_versions(&mut self, versions: Vec<Version>) -> Result<(), ServiceError> {
        klappe_store::save_versions(&self.dir, &versions)?;
        self.versions = versions;

        self.saw(VERSIONS_FILE)
    }

    /// What differs between two states of the book: scene by scene, moved scenes found,
    /// lines of a changed scene told apart (DB-42, DB-44).
    pub fn compare_drafts(&self, from: &Draft, to: &Draft) -> Result<Comparison, ServiceError> {
        let (old, new) = (self.draft_text(from)?, self.draft_text(to)?);

        // Each scene of the book is named by the number it prints with.
        let mut compared = compare(&old, &new);
        number_scenes(&mut compared.scenes, &old, &new);

        Ok(compared)
    }

    /// The revision: the book now against the last locked version (DB-41).
    pub fn revision(&self) -> Result<Comparison, ServiceError> {
        let last = self.versions.last().ok_or(ServiceError::NoVersions)?;

        self.compare_drafts(&Draft::Version(last.id.clone()), &Draft::Current)
    }

    pub(super) fn draft_text(&self, draft: &Draft) -> Result<String, ServiceError> {
        let Draft::Version(id) = draft else {
            return Ok(self.script_text().to_owned());
        };
        if !self.versions.iter().any(|v| v.id == *id) {
            return Err(ServiceError::NoVersion(id.clone()));
        }

        Ok(klappe_store::load_version_text(&self.dir, id)?)
    }

    /// What a PDF adds for the revision, if asked for and there is a version to compare with:
    /// the lines to mark and the header of the next version.
    pub(super) fn revision_of(
        &self,
        print: &ScriptPrint,
        layout: &Layout,
    ) -> Result<Option<Revision>, ServiceError> {
        if print.revisions == Revisions::Off {
            return Ok(None);
        }
        if self.versions.is_empty() {
            return match print.revisions {
                Revisions::ChangedPages => Err(ServiceError::NoVersions),
                _ => Ok(None),
            };
        }

        let language = text_language(&self.project.script, print.language);
        let next = next_color(&self.versions);

        let last = self.versions.last().ok_or(ServiceError::NoVersions)?;
        if print.revisions == Revisions::ChangedPages && last.pages.is_empty() {
            return Err(ServiceError::NoLockedPages);
        }

        Ok(Some(Revision {
            marked: self.revision()?.marked_lines().into_iter().collect(),
            mark: next.mark(),
            header: header_text(language, next, &today()),
            old_pages: last.pages.iter().map(|p| p.label.clone()).collect(),
            changed: self.changed_pages(print, layout, last)?,
        }))
    }

    /// The numbers of the pages of `layout` whose text differs from the page of that
    /// number in `last` (DB-43); only a print of the changed pages asks.
    fn changed_pages(
        &self,
        print: &ScriptPrint,
        layout: &Layout,
        last: &Version,
    ) -> Result<Vec<String>, ServiceError> {
        if print.revisions != Revisions::ChangedPages {
            return Ok(Vec::new());
        }

        let before = self.draft_text(&Draft::Version(last.id.clone()))?;
        let before = page_texts(&before, &last.pages);
        let now = page_texts(self.script_text(), &layout.page_starts(self.script_text()));

        Ok(now
            .into_iter()
            .filter(|(label, text)| before.iter().any(|(l, t)| l == label && t != text))
            .map(|(label, _)| label)
            .collect())
    }
}

/// Where a page starts: the text line and the bytes into it.
type Spot = (usize, usize);

/// The text from the start of a page to the start of the next, as the comparison reads it: no
/// blank line, no surrounding space. A page may start inside a line; `typed` has the lines as
/// the offsets count them (without `!` and the like).
fn page_text(lines: &[&str], typed: &HashMap<usize, String>, from: Spot, to: Spot) -> String {
    let end = to.0.min(lines.len());
    // The line the next page starts inside of belongs to both.
    let after = if to.1 > 0 { end + 1 } else { end };
    let part = |i: usize| {
        let cut_from = if i == from.0 { from.1 } else { 0 };
        let cut_to = (i == to.0 && to.1 > 0).then_some(to.1);
        if cut_from == 0 && cut_to.is_none() {
            return lines[i];
        }

        let text = typed.get(&i).map_or(lines[i], String::as_str);
        text.get(cut_from..cut_to.unwrap_or(text.len()))
            .unwrap_or_default()
    };

    (from.0.min(end)..after.min(lines.len()))
        .map(part)
        // Notes are not on paper: a new one changes no page, not even between marks.
        .filter(|l| !plain_text(l).trim().is_empty())
        .map(|l| Bare::of(l).text().trim().to_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The lines a page can start inside of, by their place in the text, as the pages count them.
fn typed_lines(text: &str) -> HashMap<usize, String> {
    let mut typed = HashMap::new();
    for located in parse_located(text) {
        let parts = lines_text(&located.element).split('\n');
        typed.extend(located.lines.iter().copied().zip(parts.map(str::to_owned)));
    }

    typed
}

/// The text of each page of `starts` in `text`, by number: up to where the next one starts.
fn page_texts(text: &str, starts: &[PageStart]) -> Vec<(String, String)> {
    let typed = typed_lines(text);
    let text = unify_newlines(text);
    let lines: Vec<&str> = text.split('\n').collect();

    starts
        .iter()
        .enumerate()
        .map(|(i, page)| {
            let next = starts.get(i + 1);
            let end = next.map_or((lines.len(), 0), |n| (n.line, n.offset));
            let text = page_text(&lines, &typed, (page.line, page.offset), end);

            (page.label.clone(), text)
        })
        .collect()
}
