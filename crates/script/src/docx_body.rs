//! The paragraphs of the Word file: one of its style for each element, a table for a dual
//! dialogue, the title page as a section of its own, the notes as comments.

use crate::docx::{
    indent, page_setup, root, title_drop, val, DocxNotes, DocxSetup, ACTION, CENTERED, CHARACTER,
    COLUMN, DIALOGUE, EMPTY_HEADER_ID, HEADING, LYRICS, NORMAL, NUMBER_HEADER_ID, PARENTHETICAL,
    ROW, TEXT_WIDTH, TITLE, TITLE_LINE, TRANSITION,
};
use crate::inline::{plain_text, seen_chars};
use crate::paragraphs::{AUTHOR, CONTACT, CREDIT, DRAFT_DATE, SOURCE, TITLE as TITLE_KEY};
use crate::title::rank;
use crate::xml::{Kid, Node};
use crate::{Bare, Element, Noted, PageKind, Script, TEXT_COLUMNS};

/// Width of a column of a dual dialogue, and the blank columns between the two.
const DUAL_COLUMNS: usize = 29;
const DUAL_GAP: usize = 2;
/// Rows between the parts of the title page.
const TITLE_GAP: usize = 2;
/// Rows left free at the foot of the title page, so a wrapped line does not push it over.
const TITLE_SPARE: usize = 2;

/// The text of a comment.
pub(crate) struct Comment(pub String);

/// How the text of a paragraph is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    AsTyped,
    Upper,
    /// As typed in a style that sets capitals.
    Exact,
}

/// A paragraph being made: its properties apart, as they must come first.
struct Para {
    style: &'static str,
    /// Properties after the style, in the order of the schema.
    props: Vec<Node>,
    runs: Vec<Node>,
}

impl Para {
    fn new(style: &'static str) -> Self {
        Para {
            style,
            props: Vec::new(),
            runs: Vec::new(),
        }
    }

    fn node(self) -> Node {
        let mut props = Node::new("w:pPr").with_node(val("w:pStyle", self.style));
        props.kids.extend(self.props.into_iter().map(Kid::Node));
        let mut par = Node::new("w:p").with_node(props);
        par.kids.extend(self.runs.into_iter().map(Kid::Node));

        par
    }
}

struct Writer<'a> {
    setup: &'a DocxSetup<'a>,
    /// The notes of the book by the number that stands for each.
    notes: &'a [String],
    comments: Vec<Comment>,
    out: Vec<Node>,
    /// Comment marks waiting for a paragraph.
    pending: Vec<Node>,
    page_break: bool,
}

/// `document.xml` and the comments it refers to, by their ids.
pub(crate) fn body(script: &Script, notes: &[String], setup: &DocxSetup) -> (Node, Vec<Comment>) {
    let mut writer = Writer {
        setup,
        notes,
        comments: Vec::new(),
        out: Vec::new(),
        pending: Vec::new(),
        page_break: false,
    };
    let titled = writer.title_page(&script.title_page);
    writer.elements(&script.elements);
    let (mut content, comments) = writer.finish();

    let (size, margins) = page_setup(setup.paper);
    let mut section = Node::new("w:sectPr")
        .with_node(header_reference("default", NUMBER_HEADER_ID))
        .with_node(header_reference("first", EMPTY_HEADER_ID))
        .with_node(size)
        .with_node(margins);
    if titled {
        section = section.with_node(Node::new("w:pgNumType").with_attr("w:start", "1"));
    }
    content.push(section.with_node(Node::new("w:titlePg")));

    let mut body = Node::new("w:body");
    body.kids = content.into_iter().map(Kid::Node).collect();

    (root("w:document").with_node(body), comments)
}

fn header_reference(kind: &str, id: &str) -> Node {
    Node::new("w:headerReference")
        .with_attr("w:type", kind)
        .with_attr("r:id", id)
}

