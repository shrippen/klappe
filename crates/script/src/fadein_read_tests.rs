use super::*;
use crate::write;

/// A document with `body` as paragraphs and `title` as title page.
fn doc(title: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<document type=\"Open Screenplay Format document\" version=\"41\">\
         <info/><settings/><styles/><titlepage>{title}</titlepage><paragraphs>{body}</paragraphs>\
         <lists><characters/></lists></document>"
    )
}

fn para(base: &str, text: &str) -> String {
    format!("<para><style basestyle=\"{base}\"/><text>{text}</text></para>")
}

fn read(body: &str) -> Vec<Element> {
    read_fadein(&doc("", body)).unwrap().0.elements
}

fn loss(body: &str) -> FadeInLoss {
    read_fadein(&doc("", body)).unwrap().1
}

fn cue(name: &str, extension: Option<&str>, dual: bool) -> Element {
    Element::Character {
        name: name.to_owned(),
        extension: extension.map(str::to_owned),
        dual,
    }
}

#[test]
fn every_base_style_becomes_its_element() {
    let body = [
        para("Scene Heading", "INT. SÄNGERSAAL - TAG"),
        para("Action", "Licht fällt durchs Fenster."),
        para("Character", "ELISABETH (V.O.)"),
        para("Parenthetical", "(leise)"),
        para("Dialogue", "Der Weg war vereist."),
        para("Transition", "SCHNITT:"),
        para("Shot", "CLOSE ON: Die Hände"),
        para("Normal Text", "Ein Satz."),
    ]
    .concat();

    assert_eq!(
        read(&body),
        vec![
            Element::SceneHeading {
                text: "INT. SÄNGERSAAL - TAG".to_owned(),
                number: None
            },
            Element::Action("Licht fällt durchs Fenster.".to_owned()),
            cue("ELISABETH", Some("V.O."), false),
            Element::Parenthetical("leise".to_owned()),
            Element::Dialogue("Der Weg war vereist.".to_owned()),
            Element::Transition("SCHNITT:".to_owned()),
            Element::Action("CLOSE ON: Die Hände".to_owned()),
            Element::Action("Ein Satz.".to_owned()),
        ]
    );
    assert!(loss(&body).is_empty());
}

#[test]
fn the_right_voice_after_a_left_one_is_a_dual_dialogue() {
    let body = [
        para("Character - Left", "ANNA"),
        para("Dialogue - Left", "Links."),
        para("Character", "BERT"),
        para("Dialogue", "Rechts."),
        para("Character", "CARL"),
        para("Dialogue", "Wieder allein."),
    ]
    .concat();

    assert_eq!(
        read(&body),
        vec![
            cue("ANNA", None, false),
            Element::Dialogue("Links.".to_owned()),
            cue("BERT", None, true),
            Element::Dialogue("Rechts.".to_owned()),
            cue("CARL", None, false),
            Element::Dialogue("Wieder allein.".to_owned()),
        ]
    );
}

#[test]
fn a_left_voice_without_a_partner_does_not_reach_the_next_scene() {
    let body = [
        para("Character - Left", "ANNA"),
        para("Scene Heading", "EXT. HOF - NACHT"),
        para("Character", "BERT"),
    ]
    .concat();

    assert_eq!(read(&body)[2], cue("BERT", None, false));
}

#[test]
fn an_action_beside_the_columns_is_action_and_layout() {
    let body = [
        para("Action - Left", "Links."),
        para("Action - Right", "Rechts."),
    ]
    .concat();

    assert_eq!(
        read(&body),
        vec![
            Element::Action("Links.".to_owned()),
            Element::Action("Rechts.".to_owned())
        ]
    );
    assert_eq!(loss(&body).layout, 2);
}

#[test]
fn a_synopsis_follows_its_paragraph() {
    let body = "<para synopsis=\"Sie kommt\n   an.\"><style basestyle=\"Scene Heading\"/><text>INT. HAUS - TAG</text></para>";
    let elements = read(body);

    assert_eq!(elements[1], Element::Synopsis("Sie kommt an.".to_owned()));
    assert!(write(&Script {
        title_page: Vec::new(),
        elements
    })
    .contains("\n= Sie kommt an.\n"));
}

#[test]
fn emphasis_becomes_fountain_marks() {
    let body = "<para><style basestyle=\"Action\"/><text>Er </text><text bold=\"1\">rennt</text>\
        <text> und </text><text italic=\"1\" underline=\"1\">fällt</text><text>.</text></para>";

    assert_eq!(
        read(body),
        vec![Element::Action("Er **rennt** und _*fällt*_.".to_owned())]
    );
}

#[test]
fn runs_that_cannot_keep_their_emphasis_are_counted() {
    let body = "<para><style basestyle=\"Action\"/><text bold=\"1\">Nie</text>\
        <text bold=\"1\" italic=\"1\">mals</text></para>";

    assert_eq!(loss(body).styles, 1);
}

