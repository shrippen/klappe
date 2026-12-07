//! Fade In (`document.xml` of a `.fadein` file, Open Screenplay Format) to a [`Script`].
//!
//! ```text
//! <document>
//!   <titlepage><para><style align=…/><text>…</text></para>…</titlepage>
//!   <paragraphs><para synopsis=…><style basestyle="Scene Heading"/><text bold="1">…</text></para>…
//!   <lists>…</lists>                      (not read: Klappe derives them from the book)
//! ```
//!
//! Written from the public description of the format and from own files.

use crate::fdx::{centered_lines, Style, STYLE, TEXT};
use crate::fdx_marks::{marked_text, Reading};
use crate::flow::upper;
use crate::xml::{parse_xml, FdxError, Node};
use crate::{Element, Script};

const ROOT: &str = "document";
const TYPE: &str = "type";
/// What the root element of an Open Screenplay file says it is.
const OSF_TYPE: &str = "Open Screenplay Format document";
const PARAGRAPHS: &str = "paragraphs";
const TITLE_PAGE: &str = "titlepage";
const PARA: &str = "para";
const STYLE_NODE: &str = "style";
const RUN: &str = "text";

const BASE_STYLE: &str = "basestyle";
const SYNOPSIS: &str = "synopsis";
const NOTE: &str = "note";
const BOOKMARK: &str = "bookmark";
const NUMBER: &str = "number";
const ALIGN: &str = "align";
const FONT: &str = "font";
const ALL_CAPS: &str = "allcaps";
/// The styles `<styles>` defines, and the built-in ones Fade In shows in capitals.
const STYLES: &str = "styles";
const NAME: &str = "name";
/// Longest chain of own styles on one another that is followed.
const MAX_CHAIN: usize = 8;
const CAPS_BY_DEFAULT: [&str; 5] = [
    "Scene Heading",
    "Character",
    "Character - Left",
    "Character - Right",
    "Transition",
];
/// Attributes of a paragraph that Fountain has no place for.
/// (`edited_by` is authorship tracking, on nearly every paragraph: no loss.)
const PARA_MARKS: [&str; 2] = ["bookmark", "synopsis_color"];
const ON: [&str; 2] = ["1", "true"];

const CENTER: &str = "center";
const RIGHT: &str = "right";
/// Title page keys, in the order of the sheet: what the centered lines are called.
const CENTERED_KEYS: [&str; 4] = ["Title", "Credit", "Author", "Source"];
const DRAFT_DATE: &str = "Draft date";
const CONTACT: &str = "Contact";

/// The bookmarks Fade In puts on the fields of its title page; the writer sets the same.
pub(crate) const MARK_TITLE: &str = "Title";
pub(crate) const MARK_SUBTITLE: &str = "Subtitle";
pub(crate) const MARK_AUTHOR: &str = "Author";
pub(crate) const MARK_COPYRIGHT: &str = "Copyright";
pub(crate) const MARK_DRAFT: &str = "Draft";
pub(crate) const MARK_CONTACT: &str = "Contact";
/// Where lines go that no key can be told for.
const NOTES: &str = "Notes";

/// What did not pass from a Fade In file into the book, counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FadeInLoss {
    /// Text runs whose emphasis Fountain cannot say next to a neighbour's, so the run is plain.
    pub styles: usize,
    /// Bookmarks and synopsis colours, one each (`edited_by` is authorship tracking, not counted).
    pub marks: usize,
    /// Paragraphs with a style beyond its name (alignment, colours, indent) and runs with a
    /// font.
    pub layout: usize,
    /// Paragraphs of a style this reader does not know, and dialogue or parentheticals with no
    /// speaker in their scene; they became action.
    pub unknown: usize,
    /// Title page lines that no key could be told for; they stand under `Notes`.
    pub title_lines: usize,
}

/// The element kinds of a paragraph's base style.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading,
    Action,
    /// An action with `align="center"`: the centered line of Fountain.
    Centered,
    /// Next to another column of the dual dialogue (`- Left`, `- Right`).
    Side,
    Cue,
    CueLeft,
    Parenthetical,
    Dialogue,
    Transition,
    Unknown,
}

fn kind_of(base: &str) -> Kind {
    match base {
        "Scene Heading" => Kind::Heading,
        "Action" | "Normal Text" | "Shot" => Kind::Action,
        "Action - Left" | "Action - Right" => Kind::Side,
        "Character" | "Character - Right" => Kind::Cue,
        "Character - Left" => Kind::CueLeft,
        "Parenthetical" | "Parenthetical - Left" | "Parenthetical - Right" => Kind::Parenthetical,
        "Dialogue" | "Dialogue - Left" | "Dialogue - Right" => Kind::Dialogue,
        "Transition" => Kind::Transition,
        _ => Kind::Unknown,
    }
}