impl Writer<'_> {
    fn elements(&mut self, elements: &[Element]) {
        let mut i = 0;

        while i < elements.len() {
            if let Element::Character { dual: false, .. } = &elements[i] {
                let end = speech_end(elements, i);
                if let Some(Element::Character { dual: true, .. }) = elements.get(end) {
                    let last = speech_end(elements, end);
                    self.dual(&elements[i..end], &elements[end..last]);
                    i = last;
                    continue;
                }
            }
            self.element(&elements[i]);
            i += 1;
        }
    }

    fn element(&mut self, element: &Element) {
        match element {
            Element::SceneHeading { text, number } => self.heading(text.typed(), number.as_deref()),
            Element::Action(text) => self.text(ACTION, text, Case::AsTyped),
            Element::Character {
                name, extension, ..
            } => {
                let mut par = Para::new(CHARACTER);
                par.runs = self.cue(name, extension);
                self.push(par);
            }
            Element::Parenthetical(text) => {
                self.text(PARENTHETICAL, &format!("({text})"), Case::AsTyped)
            }
            Element::Dialogue(text) => self.text(DIALOGUE, text, Case::AsTyped),
            Element::Transition(text) => self.text(TRANSITION, text, Case::Upper),
            Element::Centered(text) => self.text(CENTERED, text, Case::AsTyped),
            Element::Lyrics(text) => self.text(LYRICS, text, Case::AsTyped),
            Element::Note(marks) => {
                let marks = self.runs(marks, Case::AsTyped);
                self.attach(marks);
            }
            Element::PageBreak => self.page_break = true,
            // Not on the page, as in the PDF.
            Element::Section { .. } | Element::Synopsis(_) => {}
        }
    }

    fn text(&mut self, style: &'static str, text: &str, case: Case) {
        let mut par = Para::new(style);
        par.runs = self.runs(text, case);
        self.push(par);
    }

    /// Adds the paragraph; one that holds no text only hands its comments on.
    fn push(&mut self, mut par: Para) {
        if !par.runs.iter().any(has_text) {
            self.attach(par.runs);
            return;
        }

        if std::mem::take(&mut self.page_break) && !self.out.is_empty() {
            par.props.insert(0, Node::new("w:pageBreakBefore"));
        }
        par.runs.splice(0..0, self.pending.drain(..));
        self.out.push(par.node());
    }

    /// Comment marks without text go to the paragraph before, else to the next one.
    fn attach(&mut self, marks: Vec<Node>) {
        match self.out.last_mut() {
            Some(last) if last.name == "w:p" => {
                last.kids.extend(marks.into_iter().map(Kid::Node));
            }
            _ => self.pending.extend(marks),
        }
    }

    /// The mark of the comment for the note `number`; none while notes are left out.
    fn comment(&mut self, number: &str) -> Vec<Node> {
        let note = number.parse::<usize>().ok().and_then(|n| self.notes.get(n));
        let Some(note) = note.filter(|_| self.setup.notes == DocxNotes::Comments) else {
            return Vec::new();
        };

        let id = self.comments.len().to_string();
        self.comments.push(Comment(note.clone()));
        let mark = Node::new("w:commentReference").with_attr("w:id", &id);

        vec![Node::new("w:r").with_node(mark)]
    }

    /// `ELISABETH (V.O.)`: the name in capitals, the extension as typed.
    fn cue(&mut self, name: &Noted, extension: &Option<Noted>) -> Vec<Node> {
        let mut runs = self.runs(name.typed(), Case::Upper);
        if let Some(extension) = extension {
            runs.extend(self.runs(&format!(" ({})", extension.typed()), Case::Exact));
        }

        runs
    }

    /// The runs of Fountain text: a break between its lines, a comment mark for each note. A
    /// line of notes only takes no line.
    fn runs(&mut self, text: &str, case: Case) -> Vec<Node> {
        self.read_runs(text.split('\n').map(Bare::of), case)
    }

    /// The runs of the lines as they are read.
    fn read_runs<'a>(&mut self, read: impl Iterator<Item = Bare<'a>>, case: Case) -> Vec<Node> {
        let mut out: Vec<Node> = Vec::new();
        let mut lines = 0;

        for bare in read {
            let runs = self.line_runs(&bare, case);
            if !bare.notes().is_empty() && !runs.iter().any(has_text) {
                out.extend(runs);
                continue;
            }
            if lines > 0 {
                out.push(Node::new("w:r").with_node(Node::new("w:br")));
            }
            lines += 1;
            out.extend(runs);
        }

        out
    }

    /// The runs of one line, each comment mark where its note stood.
    fn line_runs(&mut self, bare: &Bare, case: Case) -> Vec<Node> {
        let mut notes = bare.notes().into_iter().peekable();
        let mut runs = Vec::new();
        let mut part = String::new();
        let mut face = (false, false, false);
        let cased = |part: &str| match case {
            Case::Upper => part.to_uppercase(),
            Case::AsTyped | Case::Exact => part.to_owned(),
        };

        for seen in seen_chars(bare.text()) {
            let due = notes.peek().is_some_and(|(at, _)| *at <= seen.at);
            let now = (seen.marks.bold, seen.marks.italic, seen.marks.underline);
            if (due || now != face) && !part.is_empty() {
                runs.push(run(face, case, &cased(&part)));
                part.clear();
            }
            while let Some((_, note)) = notes.next_if(|(at, _)| *at <= seen.at) {
                runs.extend(self.comment(note));
            }
            face = now;
            part.push(seen.ch);
        }
        if !part.is_empty() {
            runs.push(run(face, case, &cased(&part)));
        }
        for (_, note) in notes {
            runs.extend(self.comment(note));
        }

        runs
    }

    /// The heading with its number left and right of the text area, held by tab stops.
    ///
    /// ```text
    /// 12  INT. HALL - DAY                                    12
    /// ◄──┤ hanging indent        right tab stop past the margin ┤
    /// ```
    fn heading(&mut self, text: &str, number: Option<&str>) {
        let mut par = Para::new(HEADING);
        par.runs = self.read_runs(std::iter::once(Bare::heading(text)), Case::Upper);

        if let Some(number) = number {
            // The number and one column between it and the text.
            let room = (number.chars().count() + 1) * COLUMN;
            let stop = Node::new("w:tab")
                .with_attr("w:val", "right")
                .with_attr("w:pos", &(TEXT_WIDTH + room).to_string());
            let hang = Node::new("w:ind")
                .with_attr("w:left", "0")
                .with_attr("w:right", &format!("-{room}"))
                .with_attr("w:hanging", &room.to_string());
            par.props = vec![Node::new("w:tabs").with_node(stop), hang];

            let tab = || Node::new("w:r").with_node(Node::new("w:tab"));
            par.runs.splice(0..0, [plain(number), tab()]);
            par.runs.extend([tab(), plain(number)]);
        }
        self.push(par);
    }

    /// Two voices side by side: a table of one row without borders.
    fn dual(&mut self, left: &[Element], right: &[Element]) {
        let widths = [(DUAL_COLUMNS + DUAL_GAP) * COLUMN, DUAL_COLUMNS * COLUMN];
        let cells = [self.cell(left, widths[0]), self.cell(right, widths[1])];

        // A table cannot start a page itself, and two in a row would become one.
        let broke = std::mem::take(&mut self.page_break);
        let after_table = self.out.last().is_some_and(|n| n.name == "w:tbl");
        if broke || after_table {
            let mut spacer = Para::new(NORMAL);
            if broke {
                spacer.props.push(Node::new("w:pageBreakBefore"));
            }
            self.out.push(spacer.node());
        }

        self.out.push(table(cells, widths));
    }

    fn cell(&mut self, elements: &[Element], width: usize) -> Node {
        // The left cell holds the gap too, which its right indent keeps free.
        let columns = width / COLUMN;
        let width = Node::new("w:tcW")
            .with_attr("w:w", &width.to_string())
            .with_attr("w:type", "dxa");
        let mut cell = Node::new("w:tc").with_node(Node::new("w:tcPr").with_node(width));

        for element in elements {
            let (kind, style, runs) = match element {
                Element::Character {
                    name, extension, ..
                } => (PageKind::Character, CHARACTER, self.cue(name, extension)),
                Element::Parenthetical(text) => {
                    let runs = self.runs(&format!("({text})"), Case::AsTyped);
                    (PageKind::Parenthetical, PARENTHETICAL, runs)
                }
                Element::Dialogue(text) => {
                    let runs = self.runs(text, Case::AsTyped);
                    (PageKind::Dialogue, DIALOGUE, runs)
                }
                Element::Note(marks) => {
                    let marks = self.runs(marks, Case::AsTyped);
                    self.pending.extend(marks);
                    continue;
                }
                _ => continue,
            };
            let margin = kind.dual_margin();
            let mut par = Para::new(style);
            par.props = vec![indent(margin.x, columns - margin.x - margin.width)];
            par.runs = runs;
            par.runs.splice(0..0, self.pending.drain(..));
            cell = cell.with_node(par.node());
        }

        cell
    }

    /// The title page from its keys, as the PDF sets it: title to source centred a third down,
    /// contact bottom left, draft date bottom right. A section of its own without page number.
    /// Returns whether there is one.
    fn title_page(&mut self, pairs: &[(String, String)]) -> bool {
        let field = |key: &str| -> Vec<String> {
            let value = pairs.iter().find(|(k, _)| rank(k) == rank(key));
            let lines = value.map(|(_, v)| v.as_str()).unwrap_or_default();

            lines
                .lines()
                // A line of notes only is none.
                .filter(|l| !plain_text(l).is_empty())
                .map(str::to_owned)
                .collect()
        };

        let mut pars = Vec::new();
        let drop = title_drop(self.setup.paper);
        let mut rows = drop / ROW;
        for key in [TITLE_KEY, CREDIT, AUTHOR, SOURCE] {
            let lines = field(key);
            if lines.is_empty() {
                continue;
            }
            let (style, case) = match key == TITLE_KEY {
                true => (TITLE, Case::Upper),
                false => (TITLE_LINE, Case::AsTyped),
            };
            let above = match pars.is_empty() {
                true => drop,
                false => TITLE_GAP * ROW,
            };
            rows += lines.len() + if pars.is_empty() { 0 } else { TITLE_GAP };
            let mut par = Para::new(style);
            par.props = vec![space_above(above)];
            par.runs = self.title_runs(&lines, case);
            pars.push(par);
        }

        let (contact, date) = (field(CONTACT), field(DRAFT_DATE));
        if !contact.is_empty() || !date.is_empty() {
            pars.push(self.foot(&contact, &date, rows));
        }

        let Some(last) = pars.last_mut() else {
            return false;
        };
        let (size, margins) = page_setup(self.setup.paper);
        last.props
            .push(Node::new("w:sectPr").with_node(size).with_node(margins));
        self.out.extend(pars.into_iter().map(Para::node));

        true
    }

    /// Contact at the left, the draft date right of its last line, pushed to the foot of the
    /// page below the `used` rows.
    fn foot(&mut self, contact: &[String], date: &[String], used: usize) -> Para {
        let lines = contact.len().max(1);
        let free = self.setup.paper.body_lines();
        let above = free.saturating_sub(used + lines + TITLE_SPARE) * ROW;
        let stop = Node::new("w:tab")
            .with_attr("w:val", "right")
            .with_attr("w:pos", &(TEXT_COLUMNS * COLUMN).to_string());

        let mut par = Para::new(NORMAL);
        par.props = vec![Node::new("w:tabs").with_node(stop), space_above(above)];
        par.runs = self.title_runs(contact, Case::AsTyped);
        if !date.is_empty() {
            par.runs
                .push(Node::new("w:r").with_node(Node::new("w:tab")));
            par.runs
                .extend(self.title_runs(&[date.join(" ")], Case::AsTyped));
        }

        par
    }

    /// The lines of a title field; notes there are not in the file at all.
    fn title_runs(&mut self, lines: &[String], case: Case) -> Vec<Node> {
        let comments = self.comments.len();
        let mut runs = self.runs(&lines.join("\n"), case);
        runs.retain(|r| r.child("w:commentReference").is_none());
        self.comments.truncate(comments);

        runs
    }

    fn finish(mut self) -> (Vec<Node>, Vec<Comment>) {
        // Notes that found no paragraph, and a table may not end the text.
        let ends_in_table = self.out.last().is_some_and(|n| n.name == "w:tbl");
        if ends_in_table || !self.pending.is_empty() {
            let mut par = Para::new(NORMAL);
            par.runs = std::mem::take(&mut self.pending);
            self.out.push(par.node());
        }

        (self.out, self.comments)
    }
}

