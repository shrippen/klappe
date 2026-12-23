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
        name: name.into(),
        extension: extension.map(Into::into),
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
                text: "INT. SÄNGERSAAL - TAG".into(),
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
    assert_eq!(loss(&body), FadeInLoss::default());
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
    let body = "<para><style basestyle=\"Character\"/><text>Anna</text></para>\
        <para><style basestyle=\"Dialogue\"/><text>Eins, </text><text>zwei, </text><text>drei.</text></para>";

    assert_eq!(
        read(body)[1],
        Element::Dialogue("Eins, zwei, drei.".to_owned())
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

    // `edited_by` is authorship tracking, no loss.
    assert_eq!((counted.marks, counted.layout), (2, 2));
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
            text: "INT. HOF - TAG".into(),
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

/// K-09: the root of an unpacked `.xml` must say it is Open Screenplay.
#[test]
fn an_osf_root_may_use_single_quotes_and_spaces() {
    for root in [
        "<document type='Open Screenplay Format document' version='41'>",
        "<document type = \"Open Screenplay Format document\">",
    ] {
        let xml = format!("{root}<paragraphs/></document>");

        assert!(read_osf(&xml).is_ok(), "{root}");
    }
}

#[test]
fn a_foreign_root_is_no_osf_even_after_a_comment_naming_it() {
    for xml in [
        "<!-- <document type=\"Open Screenplay Format document\"> --><foo/>",
        "<document type=\"Other\"><paragraphs/></document>",
        "<document><paragraphs/></document>",
    ] {
        let error = read_osf(xml).unwrap_err().to_string();

        assert!(error.contains("Open Screenplay"), "{xml}: {error}");
    }
}

#[test]
fn a_document_without_paragraphs_is_an_empty_book() {
    let (script, lost) = read_fadein("<document/>").unwrap();

    assert_eq!(script, Script::default());
    assert_eq!(lost, FadeInLoss::default());
}

/// A document whose `<styles>` are `styles`.
fn doc_styled(styles: &str, body: &str) -> String {
    doc("", body).replace("<styles/>", &format!("<styles>{styles}</styles>"))
}

fn first_text(xml: &str) -> String {
    match read_fadein(xml).unwrap().0.elements.remove(0) {
        Element::SceneHeading { text, .. } => text.to_string(),
        Element::Character { name, .. } => name.to_string(),
        Element::Action(text) => text,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_built_in_styles_show_in_capitals_without_any_statement() {
    assert_eq!(
        first_text(&doc("", &para("Scene Heading", "Int. Garten"))),
        "INT. GARTEN"
    );
    assert_eq!(first_text(&doc("", &para("Character", "Änne"))), "ÄNNE");
    let transition = read(&para("Transition", "Schnitt:"));
    assert_eq!(transition, vec![Element::Transition("SCHNITT:".to_owned())]);
    assert_eq!(
        first_text(&doc("", &para("Action", "Int. Garten"))),
        "Int. Garten"
    );
}

#[test]
fn the_definition_named_like_the_style_decides() {
    let by_name = "<style name=\"Action\" builtin=\"1\" allcaps=\"1\"/>";
    let own = "<style name=\"Szene\" basestyle=\"Scene Heading\" allcaps=\"0\"/>";

    let xml = doc_styled(by_name, &para("Action", "Er geht."));
    assert_eq!(first_text(&xml), "ER GEHT.");
    let xml = doc_styled(own, &para("Szene", "Int. Garten"));
    assert_eq!(first_text(&xml), "Int. Garten");
}

#[test]
fn a_definition_does_not_reach_the_style_it_is_based_on() {
    let song = "<style name=\"Lied\" basestyle=\"Dialogue\" allcaps=\"1\"/>";
    let body = [para("Character", "Anna"), para("Dialogue", "Hallo da.")].concat();

    let elements = read_fadein(&doc_styled(song, &body)).unwrap().0.elements;

    assert_eq!(elements[1], Element::Dialogue("Hallo da.".to_owned()));
}

#[test]
fn an_own_style_is_its_base_style_and_asks_it_for_capitals() {
    let defs = "<style name=\"Szene 2\" basestyle=\"Szene\"/>\
        <style name=\"Szene\" basestyle=\"Scene Heading\"/>\
        <style name=\"Scene Heading\" builtin=\"1\" allcaps=\"0\"/>\
        <style name=\"Sprecher\" basestyle=\"Character\"/>\
        <style name=\"Lied\" basestyle=\"Dialogue\" allcaps=\"1\"/>";
    let body = [
        para("Szene 2", "Int. Garten"),
        para("Sprecher", "Anna"),
        para("Lied", "Lalala."),
    ]
    .concat();

    let elements = read_fadein(&doc_styled(defs, &body)).unwrap().0.elements;

    assert_eq!(
        elements,
        vec![
            Element::SceneHeading {
                text: "Int. Garten".into(),
                number: None
            },
            cue_of("ANNA"),
            Element::Dialogue("LALALA.".to_owned()),
        ]
    );
}

#[test]
fn a_cycle_of_styles_ends() {
    let defs = "<style name=\"A\" basestyle=\"B\"/><style name=\"B\" basestyle=\"A\"/>";

    let (script, lost) = read_fadein(&doc_styled(defs, &para("A", "Text."))).unwrap();

    assert_eq!(script.elements, vec![Element::Action("Text.".to_owned())]);
    assert_eq!(lost.unknown, 1);
}

#[test]
fn the_paragraph_overrides_the_definition() {
    let defs = "<style name=\"Character\" builtin=\"1\" allcaps=\"1\"/>";
    let body = "<para><style basestyle=\"Character\" allcaps=\"0\"/><text>Anna</text></para>";

    assert_eq!(first_text(&doc_styled(defs, body)), "Anna");
}

#[test]
fn umlauts_go_up_and_the_sharp_s_stays() {
    assert_eq!(
        first_text(&doc("", &para("Character", "Jörg Weiß"))),
        "JÖRG WEIß"
    );
}

/// Every element kind, dialogues in a row, a parenthetical between them.
fn whole_book() -> String {
    [
        para("Scene Heading", "Int. Garten"),
        para("Action", "Regen."),
        para("Character", "Anna"),
        para("Dialogue", "Eins."),
        para("Dialogue", "Zwei."),
        para("Parenthetical", "(leise)"),
        para("Dialogue", "Drei."),
        para("Dialogue", "Vier."),
        para("Action", "Sie wartet."),
        para("Dialogue", "Fünf."),
        para("Action", "Sie blickt auf."),
        para("Parenthetical", "(leise)"),
        para("Dialogue", "Sechs."),
        para("Character - Left", "Bert"),
        para("Dialogue - Left", "Links."),
        para("Dialogue - Left", "Noch links."),
        para("Character", "Carl"),
        para("Dialogue", "Rechts."),
        para("Transition", "Schnitt:"),
        para("Shot", "Close on: Hände"),
        para("Normal Text", "Ein Satz."),
    ]
    .concat()
}

#[test]
fn the_book_survives_write_and_parse() {
    let (script, _) = read_fadein(&doc("", &whole_book())).unwrap();

    let back = crate::parse(&write(&script));

    assert_eq!(back.elements, script.elements);
    let dialogues = |elements: &[Element]| {
        elements
            .iter()
            .filter(|e| matches!(e, Element::Dialogue(_)))
            .count()
    };
    assert_eq!(dialogues(&back.elements), dialogues(&script.elements));
}

fn cue_of(name: &str) -> Element {
    cue(name, None, false)
}

#[test]
fn a_dialogue_after_action_gets_the_last_speaker_again() {
    let body = [
        para("Scene Heading", "Int. Garten"),
        para("Character", "Anna (V.O.)"),
        para("Dialogue", "Eins."),
        para("Action", "Regen."),
        para("Dialogue", "Zwei."),
        para("Action", "Wind."),
        para("Parenthetical", "(leise)"),
        para("Dialogue", "Drei."),
    ]
    .concat();

    let elements = read(&body);

    assert_eq!(
        &elements[3..],
        &[
            Element::Action("Regen.".to_owned()),
            cue_of("ANNA"),
            Element::Dialogue("Zwei.".to_owned()),
            Element::Action("Wind.".to_owned()),
            cue_of("ANNA"),
            Element::Parenthetical("leise".to_owned()),
            Element::Dialogue("Drei.".to_owned()),
        ]
    );
}

#[test]
fn the_second_voice_is_repeated_without_the_dual_mark() {
    let body = [
        para("Scene Heading", "Int. Garten"),
        para("Character - Left", "Anna"),
        para("Dialogue - Left", "Links."),
        para("Character", "Bert"),
        para("Dialogue", "Rechts."),
        para("Action", "Stille."),
        para("Dialogue", "Noch."),
    ]
    .concat();

    assert_eq!(read(&body)[6], cue_of("BERT"));
}

#[test]
fn a_dialogue_without_a_speaker_in_the_scene_is_action_and_counted() {
    let body = [
        para("Scene Heading", "Int. Garten"),
        para("Character", "Anna"),
        para("Dialogue", "Eins."),
        para("Scene Heading", "Ext. Hof"),
        para("Dialogue", "Allein."),
        para("Parenthetical", "(leise)"),
    ]
    .concat();

    let (script, lost) = read_fadein(&doc("", &body)).unwrap();

    assert_eq!(script.elements[4], Element::Action("Allein.".to_owned()));
    assert_eq!(script.elements[5], Element::Action("(leise)".to_owned()));
    assert_eq!(lost.unknown, 2);
}

fn syn(base: &str, text: &str, synopsis: &str) -> String {
    format!("<para synopsis=\"{synopsis}\"><style basestyle=\"{base}\"/><text>{text}</text></para>")
}

/// The elements and what `parse(write(..))` makes of them.
fn round(body: &str) -> (Vec<Element>, Vec<Element>) {
    let (script, _) = read_fadein(&doc("", body)).unwrap();
    let back = crate::parse(&write(&script)).elements;

    (script.elements, back)
}

fn note(text: &str) -> Element {
    Element::Synopsis(text.to_owned())
}

#[test]
fn a_synopsis_inside_a_speech_block_stands_behind_the_block() {
    let body = [
        para("Scene Heading", "Int. Garten"),
        syn("Character", "Anna (V.O.)", "Sie zögert."),
        syn("Parenthetical", "(leise)", "Ein Zweifel."),
        syn("Dialogue", "Eins.", "Sie lügt."),
        para("Dialogue", "Zwei."),
        para("Action", "Regen."),
    ]
    .concat();

    let (elements, back) = round(&body);

    assert_eq!(
        &elements[1..],
        &[
            cue("ANNA", Some("V.O."), false),
            Element::Parenthetical("leise".to_owned()),
            Element::Dialogue("Eins.\nZwei.".to_owned()),
            note("Sie zögert."),
            note("Ein Zweifel."),
            note("Sie lügt."),
            Element::Action("Regen.".to_owned()),
        ]
    );
    assert_eq!(back, elements);
}

#[test]
fn a_synopsis_on_the_left_voice_keeps_the_dual_dialogue() {
    let body = [
        para("Scene Heading", "Int. Garten"),
        syn("Character - Left", "Anna", "Links."),
        para("Dialogue - Left", "Eins."),
        syn("Character", "Bert", "Rechts."),
        para("Dialogue", "Zwei."),
        para("Action", "Stille."),
    ]
    .concat();

    let (elements, back) = round(&body);

    assert_eq!(
        &elements[1..],
        &[
            cue("ANNA", None, false),
            Element::Dialogue("Eins.".to_owned()),
            cue("BERT", None, true),
            Element::Dialogue("Zwei.".to_owned()),
            note("Links."),
            note("Rechts."),
            Element::Action("Stille.".to_owned()),
        ]
    );
    assert_eq!(back, elements);
}

#[test]
fn a_synopsis_at_the_end_of_the_book_is_not_lost() {
    let body = [
        para("Scene Heading", "Int. Garten"),
        para("Character", "Anna"),
        syn("Dialogue", "Eins.", "Letzte."),
    ]
    .concat();

    assert_eq!(round(&body).0.last(), Some(&note("Letzte.")));
}

#[test]
fn a_synopsis_on_an_empty_paragraph_is_kept() {
    let body = [
        para("Scene Heading", "Int. Garten"),
        syn("Action", "", "Wende"),
        para("Action", "Regen."),
    ]
    .concat();

    assert!(round(&body).0.contains(&note("Wende")));
}

#[test]
fn a_centered_action_is_a_centered_line_and_no_layout() {
    let body = "<para><style basestyle=\"Action\" align=\"center\"/><text>ENDE</text></para>\
        <para><style basestyle=\"Action\" align=\"center\" color=\"1\"/><text>ENDE</text></para>";

    assert_eq!(
        read(body),
        vec![
            Element::Centered("ENDE".to_owned()),
            Element::Centered("ENDE".to_owned())
        ]
    );
    // Only the colour of the second is layout.
    assert_eq!(loss(body).layout, 1);
}

#[test]
fn a_centered_action_of_two_lines_is_two_centered_lines() {
    let body =
        "<para><style basestyle=\"Action\" align=\"center\"/><text>ENDE\nTEIL EINS</text></para>";

    let (script, _) = read_fadein(&doc("", body)).unwrap();

    assert_eq!(
        script.elements,
        vec![
            Element::Centered("ENDE".to_owned()),
            Element::Centered("TEIL EINS".to_owned())
        ]
    );
    // Fountain says it the same way: the book survives write and parse.
    assert_eq!(crate::parse(&write(&script)).elements, script.elements);
}

#[test]
fn centered_paragraphs_up_to_an_empty_one_are_one_field() {
    let title = [
        title_para(Some("center"), "Erste Zeile"),
        title_para(Some("center"), "Zweite Zeile"),
        title_para(Some("center"), ""),
        title_para(Some("center"), "von"),
        title_para(Some("center"), ""),
        title_para(Some("center"), "Ada"),
    ]
    .concat();

    let (script, lost) = read_fadein(&doc(&title, "")).unwrap();

    assert_eq!(
        script.title_page,
        vec![
            ("Title".to_owned(), "Erste Zeile\nZweite Zeile".to_owned()),
            ("Credit".to_owned(), "von".to_owned()),
            ("Author".to_owned(), "Ada".to_owned()),
        ]
    );
    assert_eq!(lost.title_lines, 0);
}

#[test]
fn a_page_without_empty_paragraphs_keeps_a_field_to_a_line() {
    let title = [
        title_para(Some("center"), "Nachtwache"),
        title_para(Some("center"), "von"),
        title_para(Some("center"), "Ada"),
    ]
    .concat();

    let (script, _) = read_fadein(&doc(&title, "")).unwrap();

    assert_eq!(script.title_page.len(), 3);
}

/// A title page as Fade In builds it: empty paragraphs above, a marked title, a line of credit
/// without a mark, a marked author, the left block with copyright, draft and contact.
fn marked(mark: Option<&str>, align: Option<&str>, text: &str) -> String {
    let mark = mark
        .map(|m| format!(" bookmark=\"{m}\""))
        .unwrap_or_default();
    let align = align.map(|a| format!(" align=\"{a}\"")).unwrap_or_default();

    format!("<para{mark}><style basestyle=\"Normal Text\"{align}/><text>{text}</text></para>")
}

#[test]
fn a_title_page_with_marks_is_read_by_its_marks() {
    let title = [
        marked(None, None, ""),
        marked(None, None, ""),
        marked(Some("Title"), Some("center"), "DIE LAMPE"),
        marked(None, Some("center"), "Zweite Zeile"),
        marked(None, Some("center"), ""),
        marked(None, Some("center"), "eine Geschichte von"),
        marked(None, Some("center"), ""),
        marked(Some("Author"), Some("center"), "Erika Muster"),
        marked(None, Some("center"), ""),
        marked(None, Some("center"), "nach Walter"),
        marked(None, None, ""),
        marked(Some("Copyright"), Some("left"), "2026 Muster"),
        marked(None, None, ""),
        marked(Some("Draft"), Some("left"), "Fassung 3"),
        marked(None, None, ""),
        marked(Some("Contact"), Some("left"), "Erika Muster"),
        marked(None, Some("left"), "Weg 4"),
        marked(None, Some("left"), "Ort"),
    ]
    .concat();

    let (script, lost) = read_fadein(&doc(&title, "")).unwrap();

    let pair = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    assert_eq!(
        script.title_page,
        vec![
            pair("Title", "DIE LAMPE\nZweite Zeile"),
            pair("Credit", "eine Geschichte von"),
            pair("Author", "Erika Muster"),
            pair("Source", "nach Walter"),
            pair("Copyright", "2026 Muster"),
            pair("Draft date", "Fassung 3"),
            pair("Contact", "Erika Muster\nWeg 4\nOrt"),
        ]
    );
    assert_eq!((lost.title_lines, lost.marks), (0, 0));
}

#[test]
fn a_subtitle_is_the_next_line_of_the_title() {
    let title = [
        marked(Some("Title"), Some("center"), "HAUPT"),
        marked(None, Some("center"), ""),
        marked(Some("Subtitle"), Some("center"), "Neben"),
    ]
    .concat();

    let (script, _) = read_fadein(&doc(&title, "")).unwrap();

    assert_eq!(
        script.title_page,
        vec![("Title".to_owned(), "HAUPT\nNeben".to_owned())]
    );
}
