use std::collections::HashMap;
use std::path::Path;

use super::export::write_file;
use super::outside::PROJECT_FILE;
use super::Session;
use crate::catalog::Language;
use crate::error::ServiceError;
use crate::page_lines::Running;
use crate::recipients::check_printable;
use crate::script_pages::{
    lay_out, layout_language, Layout, PageLock, SceneNumbers, SceneSpan, ScriptPages, ScriptPrint,
    Source,
};
use crate::script_part::PrintPart;
use crate::session::Revisions;
use crate::sides::{sides, speakers, speech, Speech};
use klappe_export::{ScriptSheet, SheetPage};
use klappe_model::{
    Autocorrect, FormatChecks, Numbering, PageLines, SceneContinued, ScriptLanguage, ScriptPaper,
    ScriptSetup, ScriptWords,
};
use klappe_script::{autocorrect, Correction};

/// Whether `paginate_if_changed` laid the screenplay out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Laid {
    /// It had not changed: the last layout holds.
    Kept,
    /// It had changed and is laid out anew.
    Anew,
}

impl Session {
    /// Lays the screenplay out again and keeps the result (DN-02). Nothing else keeps one:
    /// typing in the screenplay never lays out (`check_part` lays out for itself). A surface
    /// calls this (or `paginate_if_changed`) when 5 s have passed without a key, and
    /// `export_script_pdf` and the printing call it themselves. `fallback` is the surface's
    /// language, used for the words (MORE) and (CONT'D) while the project has none.
    pub fn paginate(&mut self, fallback: Language) {
        let text = self.script_text().to_owned();

        self.paginate_text(&text, fallback);
        self.lengths = self.laid_scenes();
    }

    /// The scenes as the layout just made has them, kept by id: typing moves the headings'
    /// lines, so later they no longer find their scenes in the layout.
    fn laid_scenes(&self) -> HashMap<String, SceneSpan> {
        self.scene_spans()
            .into_iter()
            .map(|(id, span)| (id, span.clone()))
            .collect()
    }

    /// The scenes as the last layout has them, by scene id.
    pub(super) fn scene_spans(&self) -> HashMap<String, &SceneSpan> {
        let Some(pages) = self.script_pages() else {
            return HashMap::new();
        };
        let spans: HashMap<usize, &SceneSpan> = pages.scenes.iter().map(|s| (s.line, s)).collect();

        self.project
            .scenes
            .iter()
            .zip(self.heading_lines())
            .filter_map(|(scene, line)| Some((scene.id.clone(), *spans.get(&line?)?)))
            .collect()
    }

    /// The length of each scene in the last layout, in eighths of a page, by scene id.
    pub(super) fn scene_eighths(&self) -> HashMap<String, usize> {
        self.scene_spans()
            .into_iter()
            .map(|(id, span)| (id, span.eighths))
            .collect()
    }

    /// The length of scene `id` in the last `paginate`; empty before it or out of the book.
    pub(crate) fn scene_length(&self, id: &str) -> String {
        self.lengths
            .get(id)
            .map(|span| span.length.clone())
            .unwrap_or_default()
    }

    /// `scene_length` in eighths of a page; 0 where that is empty.
    pub(super) fn laid_eighths(&self, id: &str) -> usize {
        self.lengths.get(id).map_or(0, |span| span.eighths)
    }

    /// `paginate`, but only if text, paper or words changed since the last layout: the window
    /// calls it after 5 s without a key (DN-02) and need not show the same lengths again.
    pub fn paginate_if_changed(&mut self, fallback: Language) -> Laid {
        let lock = self.page_lock_id();
        let source = Source::of(self.script_text(), &self.project.script, fallback, lock);
        if self.layout.as_ref().is_some_and(|l| l.is_for(&source)) {
            return Laid::Kept;
        }

        self.paginate(fallback);
        Laid::Anew
    }

    /// Like `paginate` for `text` that is not (yet) the session's: the terminal editor holds
    /// its text apart until it is saved. The session's screenplay stays as it is.
    pub fn paginate_text(&mut self, text: &str, fallback: Language) {
        let lock = self.page_lock();
        self.layout = Some(lay_out(text, &self.project.script, fallback, lock.as_ref()));
    }

    /// The version whose pages the screenplay keeps (DB-34): the last one, if it kept any.
    pub(super) fn page_lock_id(&self) -> Option<&str> {
        let last = self.versions.last()?;

        (!last.pages.is_empty()).then_some(last.id.as_str())
    }