fn space_above(twips: usize) -> Node {
    Node::new("w:spacing").with_attr("w:before", &twips.to_string())
}

/// The index after the cue at `start` and what it says. Notes, sections and synopses in
/// between are not on the page, so they end no speech.
fn speech_end(elements: &[Element], start: usize) -> usize {
    let rest = elements[start + 1..].iter().take_while(|el| {
        matches!(
            el,
            Element::Parenthetical(_)
                | Element::Dialogue(_)
                | Element::Note(_)
                | Element::Section { .. }
                | Element::Synopsis(_)
        )
    });

    start + 1 + rest.count()
}

/// Whether the run shows something: not only a comment mark or a line break.
fn has_text(run: &Node) -> bool {
    run.child("w:t").is_some()
}

fn plain(text: &str) -> Node {
    run((false, false, false), Case::AsTyped, text)
}

/// A run of one face (bold, italic, underline); tabs in the text become tab elements.
fn run((bold, italic, underline): (bool, bool, bool), case: Case, text: &str) -> Node {
    let mut face = Node::new("w:rPr");
    if bold {
        face = face.with_node(Node::new("w:b"));
    }
    if italic {
        face = face.with_node(Node::new("w:i"));
    }
    if case == Case::Exact {
        face = face.with_node(val("w:caps", "0"));
    }
    if underline {
        face = face.with_node(val("w:u", "single"));
    }
    let mut out = Node::new("w:r");
    if !face.kids.is_empty() {
        out = out.with_node(face);
    }

    for (n, piece) in text.split('\t').enumerate() {
        if n > 0 {
            out = out.with_node(Node::new("w:tab"));
        }
        let text = Node::new("w:t")
            .with_attr("xml:space", "preserve")
            .with_text(piece);
        out = out.with_node(text);
    }

    out
}

