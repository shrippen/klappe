//! The editor's state and what keys and the mouse do to it; no drawing, no terminal.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, Instant};

use klappe_services::{
    error_text, load_notes_text, outline_info, refold, BookLinks, FoldMemory, OnOutside,
    OutlineEntry, OutlineInfo, Saved, SceneLinks, ServiceError, Session, Slot, WordLists,
};
use ratatui::layout::Rect;

use crate::buffer::Pos;
use crate::editor::Editor;
use crate::fountain::{analyse, Analysis};
use crate::i18n::{Language, Texts};
use crate::layout::Layout;

mod backup;
mod book;
mod compose;
mod find;
mod goto;
mod help;
mod keys;
mod numbers;
mod outline;
mod outside;
mod pdf;
mod title;

pub(crate) use backup::Backup;
pub(crate) use compose::Suggest;
pub(crate) use find::{Find, FindField};
pub(crate) use numbers::NumbersForm;
pub(crate) use outline::{list_top, INDENT};
pub(crate) use pdf::{PdfForm, PdfRow, PDF_ROWS};
pub(crate) use title::TitleForm;

/// Open and close a parenthetical.
const PAREN_OPEN: char = '(';
const PAREN_CLOSE: char = ')';
/// `Alt+` key: the cursor line becomes a scene heading / a transition. Alt letters reach every
/// terminal as Esc + letter, which `Ctrl+digit` does not, and no other editor key uses them.
const KEY_HEADING: char = 'h';
const KEY_TRANSITION: char = 't';
/// Rows one mouse wheel notch scrolls.
const WHEEL_ROWS: usize = 3;
/// Entries a PageUp/PageDown moves in the scene list.
const LIST_PAGE: usize = 10;
/// Text width and height before the first frame says the real ones.
const DEFAULT_WIDTH: usize = 80;
const DEFAULT_HEIGHT: usize = 24;
/// The scene list shows by itself from this terminal width on (`Ctrl+B` overrides).
const LIST_AUTO_MIN_COLS: u16 = 100;
/// Terminal width before the first frame says the real one.
const DEFAULT_SCREEN_COLS: u16 = 80;

/// Time without a key before the pages are laid out again (DN-02).
pub const IDLE_BEFORE_PAGES: Duration = Duration::from_secs(5);

/// Whether the program goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Quit,
}

/// Which pane the keys go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Focus {
    List,
    Editor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Normal,
    Help,
    ConfirmQuit,
    /// `Ctrl+P`: search box over the scenes.
    Goto,
    /// `Ctrl+F`: search and replace.
    Find,
    /// `Ctrl+T`: the title page form.
    Title,
    /// `Ctrl+N`: how the scenes are numbered.
    Numbers,
    /// `Ctrl+K`: the open questions about the book.
    Book,
    /// A backup of unsaved work from an earlier run waits for an answer.
    Backup,
    /// `Ctrl+E`: the script as PDF.
    Pdf,
    /// A save found the screenplay changed outside and here: reload or overwrite.
    Outside,
}

/// A message for the status line, until the next key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Notice {
    Saved,
    SaveFailed(String),
    /// Matches replaced by "Replace all".
    Replaced(usize),
    /// What loaded but is odd in the project.
    Loaded(String),
    /// The questions about the book wait for the editor's text to be saved.
    SaveFirst,
    /// What the PDF export did, or why it did not start.
    Pdf(String),
    /// What the editor took from a change outside, or dropped for it.
    Outside(String),
}

