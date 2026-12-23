//! A screenplay as a Word file (`.docx`, K-13): the parts of the package as XML, which the
//! caller zips. Written only; Word and LibreOffice edit it and break its pages themselves.
//!
//! ```text
//! text ─► docx_notes (notes aside) ─► parse ─► docx_body (paragraphs, tables, comments)
//!                                          └─► here: styles, headers, sections, package
//! ```
//!
//! Lengths are twips (1/20 point): a column of the page layout is 144, a row 240.

use crate::docx_body::{body, Comment};
use crate::docx_notes::set_aside;
use crate::parse::parse;
use crate::xml::Node;
use crate::{Align, PageKind, PageSize, TEXT_COLUMNS};

/// One column of the page layout (1/10 inch).
pub(crate) const COLUMN: usize = 144;
/// One row of the page layout (1/6 inch).
pub(crate) const ROW: usize = 240;
/// The text area.
pub(crate) const TEXT_WIDTH: usize = TEXT_COLUMNS * COLUMN;
/// 1.5 inches, as in the PDF.
const MARGIN_LEFT: usize = 2160;
const MARGIN_TOP: usize = 1440;
const MARGIN_BOTTOM: usize = 1200;
/// Where the page number stands, from the top edge.
const HEADER_AT: usize = 720;
/// Half points: 12 pt.
const FONT_SIZE: &str = "24";
const FONT: &str = "Courier New";
/// 240ths of the font's own line (1.133 em in Courier New): 212 gives 12 pt.
const LINE: &str = "212";
const AUTHOR: &str = "Klappe";

pub(crate) const HEADING: &str = "Heading1";
pub(crate) const ACTION: &str = "Action";
pub(crate) const CHARACTER: &str = "Character";
pub(crate) const PARENTHETICAL: &str = "Parenthetical";
pub(crate) const DIALOGUE: &str = "Dialogue";
pub(crate) const TRANSITION: &str = "Transition";
pub(crate) const CENTERED: &str = "Centered";
pub(crate) const LYRICS: &str = "Lyrics";
pub(crate) const SECTION: &str = "Section";
pub(crate) const TITLE: &str = "Title";
pub(crate) const TITLE_LINE: &str = "TitleLine";
pub(crate) const NORMAL: &str = "Normal";
const HEADER: &str = "Header";
const COMMENT: &str = "CommentText";

const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const MAIN_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE_RELS_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const TYPES_NS: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const WORD_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
pub(crate) const NUMBER_HEADER_ID: &str = "rId2";
pub(crate) const EMPTY_HEADER_ID: &str = "rId3";

/// What becomes of the notes `[[…]]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DocxNotes {
    #[default]
    Left,
    /// Word comments where the notes stand.
    Comments,
}

#[derive(Debug, Clone, Copy)]
pub struct DocxSetup<'a> {
    pub paper: PageSize,
    /// The number of each scene heading in book order, printed at both sides; empty for none.
    pub numbers: &'a [String],
    pub notes: DocxNotes,
}

/// The files of the package, by their path in it.
pub fn write_docx(text: &str, setup: &DocxSetup) -> Vec<(&'static str, String)> {
    let (text, notes) = set_aside(text);
    let script = parse(&text);
    let (document, comments) = body(&script, &notes, setup);
    let commented = !comments.is_empty();

    let mut parts = vec![
        ("[Content_Types].xml", file(content_types(commented))),
        ("_rels/.rels", file(package_rels())),
        ("word/document.xml", file(document)),
        (
            "word/_rels/document.xml.rels",
            file(document_rels(commented)),
        ),
        ("word/styles.xml", file(styles())),
        ("word/header1.xml", file(header(number_paragraph()))),
        ("word/header2.xml", file(header(Node::new("w:p")))),
    ];
    if commented {
        parts.push(("word/comments.xml", file(comments_part(&comments))));
    }

    parts
}

fn file(root: Node) -> String {
    let mut out = String::from(DECLARATION);
    root.write(&mut out, 0);

    out
}

/// `<w:name w:val="value"/>`, the shape of most properties.
pub(crate) fn val(name: &str, value: &str) -> Node {
    Node::new(name).with_attr("w:val", value)
}

/// A root of the main namespace, which also knows the relationships'.
pub(crate) fn root(name: &str) -> Node {
    Node::new(name)
        .with_attr("xmlns:w", MAIN_NS)
        .with_attr("xmlns:r", REL_NS)
}

/// Paper, margins and headers of a section.
pub(crate) fn page_setup(paper: PageSize) -> (Node, Node) {
    let (width, height) = paper_size(paper);
    let right = width - MARGIN_LEFT - TEXT_WIDTH;
    let size = Node::new("w:pgSz")
        .with_attr("w:w", &width.to_string())
        .with_attr("w:h", &height.to_string());
    let mut margins = Node::new("w:pgMar");
    for (side, length) in [
        ("w:top", MARGIN_TOP),
        ("w:right", right),
        ("w:bottom", MARGIN_BOTTOM),
        ("w:left", MARGIN_LEFT),
        ("w:header", HEADER_AT),
        ("w:footer", HEADER_AT),
        ("w:gutter", 0),
    ] {
        margins = margins.with_attr(side, &length.to_string());
    }

    (size, margins)
}

