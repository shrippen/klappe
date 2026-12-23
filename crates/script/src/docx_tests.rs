use crate::xml::{parse_xml, Node};
use crate::{write_docx, DocxNotes, DocxSetup, PageSize};

const BOOK: &str = "Title: Die <Nacht> & \"Tag\"\nAuthor: A. Ärmel\nDraft date: 1.2.\nContact:\n\tErste Zeile\n\tZweite Zeile\n\n# Akt eins\n\n= Nie dabei.\n\nINT. HALLE - TAG #7#\n\nEr ruft **laut** & *leise* _hier_ <jetzt>.\n\nANNA (V.O.)\n(flüstert)\nHallo.\n\n/* weg damit */\n\n> CUT TO:\n\n> Ende <\n\n~ Ein Lied\n\n===\n\nEXT. HOF - NACHT\n\nBEN\nIch.\n\nCARLA ^\nDu.\n";

fn parts(text: &str, numbers: &[String], notes: DocxNotes) -> Vec<(&'static str, String)> {
    let setup = DocxSetup {
        paper: PageSize::A4,
        numbers,
        notes,
    };

    write_docx(text, &setup)
}

fn part(parts: &[(&str, String)], name: &str) -> Node {
    let found = parts.iter().find(|(n, _)| *n == name);
    let xml = &found.unwrap_or_else(|| panic!("no {name}")).1;

    parse_xml(xml).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Every element of this name, in document order.
fn all<'a>(node: &'a Node, name: &str, out: &mut Vec<&'a Node>) {
    if node.name == name {
        out.push(node);
    }
    node.nodes().for_each(|n| all(n, name, out));
}

fn found<'a>(node: &'a Node, name: &str) -> Vec<&'a Node> {
    let mut out = Vec::new();
    all(node, name, &mut out);

    out
}

fn style(par: &Node) -> &str {
    let props = par.child("w:pPr");
    let style = props.and_then(|p| p.child("w:pStyle"));

    style.and_then(|s| s.attr("w:val")).unwrap_or_default()
}

/// The text of a paragraph, a tab as `\t` and a break as `\n`.
fn text(par: &Node) -> String {
    let mut out = String::new();
    for run in found(par, "w:r") {
        for kid in run.nodes() {
            match kid.name.as_str() {
                "w:t" => out.push_str(&kid.text()),
                "w:tab" => out.push('\t'),
                "w:br" => out.push('\n'),
                _ => {}
            }
        }
    }

    out
}

/// Style and text of every paragraph.
fn lines(document: &Node) -> Vec<(String, String)> {
    found(document, "w:p")
        .iter()
        .map(|p| (style(p).to_owned(), text(p)))
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

fn paragraph<'a>(document: &'a Node, wanted: &str) -> &'a Node {
    let found = found(document, "w:p")
        .into_iter()
        .find(|p| text(p) == wanted);

    found.unwrap_or_else(|| panic!("no paragraph {wanted:?}"))
}

#[test]
fn each_element_has_its_style_and_text() {
    let document = part(&parts(BOOK, &[], DocxNotes::Left), "word/document.xml");

    assert_eq!(
        lines(&document),
        pairs(&[
            ("Title", "DIE <NACHT> & \"TAG\""),
            ("TitleLine", "A. Ärmel"),
            ("Normal", "Erste Zeile\nZweite Zeile\t1.2."),
            ("Section", "Akt eins"),
            ("Heading1", "INT. HALLE - TAG"),
            ("Action", "Er ruft laut & leise hier <jetzt>."),
            ("Character", "ANNA (V.O.)"),
            ("Parenthetical", "(flüstert)"),
            ("Dialogue", "Hallo."),
            ("Transition", "CUT TO:"),
            ("Centered", "Ende"),
            ("Lyrics", "Ein Lied"),
            ("Heading1", "EXT. HOF - NACHT"),
            ("Character", "BEN"),
            ("Dialogue", "Ich."),
            ("Character", "CARLA"),
            ("Dialogue", "Du."),
            // A table may not end the text.
            ("Normal", ""),
        ])
    );
}

#[test]
fn emphasis_is_a_property_of_its_run() {
    let document = part(&parts(BOOK, &[], DocxNotes::Left), "word/document.xml");
    let action = paragraph(&document, "Er ruft laut & leise hier <jetzt>.");

    let faces: Vec<(String, String)> = found(action, "w:r")
        .iter()
        .filter_map(|run| {
            let face = run.child("w:rPr")?;
            let names: Vec<&str> = face.nodes().map(|n| n.name.as_str()).collect();
            Some((run.child("w:t")?.text(), names.join(" ")))
        })
        .collect();

    assert_eq!(
        faces,
        pairs(&[("laut", "w:b"), ("leise", "w:i"), ("hier", "w:u")])
    );
}

#[test]
fn the_page_break_stays_and_the_heading_keeps_with_next() {
    let parts = parts(BOOK, &[], DocxNotes::Left);
    let document = part(&parts, "word/document.xml");

    let yard = paragraph(&document, "EXT. HOF - NACHT");
    assert_eq!(found(yard, "w:pageBreakBefore").len(), 1);
    assert_eq!(found(&document, "w:pageBreakBefore").len(), 1);

    let styles = part(&parts, "word/styles.xml");
    let keeps: Vec<&str> = found(&styles, "w:style")
        .into_iter()
        .filter(|s| !found(s, "w:keepNext").is_empty())
        .filter_map(|s| s.attr("w:styleId"))
        .collect();
    assert_eq!(keeps, ["Heading1", "Character", "Parenthetical", "Section"]);
}

