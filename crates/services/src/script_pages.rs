//! The screenplay on pages (DB-30 to DB-32, DB-70): the layout of `script/` as data for the
//! surfaces, and as the input of export's screenplay PDF.
//!
//! ```text
//! text ─► parse_located ─► script::paginate ─► Layout ─┬─► ScriptPages (page breaks, lengths)
//!                                                      └─► export::ScriptSheet (the PDF)
//! ```

use std::collections::{BTreeSet, HashMap, HashSet};

use klappe_export::{
    Bookmarked, Face, Paper, Revised, ScriptLine, ScriptPage, ScriptRun, ScriptSection,
    ScriptSheet, TitlePage, Underline,
};
use klappe_model::{
    PageStart, SceneContinued, ScriptLanguage, ScriptPaper, ScriptSetup, ScriptWords, WordLists,
};
use klappe_script::{
    carry, length_text, lines_text, page_starts, paginate_locked, parse_located, plain_text,
    title_fields, unify_newlines, ContdAfterAction, Element, Located, Marks, Noted, PageKind,
    PageOptions, PageSize, Pagination, Words, TEXT_COLUMNS, TITLE_KEYS,
};

pub use klappe_export::SceneNumbers;

use crate::catalog::Language;
use crate::error::ServiceError;
use crate::page_lines::{OnPage, Running};
use crate::scene_number::printed_numbers;
use crate::script_part::{select, PrintPart};
use crate::session::{Revision, Revisions, Strip};
use crate::sides::Speech;
use crate::versions::text_language;

/// The first line of a page after the first (DB-30).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageBreak {
    /// The page that starts here, from 2 (its place among the pages, struck ones counted).
    pub page: usize,
    /// What the page is called: `3`, or `3A` once the pages are locked (DB-34).
    pub label: String,
    /// The text line (from 0) the page starts at; the break is above it.
    pub line: usize,
}

/// A scene as the last layout has it (DB-20, DB-32).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneSpan {
    /// The text line (from 0) of its heading.
    pub line: usize,
    pub page: usize,
    /// Length in eighths of a page, at least 1.
    pub eighths: usize,
    /// The length as a list shows it: `2 3/8`.
    pub length: String,
}

/// What the last layout of the screenplay found; the editor shows it until the next one.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptPages {
    pub breaks: Vec<PageBreak>,
    /// In script order.
    pub scenes: Vec<SceneSpan>,
    pub pages: usize,
    pub eighths: usize,
    /// One page of the paper, one minute (DB-32).
    pub minutes: f64,
    /// The length of the whole script as a list shows it.
    pub length: String,
}

impl ScriptPages {
    /// What `page` is called on paper: `3`, or `3A` once the pages are locked (page 1 has no
    /// break, so its number).
    pub(crate) fn label_of(&self, page: usize) -> String {
        self.breaks
            .iter()
            .find(|b| b.page == page)
            .map_or_else(|| page.to_string(), |b| b.label.clone())
    }
}

impl ScriptPages {
    /// What the page of text line `line` is called on paper (`3`, `3A`).
    pub(crate) fn label_at(&self, line: usize) -> String {
        let started = self.breaks.iter().rev().find(|b| b.line <= line);

        started.map_or_else(|| 1.to_string(), |b| b.label.clone())
    }
}

/// The catalogue key of the title page's bookmark.
const TITLE_PAGE_KEY: &str = "script.pdfTitlePage";

/// Whether each page of a screenplay PDF shows the colour of its revision (K-52).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RevisionStrip {
    #[default]
    Off,
    On,
}

/// What a screenplay PDF is asked to be (DB-70).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptPrint {
    pub scene_numbers: SceneNumbers,
    /// Used for the words (MORE) and (CONT'D) when the project has no language (DN-05).
    pub language: Language,
    /// Mark what changed since the last locked version (DB-41).
    pub revisions: Revisions,
    /// The recipient's name, across every page (K-16).
    pub watermark: Option<String>,
    /// Figures whose speeches get a colour each, in this order (K-15).
    pub highlight: Vec<String>,
    /// A strip in the colour of each page's revision (K-52).
    pub revision_strip: RevisionStrip,
}

/// The book as it is, nothing added: the base of a print that names only what it changes.
impl Default for ScriptPrint {
    fn default() -> Self {
        ScriptPrint {
            scene_numbers: SceneNumbers::Hidden,
            language: Language::English,
            revisions: Revisions::Off,
            watermark: None,
            highlight: Vec::new(),
            revision_strip: RevisionStrip::Off,
        }
    }
}

