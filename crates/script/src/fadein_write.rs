//! A [`Script`] to Fade In (`document.xml` of a `.fadein` file, Open Screenplay Format, version 50 as Fade In 5 writes it).
//!
//! ```text
//! <document type="Open Screenplay Format document" version="50">
//!   <info/> <settings/> <styles>…</styles>
//!   <paragraphs><para synopsis=… number=…><style basestyle=…/><text bold="1">…</text></para>…
//!   <titlepage>…</titlepage>  <lists><characters/></lists>
//! ```
//!
//! Written so that `read_fadein` gives the book back (`fadein_read.rs` is the other half).

use crate::fadein_read::{MARK_AUTHOR, MARK_CONTACT, MARK_COPYRIGHT, MARK_DRAFT, MARK_TITLE};
use crate::fdx::Style;
use crate::fdx_write::{note_runs, text_without_notes};
use crate::inline::plain_text;
use crate::title::rank;
use crate::xml::{Kid, Node};
use crate::{Element, PageSize, Script};

const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
const FORMAT: &str = "Open Screenplay Format document";
const VERSION: &str = "50";

const PARA: &str = "para";
const RUN: &str = "text";
const STYLE_NODE: &str = "style";
const BASE_STYLE: &str = "basestyle";
const SYNOPSIS: &str = "synopsis";
const NOTE: &str = "note";
const NUMBER: &str = "number";
const ALIGN: &str = "align";
const CENTER: &str = "center";
const RIGHT: &str = "right";
const LEFT: &str = "left";
const ON: &str = "1";

const SCENE_HEADING: &str = "Scene Heading";
const ACTION: &str = "Action";
const CHARACTER: &str = "Character";
const PARENTHETICAL: &str = "Parenthetical";
const DIALOGUE: &str = "Dialogue";
const TRANSITION: &str = "Transition";
const NORMAL: &str = "Normal Text";
const CHARACTER_LEFT: &str = "Character - Left";
const DIALOGUE_LEFT: &str = "Dialogue - Left";
const PARENTHETICAL_LEFT: &str = "Parenthetical - Left";
const CHARACTER_RIGHT: &str = "Character - Right";
const DIALOGUE_RIGHT: &str = "Dialogue - Right";
const PARENTHETICAL_RIGHT: &str = "Parenthetical - Right";

/// The keys of `TITLE_KEYS` the title page places on its own: the four centered ones, and the
/// draft date, which Fade In sets at the left below the copyright.
const TITLE_RANK: usize = 0;
const CREDIT_RANK: usize = 1;
const AUTHOR_RANK: usize = 2;
const SOURCE_RANK: usize = 3;
const DRAFT_DATE_RANK: usize = 4;

/// Width and height of the paper, in tenths of a millimetre as Fade In has them.
const A4_SIZE: (&str, &str) = ("2100", "2970");
const LETTER_SIZE: (&str, &str) = ("2159", "2794");

/// What else Fade In starts a screenplay with (6 lines to the inch, in tenths of a
/// millimetre).
const SETTINGS: [(&str, &str); 7] = [
    ("margin_top", "266"),
    ("margin_bottom", "228"),
    ("margin_left", "317"),
    ("margin_right", "317"),
    ("normal_linesperinch", "6.0"),
    ("element_spacing", "1.00"),
    ("scene_time_separator", " - "),
];

/// What the definition of "Scene Heading" says so that Fade In shows the numbers of the scenes,
/// as Fade In stores it.
const NUMBERING: [(&str, &str); 11] = [
    ("numbering", "true"),
    ("number_locked", "false"),
    ("use_base_numbering", "false"),
    ("autoomit", "false"),
    ("number_skip_io", "false"),
    ("number_mode", "1AB"),
    ("omitted_text", "OMITTED"),
    ("number_start", "1"),
    ("number_format", "#"),
    ("number_reset_after", "0"),
    ("number_position", "3"),
];

const FONT: [(&str, &str); 2] = [("font", "Courier Screenplay"), ("size", "12")];

/// A style Fade In shows: its name, its place among the built-in ones (none for the columns
/// of a dual dialogue), the style it rests on and what differs from it.
struct Def {
    name: &'static str,
    builtin: Option<&'static str>,
    base: Option<&'static str>,
    extra: &'static [(&'static str, &'static str)],
}