/// What reading has collected so far.
struct Out {
    elements: Vec<Element>,
    loss: FadeInLoss,
    /// The left voice of a dual dialogue has been read: the next cue is the right one.
    left_open: bool,
    /// The name of the last cue of the scene: who speaks on after an action.
    speaker: Option<String>,
    /// Synopses of the paragraphs of the speech block being read; they stand behind it.
    held: Vec<Element>,
    /// The `<styles>` element, for the capitals a definition asks for.
    styles: Option<Node>,
}

/// Reads the XML of a Fade In file. Unknown paragraph styles become action. The loss says what
/// Fountain could not keep.
pub fn read_fadein(xml: &str) -> Result<(Script, FadeInLoss), FdxError> {
    read_root(&parse_xml(xml)?)
}

/// `read_fadein` for a file that is only the XML (K-09, `.xml`): the root must say
/// `type="Open Screenplay Format document"`, since any other XML may be called `.xml`.
pub fn read_osf(xml: &str) -> Result<(Script, FadeInLoss), FdxError> {
    let root = parse_xml(xml)?;
    if root.name == ROOT && root.attr(TYPE) == Some(OSF_TYPE) {
        return read_root(&root);
    }

    Err(FdxError::new(&format!(
        "the root is <{}>, not <{ROOT} {TYPE}=\"{OSF_TYPE}\">",
        root.name
    )))
}

fn read_root(root: &Node) -> Result<(Script, FadeInLoss), FdxError> {
    if root.name != ROOT {
        return Err(FdxError::new(&format!(
            "the root element is <{}>, not <{ROOT}>",
            root.name
        )));
    }

    let mut out = Out {
        elements: Vec::new(),
        loss: FadeInLoss::default(),
        left_open: false,
        speaker: None,
        held: Vec::new(),
        styles: root.child(STYLES).cloned(),
    };
    if let Some(body) = root.child(PARAGRAPHS) {
        body.nodes()
            .filter(|n| n.name == PARA)
            .for_each(|par| read_para(par, &mut out));
    }

    flush(&mut out);
    let title_page = match root.child(TITLE_PAGE) {
        Some(page) => read_title(page, &mut out.loss),
        None => Vec::new(),
    };
    let script = Script {
        title_page,
        elements: out.elements,
    };

    Ok((script, out.loss))
}

fn read_para(par: &Node, out: &mut Out) {
    let style = par.child(STYLE_NODE);
    let base = style.and_then(|s| s.attr(BASE_STYLE)).unwrap_or_default();
    let names = chain(base, out.styles.as_ref());
    let kind = names
        .iter()
        .map(|n| kind_of(n))
        .find(|k| *k != Kind::Unknown)
        .unwrap_or(Kind::Unknown);
    let kind = centered(kind, style);

    let reading = match kind {
        Kind::Heading | Kind::Cue | Kind::CueLeft | Kind::Transition => Reading::Literal,
        _ => Reading::Inline,
    };
    let text = marked_text(&fdx_like(par, &mut out.loss), reading, &mut out.loss.styles);
    let text = text.trim();
    if text.is_empty() {
        // An empty paragraph adds nothing but may still carry the scene's synopsis.
        add_synopsis_and_note(par, out);
        return;
    }

    let text = match all_caps(&names, style, out.styles.as_ref()) {
        true => upper(text),
        false => text.to_owned(),
    };
    let text = text.as_str();

    count_marks(par, style, kind, out);
    if kind == Kind::Unknown {
        out.loss.unknown += 1;
    }

    let element = match kind {
        Kind::Heading => Element::SceneHeading {
            text: text.to_owned(),
            number: par
                .attr(NUMBER)
                .or_else(|| style.and_then(|s| s.attr(NUMBER)))
                .filter(|n| !n.is_empty())
                .map(str::to_owned),
        },
        Kind::Cue | Kind::CueLeft => cue(text, kind == Kind::Cue && out.left_open),
        Kind::Parenthetical => Element::Parenthetical(unwrap_parens(text)),
        Kind::Dialogue => Element::Dialogue(no_blank_lines(text)),
        Kind::Transition => Element::Transition(text.to_owned()),
        Kind::Centered => Element::Centered(text.to_owned()),
        Kind::Action | Kind::Side | Kind::Unknown => Element::Action(text.to_owned()),
    };

    // Only a cue opens or closes a dual dialogue; its other lines and an action beside it
    // (`Side`) leave it open, anything else ends it.
    match kind {
        Kind::CueLeft => out.left_open = true,
        Kind::Cue => out.left_open = false,
        Kind::Parenthetical | Kind::Dialogue | Kind::Side => {}
        _ => out.left_open = false,
    }
    place_lines(out, element);

    add_synopsis_and_note(par, out);
}

