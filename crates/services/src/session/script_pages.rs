use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::export::write_file;
use super::outside::PROJECT_FILE;
use super::Session;
use crate::catalog::Language;
use crate::error::ServiceError;
use crate::page_lines::{stored, Running};
use crate::recipients::{check_printable, cleaned, file_names, Existing};
use crate::script_pages::{
    lay_out, layout_language, Layout, PageLock, RevisionStrip, SceneSpan, ScriptPages, ScriptPrint,
    Source,
};
use crate::script_part::PrintPart;
use crate::session::{Revisions, Strip};
use crate::sides::{sides, speakers, speech, Speech};
use klappe_export::{ScriptSheet, SheetPage};
use klappe_model::{
    Autocorrect, FormatChecks, Numbering, PageLines, SceneContinued, ScriptLanguage, ScriptPaper,
    ScriptSetup, ScriptWords,
};
use klappe_script::{autocorrect, Correction};

/// A print as a dialog has it, nothing of it kept yet.
#[derive(Debug, Clone, PartialEq)]
pub struct PrintOrder {
    /// Its watermark is taken from `recipients`.
    pub print: ScriptPrint,
    pub part: PrintPart,
    pub paper: ScriptPaper,
    /// Head and foot as a surface shows them, if changed; else the project's.
    pub lines: Option<PageLines>,
    /// Whose names go across the pages (K-16); none: no watermark.
    pub recipients: Vec<String>,
}

impl PrintOrder {
    /// The print with the first recipient's name across it.
    fn printed(&self) -> ScriptPrint {
        ScriptPrint {
            watermark: cleaned(&self.recipients).into_iter().next(),
            ..self.print.clone()
        }
    }