const DEFS: [Def; 13] = [
    Def {
        name: NORMAL,
        builtin: Some("0"),
        base: None,
        extra: &[],
    },
    Def {
        name: SCENE_HEADING,
        builtin: Some("1"),
        base: Some(NORMAL),
        extra: &[
            ("style_enter", ACTION),
            ("style_tab_after", ACTION),
            ("spacebefore", "2.0"),
            ("keepwithnext", "1"),
            ("allcaps", "1"),
        ],
    },
    Def {
        name: ACTION,
        builtin: Some("2"),
        base: Some(NORMAL),
        extra: &[("style_tab_before", CHARACTER), ("spacebefore", "1.0")],
    },
    Def {
        name: CHARACTER,
        builtin: Some("3"),
        base: Some(NORMAL),
        extra: &[
            ("style_enter", DIALOGUE),
            ("style_tab_before", ACTION),
            ("style_tab_after", PARENTHETICAL),
            ("spacebefore", "1.0"),
            ("keepwithnext", "1"),
            ("leftindent", "635"),
            ("allcaps", "1"),
        ],
    },
    Def {
        name: PARENTHETICAL,
        builtin: Some("4"),
        base: Some(NORMAL),
        extra: &[
            ("style_enter", DIALOGUE),
            ("keepwithnext", "1"),
            ("leftindent", "406"),
            ("rightindent", "552"),
        ],
    },
    Def {
        name: DIALOGUE,
        builtin: Some("5"),
        base: Some(NORMAL),
        extra: &[
            ("style_enter", ACTION),
            ("style_tab_before", PARENTHETICAL),
            ("leftindent", "254"),
            ("rightindent", "323"),
        ],
    },
    Def {
        name: TRANSITION,
        builtin: Some("6"),
        base: Some(NORMAL),
        extra: &[
            ("style_enter", SCENE_HEADING),
            ("spacebefore", "1.0"),
            ("align", RIGHT),
            ("allcaps", "1"),
        ],
    },
    Def {
        name: CHARACTER_LEFT,
        builtin: None,
        base: Some(CHARACTER),
        extra: &[("column", "1"), ("leftindent", "280"), ("allcaps", "1")],
    },
    Def {
        name: PARENTHETICAL_LEFT,
        builtin: None,
        base: Some(PARENTHETICAL),
        extra: &[
            ("column", "1"),
            ("leftindent", "190"),
            ("rightindent", "750"),
        ],
    },
    Def {
        name: DIALOGUE_LEFT,
        builtin: None,
        base: Some(DIALOGUE),
        extra: &[
            ("column", "1"),
            ("leftindent", "100"),
            ("rightindent", "750"),
        ],
    },
    Def {
        name: CHARACTER_RIGHT,
        builtin: None,
        base: Some(CHARACTER),
        extra: &[("column", "2"), ("leftindent", "1030"), ("allcaps", "1")],
    },
    Def {
        name: PARENTHETICAL_RIGHT,
        builtin: None,
        base: Some(PARENTHETICAL),
        extra: &[("column", "2"), ("leftindent", "940"), ("rightindent", "0")],
    },
    Def {
        name: DIALOGUE_RIGHT,
        builtin: None,
        base: Some(DIALOGUE),
        extra: &[("column", "2"), ("leftindent", "850"), ("rightindent", "0")],
    },
];

/// What the book has that Fade In has no place for, counted. Each one is left out of the file,
/// except the lyrics, which stand there as action.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FadeInWriteLoss {
    pub sections: usize,
    /// A note on a line of its own with no paragraph before it to stand at.
    pub notes: usize,
    /// Lyrics, written as action.
    pub lyrics: usize,
    /// `/* … */` comments; the parser cuts them, so the caller counts them in the text
    /// (`boneyard_count`) and sets this.
    pub boneyards: usize,
    pub page_breaks: usize,
    /// A synopsis with no paragraph before it to stand at, and one more at a paragraph that
    /// has one (the two become one).
    pub synopses: usize,
    /// Title page fields beyond the six of the form; they stand as lines of the contact.
    pub title_fields: usize,
    /// A second voice of a dual dialogue with no first voice before it.
    pub dual_voices: usize,
}

impl FadeInWriteLoss {
    pub fn is_empty(&self) -> bool {
        *self == FadeInWriteLoss::default()
    }
}