/// `place` for an element; a centered one of several lines is one element per line.
fn place_lines(out: &mut Out, element: Element) {
    match element {
        Element::Centered(text) => centered_lines(&text).for_each(|line| place(out, line)),
        _ => place(out, element),
    }
}

fn centered(kind: Kind, style: Option<&Node>) -> Kind {
    match style.and_then(|s| s.attr(ALIGN)) {
        Some(CENTER) if kind == Kind::Action => Kind::Centered,
        _ => kind,
    }
}

/// The paragraph's synopsis and note as elements behind it.
fn add_synopsis_and_note(par: &Node, out: &mut Out) {
    for (attr, make) in [
        (SYNOPSIS, Element::Synopsis as fn(String) -> Element),
        (NOTE, Element::Note),
    ] {
        let text = par.attr(attr).unwrap_or_default();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            continue;
        }

        // Inside a speech block a synopsis or note would cut the cue from its lines (Fountain
        // ends the block there): it waits for the block's end.
        let element = make(text);
        match out.elements.last() {
            Some(Element::Character { .. } | Element::Parenthetical(_) | Element::Dialogue(_)) => {
                out.held.push(element);
            }
            _ => out.elements.push(element),
        }
    }
}

/// Puts the held synopses, in order, behind the speech block that ends.
fn flush(out: &mut Out) {
    out.elements.append(&mut out.held);
}

/// Adds the element. A dialogue or parenthetical that no cue, parenthetical or dialogue
/// directly precedes is the last speaker going on after an action: the cue stands before it again
/// (Klappe prints the CONT'D itself). With no speaker in the scene it is action, and counted.
fn place(out: &mut Out, element: Element) {
    // The right voice of a dual dialogue belongs to the block of the left one.
    let goes_on = matches!(
        element,
        Element::Dialogue(_) | Element::Parenthetical(_) | Element::Character { dual: true, .. }
    );
    if !goes_on {
        flush(out);
    }

    match &element {
        Element::SceneHeading { .. } => out.speaker = None,
        Element::Character { name, .. } => out.speaker = Some(name.clone()),
        Element::Dialogue(_) | Element::Parenthetical(_) => return orphan(out, element),
        _ => {}
    }

    push(&mut out.elements, element);
}

/// `place` for a dialogue or parenthetical.
fn orphan(out: &mut Out, element: Element) {
    let before = out.elements.last();
    let spoken = matches!(
        before,
        Some(Element::Character { .. } | Element::Parenthetical(_) | Element::Dialogue(_))
    );
    if spoken {
        return push(&mut out.elements, element);
    }

    flush(out);
    let Some(name) = out.speaker.clone() else {
        out.loss.unknown += 1;
        let text = match element {
            Element::Parenthetical(text) => format!("({text})"),
            Element::Dialogue(text) => text,
            _ => return,
        };

        return push(&mut out.elements, Element::Action(text));
    };

    out.elements.push(Element::Character {
        name,
        extension: None,
        dual: false,
    });
    push(&mut out.elements, element);
}

/// Adds the element. Dialogue paragraphs in a row are one block: Fountain has no other way to
/// say it, a second one would read back as action.
fn push(elements: &mut Vec<Element>, element: Element) {
    if let (Some(Element::Dialogue(last)), Element::Dialogue(next)) =
        (elements.last_mut(), &element)
    {
        last.push('\n');
        last.push_str(next);
        return;
    }

    elements.push(element);
}

/// The style a paragraph names and the styles it is based on, nearest first: an own style
/// (`<style name="Lied" basestyle="Dialogue"/>`) is what its base style is. Ends at a style
/// without a definition or base, at a repeat (a cycle) and after `MAX_CHAIN` names.
fn chain(base: &str, defs: Option<&Node>) -> Vec<String> {
    let mut names = vec![base.to_owned()];

    while names.len() < MAX_CHAIN {
        let next = defs
            .and_then(|d| definition(d, &names[names.len() - 1]))
            .and_then(|def| def.attr(BASE_STYLE))
            .filter(|next| !names.iter().any(|n| n == next));
        let Some(next) = next else {
            break;
        };
        names.push(next.to_owned());
    }

    names
}