#[derive(Debug)]
pub struct App {
    session: Session,
    file: String,
    pub(crate) texts: Texts,
    links: BookLinks,
    /// Per heading of the editor's text, the place its links were read at (`BookLinks::pair`).
    paired: Vec<Option<usize>>,
    pub(crate) editor: Editor,
    pub(crate) analysis: Analysis,
    /// Length and fold key of each entry of `analysis.outline`.
    pub(crate) outline_info: Vec<OutlineInfo>,
    pub(crate) layout: Layout,
    pub(crate) focus: Focus,
    pub(crate) mode: Mode,
    pub(crate) notice: Option<Notice>,
    /// What the register has to say about the book (`book_report_text`); empty when nothing.
    pub(crate) book_note: String,
    /// Editor undo depth at each book answer that Ctrl+Z can take back, oldest first.
    answered: Vec<usize>,
    /// Editor undo depth and edit count at each taken-back answer that Ctrl+Y can do again.
    unanswered: Vec<(usize, u64)>,
    /// Selected entry of the outline (an index into `analysis.outline`).
    pub(crate) list_sel: usize,
    /// Sections folded in the outline, by the key of `outline_info`.
    collapsed: HashSet<String>,
    folds: FoldMemory,
    /// What is typed to narrow the outline.
    pub(crate) list_filter: String,
    /// Where the outline's rows were drawn, for the mouse.
    list_area: Rect,
    /// First visible screen row of the editor.
    pub(crate) scroll: usize,
    /// What the search box has been typed, and its selected match.
    pub(crate) goto_query: String,
    pub(crate) goto_sel: usize,
    /// First line of the help shown; the help scrolls when the screen is low.
    pub(crate) help_scroll: usize,
    /// The element a line was turned into by Enter or Tab and not left since: the line and
    /// its slot. A line with no text yet has no kind of its own.
    pub(crate) pending: Option<(usize, Slot)>,
    /// What can be completed at the cursor.
    pub(crate) suggest: Option<Suggest>,
    /// Revision a suggestion was dismissed at; none shows until the text changes.
    suggest_off: Option<u64>,
    pub(crate) find: Find,
    pub(crate) title: Option<TitleForm>,
    pub(crate) numbers: Option<NumbersForm>,
    pub(crate) pdf: Option<PdfForm>,
    /// Chosen row of the open question in `Mode::Book`.
    pub(crate) book_sel: usize,
    /// What waits for an answer in `Mode::Backup`.
    pub(crate) backup: Option<Backup>,
    /// Revision of the text the backup holds.
    autosaved: u64,
    /// `Ctrl+B`; `None` follows the terminal width.
    list_override: Option<bool>,
    screen_cols: u16,
    width: usize,
    height: usize,
    saved_revision: u64,
    /// Revision, width, page computation and own words (K-24) the analysis and layout were
    /// built for.
    built_for: Option<(u64, usize, u64, WordLists)>,
    lang: Language,
    /// Counts the page computations; the layout follows it (`built_for`).
    pages_run: u64,
    /// The editor's revision the last page computation read.
    pages_for: u64,
    /// The own words it read the book with.
    pages_words: WordLists,
    /// When the last key came; the pages wait `IDLE_BEFORE_PAGES` after it.
    last_key: Option<Instant>,
}

impl App {
    /// Opens the project folder through the session.
    pub fn open(dir: &Path, lang: Language) -> Result<Self, ServiceError> {
        let mut session = Session::open(dir)?;
        let links = session.book_links();
        let editor = Editor::new(session.script_text());
        let file = dir.file_name().map_or_else(
            || dir.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );

        let mut app = Self {
            session,
            file,
            texts: Texts::new(lang),
            links,
            paired: Vec::new(),
            saved_revision: editor.revision(),
            editor,
            analysis: Analysis::default(),
            outline_info: Vec::new(),
            layout: Layout::default(),
            focus: Focus::Editor,
            mode: Mode::Normal,
            notice: None,
            book_note: String::new(),
            answered: Vec::new(),
            unanswered: Vec::new(),
            list_sel: 0,
            collapsed: HashSet::new(),
            folds: FoldMemory::default(),
            list_filter: String::new(),
            list_area: Rect::default(),
            scroll: 0,
            goto_query: String::new(),
            goto_sel: 0,
            help_scroll: 0,
            pending: None,
            suggest: None,
            suggest_off: None,
            find: Find::default(),
            title: None,
            numbers: None,
            pdf: None,
            book_sel: 0,
            backup: None,
            autosaved: 0,
            list_override: None,
            screen_cols: DEFAULT_SCREEN_COLS,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            built_for: None,
            lang,
            pages_run: 0,
            pages_for: 0,
            pages_words: WordLists::default(),
            last_key: None,
        };
        app.autosaved = app.editor.revision();
        app.refresh_book_note();
        let notes = load_notes_text(lang, app.session.load_notes());
        if !notes.is_empty() {
            app.notice = Some(Notice::Loaded(notes));
        }
        app.check_backup();
        app.recompute_pages();
        app.refresh();

        Ok(app)
    }