/// Writes the script as the XML of a Fade In file and says what it could not take. `uuid` and
/// `draft_uuid` name the document and its draft.
pub fn write_fadein(
    script: &Script,
    uuid: &str,
    draft_uuid: &str,
    paper: PageSize,
) -> (String, FadeInWriteLoss) {
    let mut loss = FadeInWriteLoss::default();
    let paragraphs = Writer {
        loss: &mut loss,
        out: Vec::new(),
    }
    .paragraphs(&script.elements);

    let info = Node::new("info")
        .with_attr("uuid", uuid)
        .with_attr("draft_uuid", draft_uuid)
        .with_attr("pagecount", "1");
    let mut root = Node::new("document")
        .with_attr("type", FORMAT)
        .with_attr("version", VERSION)
        .with_node(info)
        .with_node(settings(paper))
        .with_node(styles(numbering(&script.elements)))
        .with_node(paragraphs);
    if !script.title_page.is_empty() {
        root = root.with_node(title_page(&script.title_page, &mut loss));
    }
    root = root.with_node(lists(&script.elements));

    let mut out = String::from(DECLARATION);
    root.write(&mut out, 0);

    (out, loss)
}

fn settings(paper: PageSize) -> Node {
    let (width, height) = match paper {
        PageSize::A4 => A4_SIZE,
        PageSize::Letter => LETTER_SIZE,
    };
    let mut node = Node::new("settings")
        .with_attr("page_width", width)
        .with_attr("page_height", height);
    for (key, value) in SETTINGS {
        node = node.with_attr(key, value);
    }

    node
}

/// Whether the numbers of the scenes show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Numbering {
    Off,
    On,
}

/// `On` if a scene heading has a number.
fn numbering(elements: &[Element]) -> Numbering {
    let any = elements.iter().any(|el| {
        matches!(
            el,
            Element::SceneHeading {
                number: Some(_),
                ..
            }
        )
    });

    match any {
        true => Numbering::On,
        false => Numbering::Off,
    }
}

fn styles(numbering: Numbering) -> Node {
    let mut node = Node::new("styles");

    for def in &DEFS {
        let mut style = Node::new(STYLE_NODE).with_attr("name", def.name);
        if let Some(index) = def.builtin {
            style = style
                .with_attr("builtin", ON)
                .with_attr("builtin_index", index);
        }
        if let Some(base) = def.base {
            style = style.with_attr(BASE_STYLE, base);
        }
        for (key, value) in FONT.iter().chain(def.extra) {
            style = style.with_attr(key, value);
        }
        if numbering == Numbering::On && def.name == SCENE_HEADING {
            for (key, value) in NUMBERING {
                style = style.with_attr(key, value);
            }
        }
        node = node.with_node(style);
    }

    node
}

/// The distinct cue names, as Fade In keeps them in its list of characters.
fn lists(elements: &[Element]) -> Node {
    let mut names: Vec<&str> = Vec::new();
    for el in elements {
        let Element::Character { name, .. } = el else {
            continue;
        };
        if !names.contains(&name.as_str()) {
            names.push(name);
        }
    }

    let mut characters = Node::new("characters");
    for name in names {
        characters = characters.with_node(Node::new("character").with_text(name));
    }

    Node::new("lists").with_node(characters)
}

/// The column a speech block stands in.
#[derive(Clone, Copy)]
enum Voice {
    Single,
    /// The first voice of a dual dialogue.
    Left,
    Right,
}

impl Voice {
    /// The one of `[single, left, right]` for this voice.
    fn style(self, styles: [&'static str; 3]) -> &'static str {
        styles[self as usize]
    }
}

struct Writer<'a> {
    loss: &'a mut FadeInWriteLoss,
    out: Vec<Node>,
}

impl Writer<'_> {
    fn paragraphs(mut self, elements: &[Element]) -> Node {
        let mut i = 0;

        while i < elements.len() {
            // The voice before a second one is the left column of a dual dialogue.
            let Element::Character { dual: false, .. } = &elements[i] else {
                if matches!(elements[i], Element::Character { dual: true, .. }) {
                    self.loss.dual_voices += 1;
                }
                self.element(&elements[i], Voice::Single);
                i += 1;
                continue;
            };
            let end = block_end(elements, i);
            let dual = matches!(
                elements.get(end),
                Some(Element::Character { dual: true, .. })
            );
            let (first, second) = match dual {
                true => (Voice::Left, Voice::Right),
                false => (Voice::Single, Voice::Single),
            };
            for el in &elements[i..end] {
                self.element(el, first);
            }
            i = end;
            if !dual {
                continue;
            }

            // The right column: the cue that follows and its lines.
            let end = block_end(elements, i);
            for el in &elements[i..end] {
                self.element(el, second);
            }
            i = end;
        }

        Node {
            name: "paragraphs".to_owned(),
            attrs: Vec::new(),
            kids: self.out.into_iter().map(Kid::Node).collect(),
        }
    }