/// The definition in `<styles>` that is named `name`.
fn definition<'a>(defs: &'a Node, name: &str) -> Option<&'a Node> {
    defs.nodes().find(|n| n.attr(NAME) == Some(name))
}

/// Whether Fade In shows the paragraph in capitals: its own style says, else the nearest
/// definition in its chain that says, else the built-in style it comes down to.
fn all_caps(names: &[String], own: Option<&Node>, defs: Option<&Node>) -> bool {
    let on = |node: &Node| node.attr(ALL_CAPS).map(|v| ON.contains(&v));
    let defined = names
        .iter()
        .find_map(|n| defs.and_then(|d| definition(d, n)).and_then(on));
    let built_in = names
        .iter()
        .find(|n| kind_of(n) != Kind::Unknown)
        .is_some_and(|n| CAPS_BY_DEFAULT.contains(&n.as_str()));

    own.and_then(on).or(defined).unwrap_or(built_in)
}

/// Counts what the paragraph has that Fountain has no place for.
fn count_marks(par: &Node, style: Option<&Node>, kind: Kind, out: &mut Out) {
    out.loss.marks += PARA_MARKS.iter().filter(|a| par.attr(a).is_some()).count();

    let extra = style.is_some_and(|s| {
        s.attrs.iter().any(|(key, _)| {
            key != BASE_STYLE && key != NUMBER && !(kind == Kind::Centered && key == ALIGN)
        })
    });
    // `Side` lines are action with a column: the column is the layout.
    if extra || kind == Kind::Side {
        out.loss.layout += 1;
    }
}

/// The paragraph's runs as FDX-shaped `Text` nodes, which `marked_text` reads: emphasis in
/// one `Style` attribute. A run with a font counts as layout.
fn fdx_like(par: &Node, loss: &mut FadeInLoss) -> Node {
    let mut out = Node::new(PARA);

    for run in par.nodes().filter(|n| n.name == RUN) {
        if run.attr(FONT).is_some() {
            loss.layout += 1;
        }

        let on = |name: &str| run.attr(name).is_some_and(|v| ON.contains(&v));
        let style = Style {
            bold: on("bold"),
            italic: on("italic"),
            underline: on("underline"),
        };
        let mut node = Node::new(TEXT).with_text(&run.text());
        if let Some(attr) = style.attr() {
            node = node.with_attr(STYLE, &attr);
        }
        out = out.with_node(node);
    }

    out
}

/// `ELISABETH (V.O.)` is the name and its extension.
fn cue(text: &str, dual: bool) -> Element {
    let split = text
        .strip_suffix(')')
        .and_then(|head| head.rsplit_once('('))
        .map(|(name, ext)| (name.trim(), ext.trim()))
        .filter(|(name, ext)| !name.is_empty() && !ext.is_empty());

    let (name, extension) = match split {
        Some((name, ext)) => (name, Some(ext.to_owned())),
        None => (text, None),
    };

    Element::Character {
        name: name.to_owned(),
        extension,
        dual,
    }
}

/// A blank line ends a dialogue in Fountain, so a dialogue with one would split.
fn no_blank_lines(text: &str) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();

    lines.join("\n")
}

fn unwrap_parens(text: &str) -> String {
    let inner = text.strip_prefix('(').unwrap_or(text);

    inner.strip_suffix(')').unwrap_or(inner).trim().to_owned()
}

/// A paragraph of the title page.
struct TitleLine<'a> {
    align: Option<&'a str>,
    /// The `bookmark` Fade In sets on the paragraph that holds a field (`Title`, `Author` …).
    mark: Option<&'a str>,
    text: String,
}

/// The title page. Fade In marks the paragraph of a field with a `bookmark`; where there are
/// marks they say the field (see `marked_title`), else the alignment does (`plain_title`).
fn read_title(page: &Node, loss: &mut FadeInLoss) -> Vec<(String, String)> {
    let lines: Vec<TitleLine> = page
        .nodes()
        .filter(|n| n.name == PARA)
        .map(|par| {
            let text: String = par
                .nodes()
                .filter(|n| n.name == RUN)
                .map(Node::text)
                .collect();

            TitleLine {
                align: par.child(STYLE_NODE).and_then(|s| s.attr(ALIGN)),
                mark: par.attr(BOOKMARK),
                text: text.trim().to_owned(),
            }
        })
        .collect();

    let marked = lines
        .iter()
        .any(|l| !l.text.is_empty() && l.mark.and_then(field_of).is_some());
    match marked {
        true => marked_title(&lines),
        false => plain_title(&lines, loss),
    }
}

