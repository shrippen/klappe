//! Fountain screenplay parser and writer, and the layout of a screenplay on pages.
//!
//! `parse` turns Fountain text into a [`Script`]; `write` turns it back into text that
//! parses to the same elements. Parsing never fails: input that matches no other rule
//! becomes an [`Element::Action`].

mod align;
mod anchor;
mod assist;
mod autocorrect;
mod bare;
mod caps;
mod change;
mod compare;
mod conflict;
mod docx;
mod docx_body;
mod docx_notes;
mod emphasis;
mod fadein_read;
mod fadein_write;
mod fdx;
mod fdx_marks;
mod fdx_read;
mod fdx_write;
mod flow;
mod goto;
mod inline;
mod kinds;
mod lcs;
mod lint;
mod lint_fix;
mod numbering;
mod outline;
mod pages;
mod paragraphs;
mod parse;
mod quote;
mod search;
mod shown;
mod text;
mod title;
mod words;
mod write;
mod xml;

pub use align::{align, heading_print, scene_states, Alignment, Fingerprint, Outcome, SceneState};
pub use assist::{
    can_suggest, heading_like, heading_outdoor, heading_place, heading_setting, heading_time,
    is_built_in_word, line_slot, suggest, Context, Setting, Stage, Suggestions, Vocabulary,
};
pub use autocorrect::{autocorrect, Correction};
pub use bare::{Bare, Noted};
pub use caps::typed_caps;
pub use change::{edit_shown, replace_source, shown_ends, Change, Edited, ShownSpot, SourceSpot};
pub use compare::{compare, Comparison, Edit, LineChange, SceneDiff, ScenePlace, SceneStatus};
pub use conflict::conflict_line;
pub use docx::{write_docx, DocxNotes, DocxSetup};
pub use emphasis::{emphasis_at, toggle_mark, EmphasisAt, Mark};
pub use fadein_read::{read_fadein, read_osf, FadeInLoss};
pub use fadein_write::{write_fadein, FadeInWriteLoss};
pub use fdx::FdxLoss;
pub use fdx_read::read_fdx;
pub use fdx_write::write_fdx;
pub use flow::{
    cue_above, enter_step, force_line, tab_step, upper, EnterStep, Forced, Gap, Slot, TabStep,
};
pub use goto::{read_wish, Wish};
pub use inline::{inline_notes, inline_runs, plain_text, Marks, Run};
pub use kinds::{located_kinds, text_kinds, TextKind};
pub use lint::{check, check_with, Finding};
pub use lint_fix::{fix, fixable};
pub use numbering::{
    is_omitted, number_key, number_scenes, same_number, NumberMode, NumberRules, OMITTED_DE,
    OMITTED_EN,
};
pub use outline::{
    move_entry, outline, outline_of, sections_around, visible, Entry, EntryKind, Moved, Way,
};
pub use pages::{
    carry, compare_labels, length_text, lines_text, page_label_after, page_starts, paginate,
    paginate_locked, Align, ContdAfterAction, Line, Margin, Page, PageKind, PageOptions, PageSize,
    Pagination, SceneLength, Words, TEXT_COLUMNS,
};
pub use parse::{
    boneyard_count, boneyard_lines, number_token, numbered_head, parse, parse_located,
    split_number, title_page_lines, FORCE_CHARACTER, NUMBER_MARK,
};
pub use quote::{find_quote, find_quotes, quote_at, Found, LineKind, Quote};
pub use search::{find_all, replace_hits, Case, Hit, Over, Query, Splice};
pub use shown::{
    edit_line, marks_around, shown_lines, splice_lines, Hidden, Hide, LineEdit, Shape, ShownLine,
    ShownNote,
};
pub use text::{normal, unify_newlines};
pub use title::{set_title_fields, title_fields, TITLE_KEYS};
pub use words::{keep_words, use_words, KeptWords};
pub use write::write;
pub use xml::XmlError;