    /// The pages of the last computation (DN-02), `None` never in practice: `open` lays out.
    pub(crate) fn pages(&self) -> Option<&klappe_services::ScriptPages> {
        self.session.script_pages()
    }

    pub(crate) fn file_name(&self) -> &str {
        &self.file
    }

    /// The text as it is in the editor, saved or not.
    pub fn text(&self) -> String {
        self.editor.text()
    }

    fn refresh_book_note(&mut self) {
        let report = self.session.book_report();

        self.book_note = klappe_services::book_report_text(self.lang, &report);
    }

    pub fn is_modified(&self) -> bool {
        self.editor.revision() != self.saved_revision
    }

    pub(crate) fn cursor(&self) -> Pos {
        self.editor.cursor()
    }

    /// The terminal width of the frame being drawn. A list that is no longer on screen
    /// gives up the focus: keys would go to something the user cannot see.
    pub(crate) fn set_screen(&mut self, cols: u16) {
        self.screen_cols = cols;
        if !self.list_shown() && self.focus == Focus::List {
            self.focus = Focus::Editor;
        }
    }

    /// Whether the scene list is on screen.
    pub(crate) fn list_shown(&self) -> bool {
        self.list_override
            .unwrap_or(self.screen_cols >= LIST_AUTO_MIN_COLS)
    }

    /// The text size the next frame has; rebuilds the layout when it changed.
    pub(crate) fn set_view(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height.max(1);
        self.refresh();
        self.clamp_scroll();
    }

    /// Lays the pages out again for the text as it is in the editor (DN-02): the page
    /// breaks and scene lengths shown from now on are those of this text.
    pub fn recompute_pages(&mut self) {
        let text = self.editor.text();

        self.session.paginate_text(&text, self.lang);
        self.pages_for = self.editor.revision();
        self.pages_words = self.session.project().words.clone();
        self.pages_run += 1;
        self.refresh();
    }

    /// How long until the pages are due, `None` if they are up to date. They are due
    /// `IDLE_BEFORE_PAGES` after the last key; a key never waits for them.
    pub fn pages_wait(&self, now: Instant) -> Option<Duration> {
        if !self.pages_stale() {
            return None;
        }
        let since = self
            .last_key
            .map_or(IDLE_BEFORE_PAGES, |at| now.saturating_duration_since(at));

        Some(IDLE_BEFORE_PAGES.saturating_sub(since))
    }

    /// Whether the text or the own words changed since the pages were laid out.
    pub(crate) fn pages_stale(&self) -> bool {
        self.pages_for != self.editor.revision() || self.pages_words != self.session.project().words
    }

    /// Rebuilds what depends on the text or the width, if either changed.
    pub(crate) fn refresh(&mut self) {
        let words = &self.session.project().words;
        let key = (self.editor.revision(), self.width, self.pages_run);
        let built = self.built_for.as_ref();
        if built.is_some_and(|(r, w, p, known)| (*r, *w, *p) == key && known == words) {
            return;
        }
        self.built_for = Some((key.0, key.1, key.2, words.clone()));

        let before = std::mem::replace(&mut self.analysis, analyse(self.editor.lines()));
        self.refold(&before.outline);
        self.pair_links();
        self.outline_info = outline_info(&self.analysis.outline, self.pages());
        self.apply_pending();
        let breaks: Vec<(usize, usize)> = self
            .session
            .script_pages()
            .map(|p| p.breaks.iter().map(|b| (b.line, b.page)).collect())
            .unwrap_or_default();
        self.layout = Layout::build(
            self.editor.lines(),
            &self.analysis.kinds,
            self.width,
            &breaks,
        );
        self.list_sel = self
            .list_sel
            .min(self.analysis.outline.len().saturating_sub(1));
    }

    /// Carries the folded sections from the outline `before` over to the one now.
    fn refold(&mut self, before: &[OutlineEntry]) {
        // The register's lines are those of the saved text: headings alone tell twins apart.
        let ids = HashMap::new();

        // `before` first: what is folded was set on it.
        for entries in [before, &self.analysis.outline] {
            self.collapsed = refold(&self.collapsed, &mut self.folds, entries, &ids);
        }
    }

    fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.min(self.layout.len().saturating_sub(1));
    }

    /// Scrolls just far enough to show the cursor.
    fn show_cursor(&mut self) {
        let row = self.layout.row_of(self.editor.cursor());
        if row < self.scroll {
            self.scroll = row;
        }
        if row >= self.scroll + self.height {
            self.scroll = row + 1 - self.height;
        }
    }

    fn switch_focus(&mut self) -> Flow {
        // Tab into a hidden list shows it.
        if !self.list_shown() {
            self.list_override = Some(true);
        }
        self.focus = match self.focus {
            Focus::List => Focus::Editor,
            Focus::Editor => Focus::List,
        };
        // The list starts at the scene the cursor is in.
        if self.focus == Focus::List {
            let scene = self.analysis.scene_at(self.editor.cursor().line);
            self.list_sel = scene.and_then(|i| self.entry_of_scene(i)).unwrap_or(0);
            self.snap_selection();
        }

        Flow::Continue
    }

    fn toggle_list(&mut self) -> Flow {
        let shown = self.list_shown();
        self.list_override = Some(!shown);
        if shown && self.focus == Focus::List {
            self.focus = Focus::Editor;
        }

        Flow::Continue
    }

    fn edit_with(&mut self, action: fn(&mut Editor)) -> Flow {
        action(&mut self.editor);
        self.focus = Focus::Editor;
        self.pending = None;
        self.built_for = None;
        Flow::Continue
    }

    /// Writes the text through the session. A screenplay changed outside and in the editor
    /// opens the question (`Mode::Outside`) and writes nothing.
    fn save(&mut self) -> Flow {
        // The register follows changed text without an undo step: answers before it stay.
        if self.is_modified() {
            self.forget_answers();
        }
        // An editor nobody typed in follows what changed outside; nothing is left to save.
        if !self.is_modified() && self.follow_outside() {
            return Flow::Continue;
        }

        self.session.set_script_text(&self.editor.text());
        match self.session.save_script(OnOutside::Ask) {
            Ok(Saved::Conflict) => self.mode = Mode::Outside,
            Ok(Saved::Done) => self.saved(),
            Err(e) => self.notice = Some(Notice::SaveFailed(error_text(self.lang, &e))),
        }

        Flow::Continue
    }

    /// Reads what the project links to the scenes of the book again, where the session's text
    /// or register moved.
    pub(super) fn read_links(&mut self) {
        self.links = self.session.book_links();
        self.pair_links();
    }

    /// Pairs the headings of the editor's text with the scenes the links were read for, so
    /// counts and chips follow headings typed or deleted before a save.
    fn pair_links(&mut self) {
        let now: Vec<(&str, Option<&str>)> = self
            .analysis
            .scenes
            .iter()
            .map(|s| (s.heading.as_str(), s.number.as_deref()))
            .collect();
        self.paired = self.links.pair(&now);
    }

    /// The links of the scene with the n-th heading of the editor's text.
    pub(crate) fn scene_links(&self, index: usize) -> Option<&SceneLinks> {
        let place = self.paired.get(index).copied().flatten()?;

        self.links.get(place)
    }

    /// After a save: the editor takes the numbers as written, and the book's note is fresh.
    fn saved(&mut self) {
        let text = self.session.script_text();
        if text != self.editor.text() {
            self.editor.set_text(text);
            self.built_for = None;
        }
        self.saved_revision = self.editor.revision();
        self.read_links();
        self.refresh_book_note();
        // What a conversion told just before (`follow_outside`) outweighs "saved".
        if !matches!(self.notice, Some(Notice::Loaded(_))) {
            self.notice = Some(Notice::Saved);
        }
        self.tell_notes();
    }

    /// Moves the cursor to the heading of scene `index`.
    fn jump_to(&mut self, index: usize) {
        let Some(scene) = self.analysis.scenes.get(index) else {
            return;
        };
        self.editor.go_to_line(scene.line);
        self.focus = Focus::Editor;
        self.list_sel = self.entry_of_scene(index).unwrap_or(self.list_sel);

        // The heading goes to the top of the view.
        self.scroll = self.layout.row_of(self.editor.cursor());
    }
}