#[test]
fn dual_dialogue_is_a_table_without_borders() {
    let document = part(&parts(BOOK, &[], DocxNotes::Left), "word/document.xml");

    let tables = found(&document, "w:tbl");
    assert_eq!(tables.len(), 1);
    let cells: Vec<Vec<String>> = found(tables[0], "w:tc")
        .iter()
        .map(|c| found(c, "w:p").iter().map(|p| text(p)).collect())
        .collect();
    assert_eq!(cells, [["BEN", "Ich."], ["CARLA", "Du."]]);

    let borders = found(tables[0], "w:tblBorders");
    assert!(borders[0].nodes().all(|n| n.attr("w:val") == Some("nil")));
}

#[test]
fn scene_numbers_stand_at_both_sides_if_asked_for() {
    let numbers = ["7".to_owned(), "2".to_owned()];
    let with = part(&parts(BOOK, &numbers, DocxNotes::Left), "word/document.xml");

    let heading = paragraph(&with, "7\tINT. HALLE - TAG\t7");
    assert_eq!(found(heading, "w:ind")[0].attr("w:hanging"), Some("288"));
    paragraph(&with, "2\tEXT. HOF - NACHT\t2");
}

#[test]
fn the_title_page_is_a_section_of_its_own_without_number() {
    let book = parts(BOOK, &[], DocxNotes::Left);
    let document = part(&book, "word/document.xml");

    let sections = found(&document, "w:sectPr");
    assert_eq!(sections.len(), 2);
    assert!(found(sections[0], "w:headerReference").is_empty());
    assert_eq!(
        found(sections[1], "w:pgNumType")[0].attr("w:start"),
        Some("1")
    );
    assert_eq!(found(sections[1], "w:titlePg").len(), 1);
    assert_eq!(found(sections[1], "w:pgSz")[0].attr("w:w"), Some("11906"));

    let header = part(&book, "word/header1.xml");
    assert_eq!(
        found(&header, "w:fldSimple")[0].attr("w:instr"),
        Some(" PAGE ")
    );

    let plain = part(
        &parts("INT. A - DAY\n", &[], DocxNotes::Left),
        "word/document.xml",
    );
    assert_eq!(found(&plain, "w:sectPr").len(), 1);
    assert!(found(&plain, "w:pgNumType").is_empty());
}

/// LibreOffice cuts off the underline below a line of exact height.
#[test]
fn a_line_is_a_sixth_of_an_inch_without_clipping() {
    let styles = part(&parts(BOOK, &[], DocxNotes::Left), "word/styles.xml");
    let spacing = found(found(&styles, "w:docDefaults")[0], "w:spacing")[0];

    assert_eq!(spacing.attr("w:lineRule"), Some("auto"));
    assert_eq!(spacing.attr("w:line"), Some("212"));
}

const NOTED: &str = "INT. A - DAY [[Kopf]]\n\nEr geht [[kurz]] weiter.\n\n[[erste Zeile\n  \nzweite <Zeile>]]\n\nANNA\nJa. [[in der Rede]]\n\n[[am Ende\nnoch]]\n";

#[test]
fn notes_are_left_out_without_a_trace() {
    let parts = parts(NOTED, &[], DocxNotes::Left);
    let document = part(&parts, "word/document.xml");

    assert_eq!(
        lines(&document),
        pairs(&[
            ("Heading1", "INT. A - DAY"),
            ("Action", "Er geht weiter."),
            ("Character", "ANNA"),
            ("Dialogue", "Ja."),
        ])
    );
    assert!(parts.iter().all(|(name, _)| *name != "word/comments.xml"));
    assert!(parts.iter().all(|(_, xml)| !xml.contains("Zeile")));
}

#[test]
fn notes_become_comments_where_they_stand() {
    let parts = parts(NOTED, &[], DocxNotes::Comments);
    let comments = part(&parts, "word/comments.xml");

    let texts: Vec<Vec<String>> = found(&comments, "w:comment")
        .iter()
        .map(|c| found(c, "w:p").iter().map(|p| text(p)).collect())
        .collect();
    assert_eq!(
        texts,
        [
            vec!["Kopf"],
            vec!["kurz"],
            vec!["erste Zeile", "", "zweite <Zeile>"],
            vec!["in der Rede"],
            vec!["am Ende", "noch"],
        ]
    );
    assert!(found(&comments, "w:comment")
        .iter()
        .all(|c| c.attr("w:author") == Some("Klappe")));

    let document = part(&parts, "word/document.xml");
    let marks = |wanted: &str| -> Vec<String> {
        found(paragraph(&document, wanted), "w:commentReference")
            .iter()
            .filter_map(|r| r.attr("w:id"))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(marks("INT. A - DAY"), ["0"]);
    assert_eq!(marks("Er geht weiter."), ["1", "2"]);
    assert_eq!(marks("Ja."), ["3", "4"]);
}

#[test]
fn an_escaped_or_boneyard_note_is_no_comment() {
    let text = "Er sagt \\[[so]] /* [[weg]] */ [[offen\n\nDann.\n";
    let parts = parts(text, &[], DocxNotes::Comments);

    assert!(parts.iter().all(|(name, _)| *name != "word/comments.xml"));
    assert!(parts.iter().all(|(_, xml)| !xml.contains("weg")));
}

#[test]
fn the_package_names_no_one() {
    let parts = parts(BOOK, &[], DocxNotes::Left);
    let types = part(&parts, "[Content_Types].xml");

    assert!(parts.iter().all(|(name, _)| !name.starts_with("docProps")));
    for (name, _) in &parts {
        part(&parts, name);
    }
    assert_eq!(found(&types, "Override").len(), 4);
}