    fn element(&mut self, el: &Element, voice: Voice) {
        match el {
            Element::SceneHeading { text, number } => {
                let mut par = raw_para(SCENE_HEADING, text);
                if let Some(n) = number {
                    par.attrs.push((NUMBER.to_owned(), n.clone()));
                }
                self.out.push(par);
            }
            Element::Action(text) => self.styled(ACTION, text),
            Element::Character {
                name, extension, ..
            } => {
                let text = match extension {
                    Some(ext) => format!("{name} ({ext})"),
                    None => name.clone(),
                };
                let style = voice.style([CHARACTER, CHARACTER_LEFT, CHARACTER_RIGHT]);
                self.out.push(raw_para(style, &text));
            }
            Element::Parenthetical(text) => {
                let style = voice.style([PARENTHETICAL, PARENTHETICAL_LEFT, PARENTHETICAL_RIGHT]);
                self.styled(style, &format!("({text})"));
            }
            Element::Dialogue(text) => {
                let style = voice.style([DIALOGUE, DIALOGUE_LEFT, DIALOGUE_RIGHT]);
                // A paragraph for each line, as Fade In has them.
                text.split('\n').for_each(|line| self.styled(style, line));
            }
            Element::Transition(text) => self.out.push(raw_para(TRANSITION, text)),
            Element::Centered(text) => {
                let mut par = self.para(ACTION, text);
                if let Some(Kid::Node(style)) = par.kids.first_mut() {
                    style.attrs.push((ALIGN.to_owned(), CENTER.to_owned()));
                }
                self.out.push(par);
            }
            Element::Lyrics(text) => {
                self.loss.lyrics += 1;
                self.styled(ACTION, text);
            }
            Element::Synopsis(text) => self.synopsis(text),
            Element::Note(text) => self.note(text),
            Element::Section { .. } => self.loss.sections += 1,
            Element::PageBreak => self.loss.page_breaks += 1,
        }
    }

    fn styled(&mut self, style: &str, text: &str) {
        let par = self.para(style, text);
        self.out.push(par);
    }

    /// The synopsis stands at the paragraph before it, which is the scene heading as a rule;
    /// two in a row become one.
    fn synopsis(&mut self, text: &str) {
        let Some(par) = self.out.last_mut() else {
            self.loss.synopses += 1;
            return;
        };

        let joined = match par.attrs.iter_mut().find(|(k, _)| k == SYNOPSIS) {
            Some((_, old)) => {
                old.push(' ');
                old.push_str(text);
                self.loss.synopses += 1;
                return;
            }
            None => text.to_owned(),
        };
        par.attrs.push((SYNOPSIS.to_owned(), joined));
    }

    /// The note stands at the paragraph before it, after the notes it has; one with no
    /// paragraph before it is lost.
    fn note(&mut self, text: &str) {
        let Some(par) = self.out.last_mut() else {
            self.loss.notes += 1;
            return;
        };

        add_note(par, text);
    }

    /// A paragraph of the style `style` whose text is Fountain with emphasis; the notes in the
    /// text are the paragraph's `note`.
    fn para(&mut self, style: &str, text: &str) -> Node {
        let mut par = Node::new(PARA).with_node(Node::new(STYLE_NODE).with_attr(BASE_STYLE, style));
        let mut notes = Vec::new();
        for (style, piece) in note_runs(text, &mut notes) {
            par = par.with_node(run(style, &piece));
        }
        notes.iter().for_each(|text| add_note(&mut par, text));

        par
    }
}

/// Adds `text` to the `note` of the paragraph, a space after the notes it has.
fn add_note(par: &mut Node, text: &str) {
    match par.attrs.iter_mut().find(|(k, _)| k == NOTE) {
        Some((_, old)) => {
            old.push(' ');
            old.push_str(text);
        }
        None => par.attrs.push((NOTE.to_owned(), text.to_owned())),
    }
}

/// A paragraph whose text is no inline Fountain (heading, name, transition): one run, as is,
/// except the notes in it, which are the paragraph's `note`.
fn raw_para(style: &str, text: &str) -> Node {
    let mut notes = Vec::new();
    let text = text_without_notes(text, &mut notes);
    let mut par = Node::new(PARA)
        .with_node(Node::new(STYLE_NODE).with_attr(BASE_STYLE, style))
        .with_node(Node::new(RUN).with_text(&text));
    notes.iter().for_each(|note| add_note(&mut par, note));

    par
}

/// A text run; its emphasis stands as attributes.
fn run(style: Style, text: &str) -> Node {
    let mut node = Node::new(RUN);
    for (name, on) in [
        ("bold", style.bold),
        ("italic", style.italic),
        ("underline", style.underline),
    ] {
        if on {
            node = node.with_attr(name, ON);
        }
    }

    node.with_text(text)
}