    fn stored_lines(&self) -> Option<PageLines> {
        let lines = self.lines.clone()?;

        Some(stored(self.print.language, lines))
    }
}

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
    /// typing in the screenplay never lays out (the print preview keeps a layout of its own,
    /// `preview_pages`). A surface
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
        let source = Source::of(
            self.script_text(),
            &self.project.script,
            &self.project.words,
            fallback,
            lock,
        );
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
        self.layout = Some(lay_out(
            text,
            &self.project.script,
            &self.project.words,
            fallback,
            lock.as_ref(),
        ));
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
        self.activate_words();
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
    /// language, else the surface's. From byte `typed_from` on `text` was typed key by key.
    pub fn autocorrect(
        &self,
        text: &str,
        end: usize,
        typed: char,
        typed_from: usize,
        surface: Language,
    ) -> Option<Correction> {
        let language = layout_language(&self.project.script, surface);

        let rules = &self.project.autocorrect;

        autocorrect(text, end, typed, typed_from, rules, language)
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
        self.activate_words();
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
        let strip = self.strip_of(print, layout).unwrap_or_default();
        let running = self.running_of(layout, &self.project.page_lines, print);
        let (setup, rev) = (&self.project.script, revision.as_ref());
        let sheet = layout.sheet_of(setup, print, &running, rev, None, (&speech, &strip));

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
        self.kept_if_written(paper, None, |s| s.export_part_pdf(path, print, part))
    }

    /// Runs `write` with `paper` and the head and foot `lines` (as the file keeps them; none:
    /// the project's) as the project's. They stay if it wrote, else the project is as it was.
    fn kept_if_written<T>(
        &mut self,
        paper: ScriptPaper,
        lines: Option<PageLines>,
        write: impl FnOnce(&mut Session) -> Result<T, ServiceError>,
    ) -> Result<T, ServiceError> {
        let (before, changed) = (self.project.script, self.project_changed);
        let before_lines = self.project.page_lines.clone();
        let (dirty, unbacked) = (self.dirty, self.unbacked);
        let (layout, lengths) = (self.layout.clone(), self.lengths.clone());
        self.set_script_setup(ScriptSetup { paper, ..before });
        if let Some(lines) = lines.filter(|lines| *lines != before_lines) {
            self.project.page_lines = lines;
            self.project_changed = true;
            self.touch();
        }

        let result = write(self);
        if result.is_err() {
            self.project.script = before;
            self.project.page_lines = before_lines;
            self.project_changed = changed;
            self.dirty = dirty;
            self.unbacked = unbacked;
            self.layout = layout;
            self.lengths = lengths;
        }

        result
    }

    /// The pages the file of `order` would have, for the first recipient. Writes nothing and
    /// changes neither the project nor the window's layout.
    pub fn preview_pages(&mut self, order: &PrintOrder) -> Result<Vec<SheetPage>, ServiceError> {
        let print = order.printed();
        let lines = order
            .stored_lines()
            .unwrap_or_else(|| self.project.page_lines.clone());
        let setup = ScriptSetup {
            paper: order.paper,
            ..self.project.script
        };
        // Sides lay their own out.
        if !matches!(order.part, PrintPart::Sides(_)) {
            self.lay_preview(&setup, print.language);
        }
        let book = self.preview_layout.as_ref();
        let sheet = self.sheet_on(book, (&setup, &lines), &print, &order.part)?;

        Ok(klappe_export::script_sheet_pages(&sheet))
    }

    /// Writes `order` to `path`; its paper and head and foot become the project's with it.
    pub fn export_order(&mut self, path: &Path, order: &PrintOrder) -> Result<(), ServiceError> {
        let print = order.printed();

        self.kept_if_written(order.paper, order.stored_lines(), |s| {
            s.export_part_pdf(path, &print, &order.part)
        })
    }

    /// `export_order` once for every recipient into `dir` (`export_recipient_pdfs`).
    pub fn export_order_to(
        &mut self,
        dir: &Path,
        order: &PrintOrder,
        existing: Existing,
    ) -> Result<Vec<PathBuf>, ServiceError> {
        let what = (&order.print, &order.part);

        self.kept_if_written(order.paper, order.stored_lines(), |s| {
            s.export_recipient_pdfs(dir, &order.recipients, what, existing)
        })
    }

    /// How many files `order` makes, and the file offered for it: next to the project folder,
    /// named by the title, for a single recipient `<title> - <name>.pdf`.
    pub fn order_target(&self, order: &PrintOrder) -> (usize, PathBuf) {
        let names = cleaned(&order.recipients);
        let title = &self.project.title;
        let single = match names.as_slice() {
            [_] => file_names(title, &names).into_iter().next(),
            _ => None,
        };
        let path = match single {
            Some(file) => self.offered_file(title, "pdf").with_file_name(file),
            None => self.offered_file(title, "pdf"),
        };

        (names.len().max(1), path)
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
    fn sides_sheet(
        &self,
        figure: &str,
        setup: &ScriptSetup,
        print: &ScriptPrint,
    ) -> Result<ScriptSheet, ServiceError> {
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }

        let sides = sides(self.script_text(), &self.project, figure)?;
        let words = &self.project.words;
        let layout = lay_out(&sides.text, setup, words, print.language, None);
        let plain = ScriptPrint {
            revisions: Revisions::Off,
            revision_strip: RevisionStrip::Off,
            ..print.clone()
        };
        // Sides keep their own head: the figure's name, and the page number from page 2; not
        // the project's fields.
        let speech = self.speech_of(&layout, print)?;
        let lines = PageLines::default();
        let running = self.running_of(&layout, &lines, &plain);
        let marks = (&speech, &Strip::default());
        let mut sheet = layout.sheet_of(setup, &plain, &running, None, None, marks);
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
        // Sides lay their own out; the window's layout stays.
        if !matches!(part, PrintPart::Sides(_)) && !self.script_text().trim().is_empty() {
            self.paginate(print.language);
        }
        let on = (&self.project.script, &self.project.page_lines);

        self.sheet_on(self.layout.as_ref(), on, print, part)
    }

    /// The one place a sheet is made, for a file and for the preview: sides lay their own out,
    /// anything else is cut from `book`.
    fn sheet_on(
        &self,
        book: Option<&Layout>,
        (setup, lines): (&ScriptSetup, &PageLines),
        print: &ScriptPrint,
        part: &PrintPart,
    ) -> Result<ScriptSheet, ServiceError> {
        check_printable(print.watermark.as_slice())?;
        if let PrintPart::Sides(figure) = part {
            return self.sides_sheet(figure, setup, print);
        }
        if self.script_text().trim().is_empty() {
            return Err(ServiceError::NoScript);
        }
        let Some(layout) = book else {
            return Err(ServiceError::NoScript);
        };

        self.part_sheet(layout, (setup, lines), print, part)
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
        (setup, lines): (&ScriptSetup, &PageLines),
        print: &ScriptPrint,
        part: &PrintPart,
    ) -> Result<ScriptSheet, ServiceError> {
        let revision = self.revision_of(print, layout)?;
        let keep = layout.part_places(part)?;
        let speech = self.speech_of(layout, print)?;
        let strip = self.strip_of(print, layout)?;
        let running = self.running_of(layout, lines, print);
        let (rev, marks) = (revision.as_ref(), (&speech, &strip));
        let sheet = layout.sheet_of(setup, print, &running, rev, keep.as_ref(), marks);
        if print.revisions != Revisions::ChangedPages || !sheet.pages.is_empty() {
            return Ok(sheet);
        }

        // Is it the part that has none, or the book?
        let book = layout.sheet_of(setup, print, &running, rev, None, marks);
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

    /// Lays the text out for the preview unless its last layout still holds.
    fn lay_preview(&mut self, setup: &ScriptSetup, language: Language) {
        let source = Source::of(
            self.script_text(),
            setup,
            &self.project.words,
            language,
            self.page_lock_id(),
        );
        if self
            .preview_layout
            .as_ref()
            .is_some_and(|l| l.is_for(&source))
        {
            return;
        }

        let lock = self.page_lock();
        let words = &self.project.words;
        let layout = lay_out(self.script_text(), setup, words, language, lock.as_ref());
        self.preview_layout = Some(layout);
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