/// One block of a screenplay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Element {
    /// `INT. SÄNGERSAAL – TAG #12#`; `text` has the number cut off.
    SceneHeading {
        text: Noted,
        number: Option<String>,
    },
    /// Lines of description; several lines are joined with `\n`.
    Action(String),
    /// Cue of a dialogue: `ELISABETH (V.O.)`, trailing `^` marks the second voice of a
    /// dual dialogue.
    Character {
        name: Noted,
        extension: Option<Noted>,
        dual: bool,
    },
    /// Text between the parentheses of `(ohne aufzusehen)`.
    Parenthetical(String),
    Dialogue(String),
    Transition(String),
    Centered(String),
    Section {
        depth: usize,
        text: String,
    },
    Synopsis(String),
    /// A `[[note]]` on a line of its own.
    Note(String),
    PageBreak,
    Lyrics(String),
}

/// An element and the lines of the text it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    pub element: Element,
    /// From 0, in text order: one per line the element takes, several for an action or
    /// dialogue of more than one line.
    pub lines: Vec<usize>,
}

/// A parsed screenplay.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Script {
    /// `Key: value` pairs in file order; multi-line values are joined with `\n`.
    pub title_page: Vec<(String, String)>,
    pub elements: Vec<Element>,
}

/// The elements of one scene: everything after its heading up to the next heading.
///
/// The position in `elements` is the index a `ScriptLink` refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneView<'a> {
    /// `None` for text before the first heading.
    pub heading: Option<&'a str>,
    pub number: Option<&'a str>,
    pub elements: &'a [Element],
}

/// A scene as a stretch of a located book: its heading and the elements after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneSpan {
    /// The place of the heading; `None` for text before the first heading.
    pub head: Option<usize>,
    /// The places of the elements after the heading, up to the next heading.
    pub body: std::ops::Range<usize>,
}

/// Splits a parsed book at its scene headings, the way `Script::scenes` does, and says where
/// each scene stands, so a caller can reach its text lines (`Located::lines`).
pub fn scene_spans(located: &[Located]) -> Vec<SceneSpan> {
    split(located.iter().map(|l| &l.element))
}

/// The scenes of `elements`: text before the first heading is a scene without heading, if
/// there is any.
fn split<'a>(elements: impl Iterator<Item = &'a Element>) -> Vec<SceneSpan> {
    let mut spans = Vec::new();
    let mut start = 0;
    let mut head: Option<usize> = None;
    let mut len = 0;

    for (i, el) in elements.enumerate() {
        len = i + 1;
        if !matches!(el, Element::SceneHeading { .. }) {
            continue;
        }

        // Close the scene before this heading.
        if head.is_some() || i > start {
            spans.push(SceneSpan {
                head,
                body: start..i,
            });
        }
        head = Some(i);
        start = i + 1;
    }

    if head.is_some() || start < len {
        spans.push(SceneSpan {
            head,
            body: start..len,
        });
    }

    spans
}

impl Script {
    /// Splits the script at its scene headings.
    ///
    /// Text before the first heading forms a scene without heading, if there is any.
    pub fn scenes(&self) -> Vec<SceneView<'_>> {
        split(self.elements.iter())
            .into_iter()
            .map(|span| view(&self.elements, span))
            .collect()
    }

    /// The scene with this number, e.g. `"12"` or `"12A"`.
    pub fn scene(&self, number: &str) -> Option<SceneView<'_>> {
        self.scenes()
            .into_iter()
            .find(|s| s.number.is_some_and(|n| same_number(n, number)))
    }
}

fn view(elements: &[Element], span: SceneSpan) -> SceneView<'_> {
    let head = span.head.map(|i| &elements[i]);
    let (heading, number) = match head {
        Some(Element::SceneHeading { text, number }) => (Some(&**text), number.as_deref()),
        _ => (None, None),
    };

    SceneView {
        heading,
        number,
        elements: &elements[span.body],
    }
}

#[cfg(test)]
mod autocorrect_tests;

#[cfg(test)]
mod docx_tests;

#[cfg(test)]
mod fadein_read_tests;

#[cfg(test)]
mod fadein_write_tests;

#[cfg(test)]
mod fdx_tests;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod outline_tests;

#[cfg(test)]
mod shown_tests;

#[cfg(test)]
mod change_tests;

#[cfg(test)]
mod emphasis_tests;

#[cfg(test)]
mod lint_tests;

#[cfg(test)]
mod words_tests;

#[cfg(test)]
mod lint_fix_tests;