/// Width and height of the paper.
fn paper_size(paper: PageSize) -> (usize, usize) {
    match paper {
        PageSize::A4 => (11906, 16838),
        PageSize::Letter => (12240, 15840),
    }
}

/// The twips from the top margin to a third of the paper, where the title stands.
pub(crate) fn title_drop(paper: PageSize) -> usize {
    let rows = (paper_size(paper).1 / 3).saturating_sub(MARGIN_TOP) / ROW;

    rows * ROW
}

fn content_types(commented: bool) -> Node {
    let default = |extension: &str, kind: &str| {
        Node::new("Default")
            .with_attr("Extension", extension)
            .with_attr("ContentType", kind)
    };
    let part = |name: &str, kind: &str| {
        Node::new("Override")
            .with_attr("PartName", name)
            .with_attr("ContentType", &format!("{WORD_TYPE}.{kind}+xml"))
    };
    let mut types = Node::new("Types")
        .with_attr("xmlns", TYPES_NS)
        .with_node(default(
            "rels",
            "application/vnd.openxmlformats-package.relationships+xml",
        ))
        .with_node(default("xml", "application/xml"))
        .with_node(part("/word/document.xml", "document.main"))
        .with_node(part("/word/styles.xml", "styles"))
        .with_node(part("/word/header1.xml", "header"))
        .with_node(part("/word/header2.xml", "header"));
    if commented {
        types = types.with_node(part("/word/comments.xml", "comments"));
    }

    types
}

fn relationship(id: &str, kind: &str, target: &str) -> Node {
    Node::new("Relationship")
        .with_attr("Id", id)
        .with_attr("Type", &format!("{REL_NS}/{kind}"))
        .with_attr("Target", target)
}

fn package_rels() -> Node {
    Node::new("Relationships")
        .with_attr("xmlns", PACKAGE_RELS_NS)
        .with_node(relationship("rId1", "officeDocument", "word/document.xml"))
}

fn document_rels(commented: bool) -> Node {
    let mut rels = Node::new("Relationships")
        .with_attr("xmlns", PACKAGE_RELS_NS)
        .with_node(relationship("rId1", "styles", "styles.xml"))
        .with_node(relationship(NUMBER_HEADER_ID, "header", "header1.xml"))
        .with_node(relationship(EMPTY_HEADER_ID, "header", "header2.xml"));
    if commented {
        rels = rels.with_node(relationship("rId4", "comments", "comments.xml"));
    }

    rels
}

fn header(paragraph: Node) -> Node {
    root("w:hdr").with_node(paragraph)
}

/// `2.` at the top right, the number as a field.
fn number_paragraph() -> Node {
    let field = Node::new("w:fldSimple")
        .with_attr("w:instr", " PAGE ")
        .with_node(Node::new("w:r").with_node(Node::new("w:t").with_text("2")));

    Node::new("w:p")
        .with_node(Node::new("w:pPr").with_node(val("w:pStyle", HEADER)))
        .with_node(field)
        .with_node(Node::new("w:r").with_node(Node::new("w:t").with_text(".")))
}

fn comments_part(comments: &[Comment]) -> Node {
    let mut part = root("w:comments");

    for (id, comment) in comments.iter().enumerate() {
        let mut node = Node::new("w:comment")
            .with_attr("w:id", &id.to_string())
            .with_attr("w:author", AUTHOR)
            .with_attr("w:initials", &AUTHOR[..1]);
        for line in comment.0.split('\n') {
            let text = Node::new("w:t")
                .with_attr("xml:space", "preserve")
                .with_text(line);
            node = node.with_node(
                Node::new("w:p")
                    .with_node(Node::new("w:pPr").with_node(val("w:pStyle", COMMENT)))
                    .with_node(Node::new("w:r").with_node(text)),
            );
        }
        part = part.with_node(node);
    }

    part
}

/// What sets a paragraph style apart from the plain Courier of `Normal`.
#[derive(Default)]
struct Style {
    id: &'static str,
    name: &'static str,
    next: Option<&'static str>,
    /// Rows left empty above.
    above: usize,
    /// Columns from the left and right edges of the text area.
    left: usize,
    right: usize,
    align: Option<&'static str>,
    keep_next: bool,
    bold: bool,
    caps: bool,
    outline: bool,
    /// No space between two paragraphs of this style.
    joined: bool,
}

/// The style of a kind of line, set where the page layout sets the kind.
fn placed(id: &'static str, kind: PageKind) -> Style {
    let margin = kind.margin();
    let align = match margin.align {
        Align::Left => None,
        Align::Right => Some("right"),
        Align::Center => Some("center"),
    };

    Style {
        id,
        name: id,
        left: margin.x,
        right: TEXT_COLUMNS - margin.x - margin.width,
        align,
        ..Style::default()
    }
}