/// The Fountain key of a bookmark; a subtitle is a line of the title.
fn field_of(mark: &str) -> Option<&'static str> {
    match mark {
        MARK_TITLE | MARK_SUBTITLE => Some("Title"),
        MARK_AUTHOR => Some("Author"),
        MARK_COPYRIGHT => Some("Copyright"),
        MARK_DRAFT => Some(DRAFT_DATE),
        MARK_CONTACT => Some(CONTACT),
        _ => None,
    }
}

/// A title page with marks: a marked paragraph is its field, and the paragraphs that follow it
/// directly (no empty one between) with the same alignment and no mark of their own are more
/// lines of it. A centered paragraph without a mark that starts a field is the credit, after
/// the author's the source.
fn marked_title(lines: &[TitleLine]) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut open: Option<(&str, Option<&str>)> = None;

    for line in lines {
        if line.text.is_empty() {
            open = None;
            continue;
        }

        let key = match (line.mark.and_then(field_of), open) {
            (Some(key), _) => key,
            (None, Some((key, align))) if align == line.align => key,
            (None, _) => unmarked_key(line.align, &pairs),
        };
        open = Some((key, line.align));
        add_line(&mut pairs, key, &line.text);
    }

    pairs
}

/// The field a paragraph without a mark starts.
fn unmarked_key(align: Option<&str>, pairs: &[(String, String)]) -> &'static str {
    let has = |key: &str| pairs.iter().any(|(k, _)| k == key);

    match align {
        Some(CENTER) if has("Author") || has("Credit") => "Source",
        Some(CENTER) => "Credit",
        Some(RIGHT) => DRAFT_DATE,
        _ => CONTACT,
    }
}

/// Adds the line to the value of `key`, in a line of its own.
fn add_line(pairs: &mut Vec<(String, String)>, key: &str, text: &str) {
    match pairs.iter_mut().find(|(k, _)| k == key) {
        Some((_, value)) => {
            value.push('\n');
            value.push_str(text);
        }
        None => pairs.push((key.to_owned(), text.to_owned())),
    }
}

/// A title page without marks: with alignments, the centered fields are title, credit, author
/// and source in order, a right-aligned one is the draft date and the rest the contact. Without
/// any alignment no line can be told, so all stand as notes. Where an empty paragraph separates
/// centered ones, the paragraphs up to the next empty one are one field (several lines); a page
/// with none has a field to a line, as Fade In sets it up.
fn plain_title(page: &[TitleLine], loss: &mut FadeInLoss) -> Vec<(String, String)> {
    let lines: Vec<(Option<&str>, String)> =
        page.iter().map(|l| (l.align, l.text.clone())).collect();
    let aligned = lines
        .iter()
        .any(|(align, text)| align.is_some() && !text.is_empty());
    let grouped = has_gap(&lines);

    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut centered = 0;
    // The key of the centered line before, while the next may still join it.
    let mut open: Option<&str> = None;
    for (align, text) in lines {
        if text.is_empty() {
            open = None;
            continue;
        }

        let joined = open.filter(|_| grouped && align == Some(CENTER));
        let key = match (aligned, align) {
            (false, _) => NOTES,
            (true, Some(CENTER)) if joined.is_some() => joined.unwrap_or(NOTES),
            (true, Some(CENTER)) if centered < CENTERED_KEYS.len() => {
                centered += 1;
                CENTERED_KEYS[centered - 1]
            }
            (true, Some(CENTER)) => NOTES,
            (true, Some(RIGHT)) => DRAFT_DATE,
            (true, _) => CONTACT,
        };
        open = (aligned && align == Some(CENTER)).then_some(key);
        if key == NOTES {
            loss.title_lines += 1;
        }

        add_line(&mut pairs, key, &text);
    }

    pairs
}

/// Whether an empty paragraph stands between two centered ones.
fn has_gap(lines: &[(Option<&str>, String)]) -> bool {
    let mut seen = false;
    let mut gap = false;

    for (align, text) in lines {
        let centered = align == &Some(CENTER);
        if text.is_empty() && seen {
            gap = true;
        }
        if !text.is_empty() && centered && gap {
            return true;
        }
        seen |= !text.is_empty() && centered;
    }

    false
}