    /// That version's text and page starts. A text that cannot be read locks no pages: the
    /// layout is then the free one (the version itself is reported by `compare_drafts`).
    fn page_lock(&self) -> Option<PageLock> {
        let id = self.page_lock_id()?;
        let text = klappe_store::load_version_text(&self.dir, id).ok()?;
        let starts = self.versions.last()?.pages.clone();

        let continued = self.versions.last()?.continued;

        Some(PageLock {
            id: id.to_owned(),
            text,
            starts,
            continued,
        })
    }

    /// The result of the last `paginate`: page breaks, scene lengths, total length. `None`
    /// before the first.
    pub fn script_pages(&self) -> Option<&ScriptPages> {
        self.layout.as_ref().map(|layout| &layout.view)
    }

    /// Remembers how the screenplay is paged and printed in the project, written with the next
    /// save. Not an undo step, as `set_paper`. The last layout is out of date until the next
    /// `paginate`.
    pub fn set_script_setup(&mut self, setup: ScriptSetup) {
        if self.project.script == setup {
            return;
        }

        self.project.script = setup;
        self.project_changed = true;
        self.touch();
    }

    /// Remembers which format checks run (K-23), written with the next save. Not an undo
    /// step, as `set_script_setup`.
    pub fn set_format_checks(&mut self, checks: FormatChecks) {
        if self.project.format_checks == checks {
            return;
        }

        self.project.format_checks = checks;
        self.project_changed = true;
        self.touch();
    }

    /// Remembers what typing corrects (K-25), written with the next save. Not an undo step,
    /// as `set_script_setup`.
    pub fn set_autocorrect(&mut self, rules: Autocorrect) {
        if self.project.autocorrect == rules {
            return;
        }

        self.project.autocorrect = rules;
        self.project_changed = true;
        self.touch();
    }

    /// `set_autocorrect` written into `projekt.toml` at once, alone (the command line).
    pub fn keep_autocorrect(&mut self, rules: Autocorrect) -> Result<(), ServiceError> {
        let before = self.before(PROJECT_FILE)?;
        klappe_store::save_autocorrect(&self.dir, rules)?;
        self.project.autocorrect = rules;
        self.rebase(PROJECT_FILE, before)?;

        Ok(())
    }

    /// What `typed`, ending at byte `end` of `text`, corrects (K-25): the project's rules and
    /// language, else the surface's.
    pub fn autocorrect(
        &self,
        text: &str,
        end: usize,
        typed: char,
        surface: Language,
    ) -> Option<Correction> {
        let language = layout_language(&self.project.script, surface);

        autocorrect(text, end, typed, &self.project.autocorrect, language)
    }

    /// Takes the setup the project form chose (DN-05, DB-31, DB-33): the words at a page
    /// break only stay international for a German project, the numbering is written to
    /// `projekt.toml` at once (`set_scene_numbering`), the rest goes the way of
    /// `set_script_setup`.
    pub fn choose_script_setup(&mut self, setup: ScriptSetup) -> Result<(), ServiceError> {
        let setup = settled(setup);

        self.set_scene_numbering(setup.scene_numbering, setup.first_scene)?;
        self.set_script_setup(setup);

        Ok(())
    }

    /// Takes the settings of the project form (`choose_script_setup` and the shot numbering,
    /// LH-76) and writes only them into `projekt.toml` at once, leaving everything else as it
    /// is on disk: the command line, which sets them without saving the book. The numbers in
    /// the text change with the next save, as with `set_scene_numbering`.
    pub fn keep_settings(
        &mut self,
        setup: ScriptSetup,
        numbering: Numbering,
    ) -> Result<(), ServiceError> {
        let setup = settled(setup);
        let before = self.before(PROJECT_FILE)?;
        klappe_store::save_settings(&self.dir, setup, numbering)?;
        self.project.script = setup;
        self.project.numbering = numbering;
        self.rebase(PROJECT_FILE, before)?;

        Ok(())
    }

    /// Sets "(CONT'D) after action" (DB-31) and writes only that into `projekt.toml` at once,
    /// leaving everything else as it is on disk (the TUI, which saves the book without the
    /// plans).
    pub fn keep_contd(&mut self, on: bool) -> Result<(), ServiceError> {
        let before = self.before(PROJECT_FILE)?;
        klappe_store::save_contd(&self.dir, on)?;
        self.project.script.contd_after_action = on;
        self.rebase(PROJECT_FILE, before)?;

        Ok(())
    }

