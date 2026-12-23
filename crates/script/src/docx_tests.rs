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

/// `text`, where a book of that name hides it.
fn text_of(par: &Node) -> String {
    text(par)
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
    assert_eq!(keeps, ["Heading1", "Character", "Parenthetical"]);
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

/// Every text of the package, comments included.
fn everything(text: &str, notes: DocxNotes) -> String {
    let parts = parts(text, &[], notes);

    parts.into_iter().map(|(_, xml)| xml).collect()
}

#[test]
fn a_boneyard_opened_in_a_note_stays_out() {
    let text = "[[Idee\nsiehe /* alt]]\n\nGeheim gestrichen.\n\n*/\n\nDann.\n";

    for notes in [DocxNotes::Left, DocxNotes::Comments] {
        let all = everything(text, notes);
        assert!(!all.contains("Geheim") && !all.contains("*/"), "{notes:?}");
    }
}

#[test]
fn a_comment_never_holds_boneyard_text() {
    let text = "Er geht. [[Idee\n/* geheim */\nrest]]\n";
    let parts = parts(text, &[], DocxNotes::Comments);

    let comments = part(&parts, "word/comments.xml");
    let lines: Vec<String> = found(&comments, "w:p").iter().map(|p| text_of(p)).collect();
    assert_eq!(lines, ["Idee", "", "rest"]);
    assert!(parts.iter().all(|(_, xml)| !xml.contains("geheim")));
}

#[test]
fn text_around_a_note_over_lines_stays_one_line() {
    let document = part(
        &parts("Er [[a\nb]] geht.\n", &[], DocxNotes::Left),
        "word/document.xml",
    );

    assert_eq!(lines(&document), pairs(&[("Action", "Er geht.")]));
}

#[test]
fn sections_are_not_in_the_document() {
    let text = "# Akt 1 - muss noch besser werden\n\nINT. A - DAY\n\n## Teil\n\nEr geht.\n";
    let all = everything(text, DocxNotes::Comments);

    assert!(!all.contains("besser") && !all.contains("Teil"));
}

#[test]
fn a_note_between_two_speeches_keeps_them_side_by_side() {
    for note in ["[[Notiz]]", "[[eine\nNotiz]]", "[[eine\n  \nNotiz]]"] {
        let text = format!("BEN\nIch.\n\n{note}\n\nCARLA ^\nDu.\n");

        for notes in [DocxNotes::Left, DocxNotes::Comments] {
            let parts = parts(&text, &[], notes);
            let document = part(&parts, "word/document.xml");
            let cells: Vec<Vec<String>> = found(&document, "w:tc")
                .iter()
                .map(|c| found(c, "w:p").iter().map(|p| text_of(p)).collect())
                .collect();
            assert_eq!(cells, [["BEN", "Ich."], ["CARLA", "Du."]], "{note}");

            let marks = found(&document, "w:commentReference").len();
            assert_eq!(marks, usize::from(notes == DocxNotes::Comments), "{note}");
        }
    }
}

#[test]
fn notes_of_the_title_page_are_not_in_the_file() {
    let text =
        "Title: Buch [[Arbeitstitel]]\nCredit: [[ganz\n   geheim]]\nAuthor: Ada\n\nEr geht.\n";
    let parts = parts(text, &[], DocxNotes::Comments);
    let document = part(&parts, "word/document.xml");

    assert_eq!(
        lines(&document),
        pairs(&[
            ("Title", "BUCH"),
            ("TitleLine", "Ada"),
            ("Action", "Er geht.")
        ])
    );
    assert!(parts.iter().all(|(name, _)| *name != "word/comments.xml"));
    for gone in ["Arbeitstitel", "geheim"] {
        assert!(parts.iter().all(|(_, xml)| !xml.contains(gone)), "{gone}");
    }
}

#[test]
fn an_extension_of_a_name_stays_as_typed() {
    let text = "ANNA (on phone)\nHallo.\n\nBEN (leise)\nIch.\n\nCARLA (am Tor) ^\nDu.\n";
    let document = part(&parts(text, &[], DocxNotes::Left), "word/document.xml");

    for wanted in ["ANNA (on phone)", "BEN (leise)", "CARLA (am Tor)"] {
        // The style sets capitals, so the run of the extension says no.
        let cue = paragraph(&document, wanted);
        let off = found(cue, "w:caps");
        assert_eq!(off.len(), 1, "{wanted}");
        assert_eq!(off[0].attr("w:val"), Some("0"));
    }
}