/// A laid-out screenplay, kept for the next export and for the editor.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    pagination: Pagination,
    /// The elements with their text lines, to say which line of the text a printed row is from.
    located: Vec<Located>,
    title_page: Vec<(String, String)>,
    pub(crate) view: ScriptPages,
    /// What it was laid out from: the text (as a hash), the setup, the fallback language and
    /// the locked version.
    made_for: Source,
    /// Whether it was laid out with scene continuations (K-40); a version locked from it
    /// keeps that.
    pub(crate) continued: SceneContinued,
}

/// The pages of the last locked version (DB-34): its text and where each page started.
#[derive(Debug, Clone)]
pub(crate) struct PageLock {
    pub(crate) id: String,
    pub(crate) text: String,
    pub(crate) starts: Vec<PageStart>,
    /// Whether its pages carry scene continuations (K-40): it decides, not the project.
    pub(crate) continued: SceneContinued,
}

/// The input of a layout, to see whether it is still the one for the text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Source {
    text: u64,
    setup: ScriptSetup,
    /// The project's own words: they can turn a line into a heading (K-24).
    words: WordLists,
    fallback: Language,
    lock: Option<String>,
}

/// Whether scene continuations are laid out: as the locked pages were, else as the project
/// says (K-40).
fn continued(setup: &ScriptSetup, lock: Option<&PageLock>) -> SceneContinued {
    lock.map_or(setup.scene_continued, |l| l.continued)
}

impl Source {
    pub(crate) fn of(
        text: &str,
        setup: &ScriptSetup,
        words: &WordLists,
        fallback: Language,
        lock: Option<&str>,
    ) -> Self {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(text, &mut hasher);

        Self {
            text: std::hash::Hasher::finish(&hasher),
            setup: *setup,
            words: words.clone(),
            fallback,
            lock: lock.map(str::to_owned),
        }
    }
}

/// The language the layout is in: the project's, else the surface's.
pub(crate) fn layout_language(setup: &ScriptSetup, fallback: Language) -> ScriptLanguage {
    setup.language.unwrap_or_else(|| fallback.into())
}

/// International words, or those of the project's language; the surface's language stands in
/// while the project has none.
fn words(setup: &ScriptSetup, fallback: Language) -> Words {
    let language = layout_language(setup, fallback);
    let local = setup.words == ScriptWords::Local;

    if local && language == ScriptLanguage::De {
        Words::GERMAN
    } else {
        Words::ENGLISH
    }
}

pub(crate) fn size(setup: &ScriptSetup) -> PageSize {
    match setup.paper {
        ScriptPaper::A4 => PageSize::A4,
        ScriptPaper::Letter => PageSize::Letter,
    }
}

/// Pages `text`: parse, lay out (on the pages of `lock`, if the script is locked), find where
/// each page starts in the text.
pub(crate) fn lay_out(
    text: &str,
    setup: &ScriptSetup,
    own_words: &WordLists,
    fallback: Language,
    lock: Option<&PageLock>,
) -> Layout {
    let located = parse_located(text);
    let elements: Vec<Element> = located.iter().map(|l| l.element.clone()).collect();
    let mut options = PageOptions::new(size(setup), words(setup, fallback));
    if setup.contd_after_action {
        options.contd_after_action = ContdAfterAction::On;
    }
    options.line_slack = setup.line_slack;
    options.scene_continued = continued(setup, lock);
    let starts = lock.map(|l| carry(&l.text, text, &l.starts));
    let pagination = paginate_locked(&elements, &located, &options, &starts.unwrap_or_default());

    let view = ScriptPages {
        breaks: breaks(&pagination, &located),
        scenes: scenes(&pagination, &located),
        pages: pagination.pages.len(),
        eighths: pagination.eighths(),
        minutes: pagination.minutes(),
        length: length_text(pagination.eighths()),
    };

    Layout {
        made_for: Source::of(
            text,
            setup,
            own_words,
            fallback,
            lock.map(|l| l.id.as_str()),
        ),
        pagination,
        located,
        continued: options.scene_continued,
        title_page: title_fields(text),
        view,
    }
}

/// Bytes of the text before `at`, as the line of the element it falls on.
fn text_line(located: &[Located], element: usize, offset: usize) -> Option<usize> {
    let located = located.get(element)?;
    let text = lines_text(&located.element);
    let before = text.get(..offset).unwrap_or_default();
    let nth = before.matches('\n').count();

    located.lines.get(nth).or(located.lines.last()).copied()
}