    /// `keep_contd` for the scene continuations (K-40).
    pub fn keep_continued(&mut self, continued: SceneContinued) -> Result<(), ServiceError> {
        let before = self.before(PROJECT_FILE)?;
        klappe_store::save_continued(&self.dir, continued)?;
        self.project.script.scene_continued = continued;
        self.rebase(PROJECT_FILE, before)?;

        Ok(())
    }

    /// The screenplay's pages as `export_script_pdf` prints them, each text where it stands on
    /// the paper, laid out again from the text now: the print view of the window (D-15).
    pub fn print_pages(&mut self, print: &ScriptPrint) -> Vec<SheetPage> {
        self.paginate(print.language);
        let Some(layout) = &self.layout else {
            return Vec::new();
        };
        // The view has no way to say a version is unreadable; the export does.
        let revision = self.revision_of(print, layout).unwrap_or_default();
        // Nor one for a name that does not speak.
        let speech = self.speech_of(layout, print).unwrap_or_default();
        let running = self.running_of(layout, &self.project.page_lines, print);
        let (setup, rev) = (&self.project.script, revision.as_ref());
        let sheet = layout.sheet_of(setup, print, &running, rev, None, &speech);

        klappe_export::script_sheet_pages(&sheet)
    }

    /// `export_script_pdf` on `paper`, which becomes the project's once the file is written:
    /// a refused output (no screenplay, a file that cannot be written) leaves the project as
    /// it was.
    pub fn export_script_on(
        &mut self,
        path: &Path,
        print: &ScriptPrint,
        part: &PrintPart,
        paper: ScriptPaper,
    ) -> Result<(), ServiceError> {
        let (before, changed) = (self.project.script, self.project_changed);
        let (dirty, unbacked) = (self.dirty, self.unbacked);
        let (layout, lengths) = (self.layout.clone(), self.lengths.clone());
        self.set_script_setup(ScriptSetup { paper, ..before });

        let result = self.export_part_pdf(path, print, part);
        if result.is_err() {
            self.project.script = before;
            self.project_changed = changed;
            self.dirty = dirty;
            self.unbacked = unbacked;
            self.layout = layout;
            self.lengths = lengths;
        }

        result
    }

    /// Writes the sides of `figure` as PDF (DB-62).
    pub fn export_sides_pdf(
        &mut self,
        path: &Path,
        figure: &str,
        print: &ScriptPrint,
    ) -> Result<(), ServiceError> {
        self.export_part_pdf(path, print, &PrintPart::Sides(figure.to_owned()))
    }

    /// The sides of `figure`: the scenes it speaks in, whole, laid out as a screenplay of
    /// its own (fresh page breaks, the page numbers of the sides), headed with its name. No
    /// marks of a revision, no title page.
    fn sides_sheet(&self, figure: &str, print: &ScriptPrint) -> Result<ScriptSheet, ServiceError> {
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        let sides = sides(self.script_text(), &self.project, figure)?;
        let layout = lay_out(&sides.text, &self.project.script, print.language, None);
        let plain = ScriptPrint {
            revisions: Revisions::Off,
            ..print.clone()
        };
        // Sides keep their own head: the figure's name, and the page number from page 2; not
        // the project's fields.
        let speech = self.speech_of(&layout, print)?;
        let lines = PageLines::default();
        let running = self.running_of(&layout, &lines, &plain);
        let setup = &self.project.script;
        let mut sheet = layout.sheet_of(setup, &plain, &running, None, None, &speech);
        for page in &mut sheet.pages {
            page.head.left.clone_from(&sides.name);
        }

        // A few pages outline their scenes only; the sides' text would place an act wrongly.
        for line in sheet.pages.iter_mut().flat_map(|p| &mut p.lines) {
            line.sections.clear();
        }
        sheet.closing_sections.clear();

        Ok(sheet)
    }

    /// Writes the screenplay as PDF (DB-70) after laying it out again, so the pages are the
    /// ones in the text now.
    pub fn export_script_pdf(
        &mut self,
        path: &Path,
        print: &ScriptPrint,
    ) -> Result<(), ServiceError> {
        self.export_part_pdf(path, print, &PrintPart::Book)
    }

    /// `export_script_pdf` for `part` (K-12): the pages the scenes or pages it names, under
    /// the numbers of the book, or the sides of a character.
    pub fn export_part_pdf(
        &mut self,
        path: &Path,
        print: &ScriptPrint,
        part: &PrintPart,
    ) -> Result<(), ServiceError> {
        let sheet = self.print_sheet(print, part)?;

        write_file(&self.dir, path, klappe_export::script_pdf(&sheet))
    }