#[test]
fn several_runs_make_one_paragraph() {
    let body = "<para><style basestyle=\"Dialogue\"/><text>Eins, </text><text>zwei, </text><text>drei.</text></para>";

    assert_eq!(
        read(body),
        vec![Element::Dialogue("Eins, zwei, drei.".to_owned())]
    );
}

#[test]
fn umlauts_and_entities_are_text() {
    let body = para(
        "Action",
        "Müller &amp; Söhne: &quot;Ärger&quot; &#233;&lt;3",
    );

    assert_eq!(
        read(&body),
        vec![Element::Action("Müller & Söhne: \"Ärger\" é<3".to_owned())]
    );
}

#[test]
fn what_fountain_has_no_place_for_is_counted() {
    let body = "<para bookmark=\"b1\" edited_by=\"Ada\" synopsis_color=\"red\"><style basestyle=\"Action\" align=\"right\" color=\"1\"/>\
        <text font=\"Courier\">Text.</text></para>";
    let counted = loss(body);

    assert_eq!((counted.marks, counted.layout), (3, 2));
    assert_eq!(read(body), vec![Element::Action("Text.".to_owned())]);
}

#[test]
fn an_unknown_style_is_action_and_counted() {
    let body = [para("Lyrics Block", "Lalala."), para("Action", "Weiter.")].concat();

    assert_eq!(
        read(&body),
        vec![
            Element::Action("Lalala.".to_owned()),
            Element::Action("Weiter.".to_owned())
        ]
    );
    assert_eq!(loss(&body).unknown, 1);
}

#[test]
fn empty_paragraphs_are_dropped() {
    let body = [
        para("Action", ""),
        para("Action", "  "),
        para("Action", "Da."),
    ]
    .concat();

    assert_eq!(read(&body), vec![Element::Action("Da.".to_owned())]);
}

#[test]
fn a_scene_number_is_kept() {
    let body = "<para number=\"12A\"><style basestyle=\"Scene Heading\"/><text>INT. HOF - TAG</text></para>";

    assert_eq!(
        read(body),
        vec![Element::SceneHeading {
            text: "INT. HOF - TAG".to_owned(),
            number: Some("12A".to_owned())
        }]
    );
}

fn title_para(align: Option<&str>, text: &str) -> String {
    let align = align.map(|a| format!(" align=\"{a}\"")).unwrap_or_default();

    format!("<para><style basestyle=\"Normal Text\"{align}/><text>{text}</text></para>")
}

#[test]
fn an_aligned_title_page_gets_its_keys() {
    let title = [
        title_para(Some("center"), "Nachtwache"),
        title_para(Some("center"), "von"),
        title_para(Some("center"), "Ada Müller"),
        title_para(Some("right"), "26.11.2026"),
        title_para(Some("left"), "ada@example.org"),
        title_para(Some("left"), "Berlin"),
    ]
    .concat();

    let (script, lost) = read_fadein(&doc(&title, "")).unwrap();

    assert_eq!(
        script.title_page,
        vec![
            ("Title".to_owned(), "Nachtwache".to_owned()),
            ("Credit".to_owned(), "von".to_owned()),
            ("Author".to_owned(), "Ada Müller".to_owned()),
            ("Draft date".to_owned(), "26.11.2026".to_owned()),
            ("Contact".to_owned(), "ada@example.org\nBerlin".to_owned()),
        ]
    );
    assert_eq!(lost.title_lines, 0);
}

#[test]
fn a_title_page_without_alignments_is_a_note() {
    let title = [title_para(None, "Nachtwache"), title_para(None, "Ada")].concat();

    let (script, lost) = read_fadein(&doc(&title, "")).unwrap();

    assert_eq!(
        script.title_page,
        vec![("Notes".to_owned(), "Nachtwache\nAda".to_owned())]
    );
    assert_eq!(lost.title_lines, 2);
}

#[test]
fn a_fifth_centered_line_is_a_note() {
    let title: String = (0..5)
        .map(|n| title_para(Some("center"), &format!("Zeile {n}")))
        .collect();

    let (script, lost) = read_fadein(&doc(&title, "")).unwrap();

    assert_eq!(script.title_page.last().unwrap().0, "Notes");
    assert_eq!(lost.title_lines, 1);
}

#[test]
fn broken_xml_is_an_error() {
    for text in [
        "",
        "kein xml",
        "<document><paragraphs><para></paragraphs></document>",
        "<document><paragraphs>",
        "<document>&unknown;</document>",
    ] {
        assert!(read_fadein(text).is_err(), "{text:?}");
    }
}

#[test]
fn another_root_is_an_error() {
    let error = read_fadein("<FinalDraft/>").unwrap_err().to_string();

    assert!(error.contains("<FinalDraft>"), "{error}");
}

#[test]
fn a_document_without_paragraphs_is_an_empty_book() {
    let (script, lost) = read_fadein("<document/>").unwrap();

    assert_eq!(script, Script::default());
    assert!(lost.is_empty());
}