fn breaks(pagination: &Pagination, located: &[Located]) -> Vec<PageBreak> {
    pagination
        .pages
        .iter()
        .skip(1)
        .filter_map(|page| {
            // A repeated name and (MORE) are not in the text; the break is above what is.
            let first = page.lines.iter().find(|l| !l.added)?;
            let line = text_line(located, first.element, first.offset)?;

            Some(PageBreak {
                page: page.number,
                label: page.label.clone(),
                line,
            })
        })
        .collect()
}

fn scenes(pagination: &Pagination, located: &[Located]) -> Vec<SceneSpan> {
    pagination
        .scenes
        .iter()
        .filter_map(|scene| {
            Some(SceneSpan {
                line: text_line(located, scene.element, 0)?,
                page: scene.page,
                eighths: scene.eighths,
                length: length_text(scene.eighths),
            })
        })
        .collect()
}

/// The value of the form field `name` (a `TITLE_KEYS` spelling).
fn title_key(title_page: &[(String, String)], name: &str) -> String {
    title_page
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| Noted::from(value.as_str()).to_string())
        .unwrap_or_default()
}

impl Layout {
    /// Where each page starts in the text it was laid out from, to lock them (DB-34).
    pub(crate) fn page_starts(&self, text: &str) -> Vec<PageStart> {
        let lines = unify_newlines(text).matches('\n').count() + 1;

        page_starts(&self.pagination, &self.located, lines)
    }

    /// Whether it was laid out from `source`.
    pub(crate) fn is_for(&self, source: &Source) -> bool {
        self.made_for == *source
    }

    /// The title and draft date of the title page, empty where it has none.
    pub(crate) fn title_and_draft(&self) -> (String, String) {
        let [title, _, _, _, draft_date, _] =
            TITLE_KEYS.map(|name| title_key(&self.title_page, name));

        (title, draft_date)
    }

    /// What the last page is called, `8` or `7A`; empty for a book without pages.
    pub(crate) fn last_label(&self) -> &str {
        self.pagination.pages.last().map_or("", |p| &p.label)
    }

    /// The elements the pages are made of, with their text lines.
    pub(crate) fn located(&self) -> &[Located] {
        &self.located
    }

    /// The sheet export prints: the rows of every page as columns, the head and foot of
    /// `running`, the title page from the title page keys of the text; with a `revision`, the
    /// marks of its lines and its header. With `keep` (K-12) only the pages of these places
    /// among the pages: loose sheets like those of a revision, under their own numbers,
    /// without title page. The speeches in `speech` are highlighted; `strip` colours the pages.
    pub(crate) fn sheet_of(
        &self,
        setup: &ScriptSetup,
        print: &ScriptPrint,
        running: &Running,
        revision: Option<&Revision>,
        keep: Option<&BTreeSet<usize>>,
        (speech, strip): (&Speech, &Strip),
    ) -> ScriptSheet {
        let only_changed = print.revisions == Revisions::ChangedPages && revision.is_some();
        let loose = only_changed || keep.is_some();
        let (mut above, closing) = self.sections();
        let marks = (revision, speech, strip);
        let pages = self.script_pages(marks, running, (only_changed, keep), &mut above);

        // The fields in the order of `TITLE_KEYS`, so a new spelling there reaches the PDF.
        let [title, credit, author, source, draft_date, contact] =
            TITLE_KEYS.map(|name| title_key(&self.title_page, name));
        // The pages of a revision are loose sheets for the ones who have the script already.
        let title_page = match loose {
            true => TitlePage::default(),
            false => TitlePage {
                title,
                credit,
                author,
                source,
                draft_date,
                contact,
            },
        };

        ScriptSheet {
            paper: match setup.paper {
                ScriptPaper::A4 => Paper::A4,
                ScriptPaper::Letter => Paper::Letter,
            },
            columns: TEXT_COLUMNS,
            title_page,
            pages,
            scene_numbers: print.scene_numbers,
            revision: revision.map(|r| r.header.clone()),
            title_page_mark: text_language(setup, print.language).text(TITLE_PAGE_KEY),
            // Loose sheets of a revision are not the script's outline.
            closing_sections: if loose { Vec::new() } else { closing },
            watermark: print.watermark.clone(),
        }
    }