    /// What a PDF of `part` holds, laid out from the text now.
    pub(super) fn print_sheet(
        &mut self,
        print: &ScriptPrint,
        part: &PrintPart,
    ) -> Result<ScriptSheet, ServiceError> {
        check_printable(print.watermark.as_slice())?;
        if let PrintPart::Sides(figure) = part {
            return self.sides_sheet(figure, print);
        }
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        self.paginate(print.language);
        let Some(layout) = &self.layout else {
            return Err(ServiceError::NoScript);
        };

        self.part_sheet(layout, &self.project.script, print, part)
    }

    /// What `PrintPart::Sides` can print, `(name, replies)`, most replies first. Unlike
    /// `dialogue_figures` it needs no save: a report needs the registered character, sides
    /// only its cue.
    pub fn sides_figures(&self) -> Vec<(String, usize)> {
        speakers(self.script_text(), &self.project)
    }

    /// The sheet of `part` from `layout`; refused if the book lacks the part, or has no
    /// changed page where only those are asked for.
    fn part_sheet(
        &self,
        layout: &Layout,
        setup: &ScriptSetup,
        print: &ScriptPrint,
        part: &PrintPart,
    ) -> Result<ScriptSheet, ServiceError> {
        let revision = self.revision_of(print, layout)?;
        let keep = layout.part_places(part)?;
        let speech = self.speech_of(layout, print)?;
        let running = self.running_of(layout, &self.project.page_lines, print);
        let rev = revision.as_ref();
        let sheet = layout.sheet_of(setup, print, &running, rev, keep.as_ref(), &speech);
        if print.revisions != Revisions::ChangedPages || !sheet.pages.is_empty() {
            return Ok(sheet);
        }

        // Is it the part that has none, or the book?
        let book = layout.sheet_of(setup, print, &running, rev, None, &speech);
        match book.pages.is_empty() {
            true => Err(ServiceError::NoChangedPages),
            false => Err(ServiceError::NoChangedPicked),
        }
    }

    /// The speeches `print` highlights on the pages of `layout` (K-15).
    fn speech_of(&self, layout: &Layout, print: &ScriptPrint) -> Result<Speech, ServiceError> {
        let (book, names) = (self.script_text(), &print.highlight);

        speech(layout.located(), book, &self.project, names)
    }

    /// Whether `part` can be printed on `paper` from the text now, without writing: what a
    /// dialog asks while the list is typed (K-12).
    pub fn check_part(
        &self,
        part: &PrintPart,
        paper: ScriptPaper,
        language: Language,
    ) -> Result<(), ServiceError> {
        if let PrintPart::Sides(figure) = part {
            sides(self.script_text(), &self.project, figure)?;

            return Ok(());
        }
        let (layout, _) = self.trial_layout(paper, language)?;

        layout.part_places(part).map(|_| ())
    }

    /// `check_part` for the pages changed since the last locked version (DB-43).
    pub fn check_changed_pages(
        &self,
        paper: ScriptPaper,
        language: Language,
    ) -> Result<(), ServiceError> {
        let (layout, setup) = self.trial_layout(paper, language)?;
        // Which pages changed depends on neither numbers nor head and foot.
        let print = ScriptPrint {
            scene_numbers: SceneNumbers::Shown,
            language,
            revisions: Revisions::ChangedPages,
            watermark: None,
            highlight: Vec::new(),
        };

        self.part_sheet(&layout, &setup, &print, &PrintPart::Book)
            .map(|_| ())
    }

    /// The head and foot `lines` for a print of `layout`.
    fn running_of<'a>(
        &self,
        layout: &Layout,
        lines: &'a PageLines,
        print: &ScriptPrint,
    ) -> Running<'a> {
        let last = layout.last_label().to_owned();

        self.running(lines, layout.title_and_draft(), print.language, last)
    }

    /// A layout of the text now on `paper`, with its setup, for a check: the session's stays
    /// the one the window shows.
    fn trial_layout(
        &self,
        paper: ScriptPaper,
        language: Language,
    ) -> Result<(Layout, ScriptSetup), ServiceError> {
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        let setup = ScriptSetup {
            paper,
            ..self.project.script
        };
        let lock = self.page_lock();
        let layout = lay_out(self.script_text(), &setup, language, lock.as_ref());

        Ok((layout, setup))
    }
}

/// `setup` as the project form keeps it: the words at a page break only stay international
/// for a German project.
fn settled(mut setup: ScriptSetup) -> ScriptSetup {
    if setup.language == Some(ScriptLanguage::En) {
        setup.words = ScriptWords::Local;
    }

    setup
}