fn style_list() -> Vec<Style> {
    vec![
        Style {
            name: "heading 1",
            next: Some(ACTION),
            above: 2,
            keep_next: true,
            bold: true,
            caps: true,
            outline: true,
            ..placed(HEADING, PageKind::Heading)
        },
        Style {
            above: 1,
            ..placed(ACTION, PageKind::Action)
        },
        Style {
            next: Some(DIALOGUE),
            above: 1,
            keep_next: true,
            caps: true,
            ..placed(CHARACTER, PageKind::Character)
        },
        Style {
            next: Some(DIALOGUE),
            keep_next: true,
            ..placed(PARENTHETICAL, PageKind::Parenthetical)
        },
        Style {
            next: Some(ACTION),
            ..placed(DIALOGUE, PageKind::Dialogue)
        },
        Style {
            next: Some(HEADING),
            above: 1,
            caps: true,
            ..placed(TRANSITION, PageKind::Transition)
        },
        Style {
            above: 1,
            ..placed(CENTERED, PageKind::Centered)
        },
        Style {
            above: 1,
            joined: true,
            ..placed(LYRICS, PageKind::Lyrics)
        },
        Style {
            id: SECTION,
            name: SECTION,
            next: Some(ACTION),
            above: 2,
            keep_next: true,
            bold: true,
            outline: true,
            ..Style::default()
        },
        Style {
            id: TITLE,
            name: TITLE,
            align: Some("center"),
            bold: true,
            caps: true,
            ..Style::default()
        },
        Style {
            id: TITLE_LINE,
            name: "Title line",
            align: Some("center"),
            ..Style::default()
        },
        Style {
            id: HEADER,
            name: "header",
            align: Some("right"),
            ..Style::default()
        },
        Style {
            id: COMMENT,
            name: "annotation text",
            ..Style::default()
        },
    ]
}

fn styles() -> Node {
    let fonts = Node::new("w:rFonts")
        .with_attr("w:ascii", FONT)
        .with_attr("w:hAnsi", FONT)
        .with_attr("w:eastAsia", FONT)
        .with_attr("w:cs", FONT);
    let run = Node::new("w:rPr")
        .with_node(fonts)
        .with_node(val("w:sz", FONT_SIZE))
        .with_node(val("w:szCs", FONT_SIZE));
    // Six lines to the inch, as on the PDF. Proportional, as LibreOffice cuts the underline
    // off a line of exact height.
    let spacing = Node::new("w:spacing")
        .with_attr("w:after", "0")
        .with_attr("w:line", LINE)
        .with_attr("w:lineRule", "auto");
    let defaults = Node::new("w:docDefaults")
        .with_node(Node::new("w:rPrDefault").with_node(run))
        .with_node(Node::new("w:pPrDefault").with_node(Node::new("w:pPr").with_node(spacing)));
    let normal = paragraph_style(NORMAL, NORMAL).with_attr("w:default", "1");
    let mut out = root("w:styles").with_node(defaults).with_node(normal);

    for style in style_list() {
        out = out.with_node(style_node(&style));
    }

    out
}

fn paragraph_style(id: &str, name: &str) -> Node {
    Node::new("w:style")
        .with_attr("w:type", "paragraph")
        .with_attr("w:styleId", id)
        .with_node(val("w:name", name))
}

fn style_node(style: &Style) -> Node {
    let mut out = paragraph_style(style.id, style.name).with_node(val("w:basedOn", NORMAL));
    if let Some(next) = style.next {
        out = out.with_node(val("w:next", next));
    }
    out = out.with_node(Node::new("w:qFormat"));

    let mut paragraph = Node::new("w:pPr");
    if style.keep_next {
        paragraph = paragraph.with_node(Node::new("w:keepNext"));
    }
    if style.above > 0 {
        let above = (style.above * ROW).to_string();
        paragraph = paragraph.with_node(Node::new("w:spacing").with_attr("w:before", &above));
    }
    if style.left > 0 || style.right > 0 {
        paragraph = paragraph.with_node(indent(style.left, style.right));
    }
    if style.joined {
        paragraph = paragraph.with_node(Node::new("w:contextualSpacing"));
    }
    if let Some(align) = style.align {
        paragraph = paragraph.with_node(val("w:jc", align));
    }
    if style.outline {
        paragraph = paragraph.with_node(val("w:outlineLvl", "0"));
    }

    let mut run = Node::new("w:rPr");
    if style.bold {
        run = run.with_node(Node::new("w:b"));
    }
    if style.caps {
        run = run.with_node(Node::new("w:caps"));
    }

    out.with_node(paragraph).with_node(run)
}

/// Columns in from the left and right edges of the text area (or a table cell).
pub(crate) fn indent(left: usize, right: usize) -> Node {
    Node::new("w:ind")
        .with_attr("w:left", &(left * COLUMN).to_string())
        .with_attr("w:right", &(right * COLUMN).to_string())
}