    /// The places among the pages of what `part` prints: the pages the scenes it names are on,
    /// or the pages it names; `None` for the whole book and for sides, which lay out anew.
    pub(crate) fn part_places(
        &self,
        part: &PrintPart,
    ) -> Result<Option<BTreeSet<usize>>, ServiceError> {
        let pages = &self.pagination.pages;

        match part {
            PrintPart::Book | PrintPart::Sides(_) => Ok(None),
            PrintPart::Pages(list) => {
                let labels: Vec<String> = pages.iter().map(|p| p.label.clone()).collect();

                Ok(Some(select(list, &labels)?))
            }
            PrintPart::Scenes(list) => {
                let printed = printed_numbers(&self.located);
                let labels: Vec<String> = printed.iter().map(|p| p.number.clone()).collect();
                // A scene runs from its heading to the next one's.
                let spans: Vec<std::ops::Range<usize>> = select(list, &labels)?
                    .into_iter()
                    .map(|i| {
                        let end = printed.get(i + 1).map_or(self.located.len(), |n| n.element);

                        printed[i].element..end
                    })
                    .collect();

                Ok(Some(
                    pages
                        .iter()
                        .enumerate()
                        // The sheet for struck pages is no scene's; its line names element 0.
                        .filter(|(_, page)| page.omitted.is_empty())
                        .filter(|(_, page)| {
                            page.lines
                                .iter()
                                .any(|l| spans.iter().any(|s| s.contains(&l.element)))
                        })
                        .map(|(place, _)| place)
                        .collect(),
                ))
            }
        }
    }

    /// The sections of the script: for each scene (by its element) those above it since the
    /// scene before, and those after the last scene.
    fn sections(&self) -> (HashMap<usize, Vec<ScriptSection>>, Vec<ScriptSection>) {
        let mut above: HashMap<usize, Vec<ScriptSection>> = HashMap::new();
        let mut pending = Vec::new();
        let scenes: HashSet<usize> = self.pagination.scenes.iter().map(|s| s.element).collect();

        for (i, one) in self.located.iter().enumerate() {
            if let Element::Section { depth, text } = &one.element {
                // A bookmark says what a reader sees; a section of notes only has none.
                let title = plain_text(text);
                if !title.is_empty() {
                    pending.push(ScriptSection {
                        depth: *depth,
                        title,
                    });
                }
            }
            if scenes.contains(&i) {
                above.insert(i, std::mem::take(&mut pending));
            }
        }

        (above, pending)
    }

    /// The pages as export prints them; with `only_changed` those with a marked row, with
    /// `keep` those at its places.
    fn script_pages(
        &self,
        (revision, speech, strip): (Option<&Revision>, &Speech, &Strip),
        running: &Running,
        (only_changed, keep): (bool, Option<&BTreeSet<usize>>),
        above: &mut HashMap<usize, Vec<ScriptSection>>,
    ) -> Vec<ScriptPage> {
        let printed = printed_numbers(&self.located);
        let number_of = |element: usize| {
            printed
                .iter()
                .find(|p| p.element == element)
                .map(|p| p.number.clone())
        };

        self.pagination
            .pages
            .iter()
            .enumerate()
            .filter(|(place, _)| keep.is_none_or(|keep| keep.contains(place)))
            .map(|(_, page)| page)
            .filter(|page| !only_changed || self.page_changed(page, revision))
            .map(|page| {
                // The scene at the top: the last heading up to the first row from the text.
                // The sheet for struck pages is no scene's.
                let top = page.lines.iter().find(|l| !l.added);
                let scene = top
                    .filter(|_| page.omitted.is_empty())
                    .and_then(|top| printed.iter().rev().find(|p| p.element <= top.element));
                let (head, foot) = running.on(&OnPage {
                    number: page.number,
                    label: &page.label,
                    scene: scene.map_or("", |p| &p.number),
                });
                let lines = page
                    .lines
                    .iter()
                    .map(|line| ScriptLine {
                        row: line.row,
                        col: line.x,
                        text: line.text.clone(),
                        face: face_of(line.kind, Marks::default()),
                        runs: script_runs(line),
                        revised: self.revised(line, revision),
                        highlight: highlight_of(line, speech),
                        sections: match (line.kind, line.offset) {
                            (PageKind::Heading, 0) => {
                                above.remove(&line.element).unwrap_or_default()
                            }
                            _ => Vec::new(),
                        },
                        scene_number: match (line.kind, line.offset) {
                            (PageKind::Heading | PageKind::ContinuedTop, 0) => {
                                number_of(line.element)
                            }
                            _ => None,
                        },
                        bookmarked: match line.kind {
                            PageKind::ContinuedTop => Bookmarked::No,
                            _ => Bookmarked::Yes,
                        },
                    })
                    .collect();

                ScriptPage {
                    lines,
                    head,
                    foot,
                    strip: strip.of(page),
                }
            })
            .collect()
    }