/// One row, two cells, no borders and no padding.
fn table(cells: [Node; 2], widths: [usize; 2]) -> Node {
    let length = |name: &str, twips: usize| {
        Node::new(name)
            .with_attr("w:w", &twips.to_string())
            .with_attr("w:type", "dxa")
    };
    let mut borders = Node::new("w:tblBorders");
    for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
        borders = borders.with_node(val(&format!("w:{side}"), "nil"));
    }
    let padding = Node::new("w:tblCellMar")
        .with_node(length("w:left", 0))
        .with_node(length("w:right", 0));
    let props = Node::new("w:tblPr")
        .with_node(length("w:tblW", widths.iter().sum()))
        .with_node(borders)
        .with_node(Node::new("w:tblLayout").with_attr("w:type", "fixed"))
        .with_node(padding);
    let mut grid = Node::new("w:tblGrid");
    for width in widths {
        grid = grid.with_node(Node::new("w:gridCol").with_attr("w:w", &width.to_string()));
    }
    let mut row =
        Node::new("w:tr").with_node(Node::new("w:trPr").with_node(Node::new("w:cantSplit")));
    row.kids.extend(cells.into_iter().map(Kid::Node));

    Node::new("w:tbl")
        .with_node(props)
        .with_node(grid)
        .with_node(row)
}