/// The index after the cue at `start` and its parentheticals and dialogue.
fn block_end(elements: &[Element], start: usize) -> usize {
    let lines = elements[start + 1..]
        .iter()
        .take_while(|el| matches!(el, Element::Parenthetical(_) | Element::Dialogue(_)))
        .count();

    start + 1 + lines
}

/// A field of the title page as Fade In sets it.
struct Field<'a> {
    value: &'a str,
    align: &'static str,
    /// The `bookmark` of the field's first paragraph; credit and source have none.
    mark: Option<&'static str>,
    underline: bool,
}

/// Empty paragraphs above the title, after it, between two fields and before the block at the
/// left, as in a title page Fade In makes.
const TOP_GAP: usize = 16;
const TITLE_GAP: usize = 3;
const FIELD_GAP: usize = 1;
const FOOT_GAP: usize = 20;

/// The key Fade In knows a left field by, besides the draft date and the contact.
const COPYRIGHT: &str = "Copyright";

/// A title page laid out as Fade In lays it out: title, credit, author and source centered, the
/// copyright, draft and contact at the left, a line to a paragraph, the first of a field marked
/// with a `bookmark` (title, author, copyright, draft, contact; credit and source have none). The
/// reader tells the fields from the marks and what lies between them.
fn title_page(pairs: &[(String, String)], loss: &mut FadeInWriteLoss) -> Node {
    let mut centered: Vec<(usize, Field)> = Vec::new();
    let mut left: Vec<(usize, Field)> = Vec::new();

    for (key, value) in pairs {
        let field = |align, mark, underline| Field {
            value,
            align,
            mark,
            underline,
        };
        match (rank(key), key.trim().eq_ignore_ascii_case(COPYRIGHT)) {
            (Some(TITLE_RANK), _) => centered.push((0, field(CENTER, Some(MARK_TITLE), true))),
            (Some(CREDIT_RANK), _) => centered.push((1, field(CENTER, None, false))),
            (Some(AUTHOR_RANK), _) => centered.push((2, field(CENTER, Some(MARK_AUTHOR), false))),
            (Some(SOURCE_RANK), _) => centered.push((3, field(CENTER, None, false))),
            (_, true) => left.push((0, field(LEFT, Some(MARK_COPYRIGHT), false))),
            (Some(DRAFT_DATE_RANK), _) => left.push((1, field(LEFT, Some(MARK_DRAFT), false))),
            (Some(_), _) => left.push((2, field(LEFT, Some(MARK_CONTACT), false))),
            (None, _) => {
                loss.title_fields += 1;
                left.push((3, field(LEFT, None, false)));
            }
        }
    }
    centered.sort_by_key(|(rank, _)| *rank);
    left.sort_by_key(|(rank, _)| *rank);

    let mut page = Node::new("titlepage");
    page = empty_paras(page, TOP_GAP);
    for (n, (_, field)) in centered.iter().enumerate() {
        let gap = match n {
            0 => 0,
            _ if centered[n - 1].0 == 0 => TITLE_GAP,
            _ => FIELD_GAP,
        };
        page = field_paras(empty_paras(page, gap), field);
    }
    page = empty_paras(page, FOOT_GAP);
    for (n, (_, field)) in left.iter().enumerate() {
        let gap = if n > 0 { FIELD_GAP } else { 0 };
        page = field_paras(empty_paras(page, gap), field);
    }

    page
}

fn empty_paras(mut page: Node, count: usize) -> Node {
    for _ in 0..count {
        let style = Node::new(STYLE_NODE).with_attr(BASE_STYLE, NORMAL);
        page = page.with_node(Node::new(PARA).with_node(style).with_node(Node::new(RUN)));
    }

    page
}

/// The lines of the field, the first with the field's mark.
fn field_paras(mut page: Node, field: &Field) -> Node {
    for (n, line) in field
        .value
        .lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
    {
        let mut text = Node::new(RUN);
        if field.underline {
            text = text.with_attr("underline", ON);
        }
        let style = Node::new(STYLE_NODE)
            .with_attr(BASE_STYLE, NORMAL)
            .with_attr(ALIGN, field.align);
        let mut par = Node::new(PARA);
        if let (0, Some(mark)) = (n, field.mark) {
            par = par.with_attr("bookmark", mark);
        }
        par = par
            .with_node(style)
            .with_node(text.with_text(&plain_text(line)));
        page = page.with_node(par);
    }

    page
}