    /// Whether whoever holds the last locked version needs the page (DB-43): a sheet of struck
    /// pages, a page it has no number of (12A), or one whose text differs from its page of
    /// that number.
    fn page_changed(&self, page: &klappe_script::Page, revision: Option<&Revision>) -> bool {
        let Some(revision) = revision else {
            return false;
        };

        !page.omitted.is_empty()
            || !revision.old_pages.contains(&page.label)
            || revision.changed.contains(&page.label)
    }

    /// The printed rows that carry a mark of `revision`, in page order: what the PDF marks.
    pub(crate) fn marked_rows(&self, revision: &Revision) -> Vec<MarkedRow> {
        let mut rows = Vec::new();

        for (place, page) in self.pagination.pages.iter().enumerate() {
            for line in &page.lines {
                if self.revised(line, Some(revision)) == Revised::No {
                    continue;
                }
                let Some(at) = text_line(&self.located, line.element, line.offset) else {
                    continue;
                };

                rows.push(MarkedRow {
                    line: at,
                    place,
                    label: page.label.clone(),
                });
            }
        }

        rows
    }

    /// Whether the text line a printed row is from is new or changed. A repeated name and
    /// (MORE) are not in the text.
    fn revised(&self, line: &klappe_script::Line, revision: Option<&Revision>) -> Revised {
        let Some(revision) = revision.filter(|_| !line.added) else {
            return Revised::No;
        };
        let at = text_line(&self.located, line.element, line.offset);

        match at.is_some_and(|l| revision.marked.contains(&l)) {
            true => Revised::Marked(revision.mark),
            false => Revised::No,
        }
    }
}

/// The sections of a row in a face of their own.
fn script_runs(line: &klappe_script::Line) -> Vec<ScriptRun> {
    line.runs
        .iter()
        .map(|run| ScriptRun {
            start: run.start,
            end: run.end,
            face: face_of(line.kind, run.marks),
            underline: match run.marks.underline {
                true => Underline::Yes,
                false => Underline::No,
            },
        })
        .collect()
}

/// The highlighted speaker of a row: of the name (also the repeated one), parentheticals and
/// dialogue; `(MORE)` stays plain.
fn highlight_of(line: &klappe_script::Line, speech: &Speech) -> Option<usize> {
    let spoken = matches!(
        line.kind,
        PageKind::Character | PageKind::Parenthetical | PageKind::Dialogue | PageKind::Lyrics
    );

    speech.get(&line.element).copied().filter(|_| spoken)
}

/// A printed row with a revision mark.
pub(crate) struct MarkedRow {
    /// The text line (from 0) the row is from.
    pub(crate) line: usize,
    /// The place of its page among the pages, struck ones counted.
    pub(crate) place: usize,
    /// What the page is called: `3`, `3A`.
    pub(crate) label: String,
}

/// The face of text with `marks` in a line of `kind`; a scene heading is bold throughout.
fn face_of(kind: PageKind, marks: Marks) -> Face {
    let bold = kind == PageKind::Heading || marks.bold;

    match (bold, marks.italic) {
        (false, false) => Face::Regular,
        (true, false) => Face::Bold,
        (false, true) => Face::Italic,
        (true, true) => Face::BoldItalic,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_follow_the_project_language_else_the_surface() {
        let setup = |language, words| ScriptSetup {
            language,
            words,
            ..ScriptSetup::default()
        };
        let local = ScriptWords::Local;

        for (language, fallback, german) in [
            (Some(ScriptLanguage::De), Language::English, true),
            (Some(ScriptLanguage::En), Language::German, false),
            (None, Language::German, true),
            (None, Language::English, false),
        ] {
            let want = if german {
                Words::GERMAN
            } else {
                Words::ENGLISH
            };
            assert_eq!(words(&setup(language, local), fallback), want);
        }
        let international = setup(Some(ScriptLanguage::De), ScriptWords::International);
        assert_eq!(words(&international, Language::German), Words::ENGLISH);
    }

    #[test]
    fn a_line_of_a_lyrics_block_is_found_like_one_of_an_action() {
        let lyrics = Located {
            element: Element::Lyrics("a\nb\nc".into()),
            lines: vec![4, 5, 6],
        };

        assert_eq!(text_line(&[lyrics], 0, 2), Some(5));
    }
}
