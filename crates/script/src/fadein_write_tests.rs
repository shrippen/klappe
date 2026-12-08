use super::*;
use crate::PageSize;

const UUID: &str = "11111111-2222-3333-4444-555555555555";
const DRAFT: &str = "66666666-7777-8888-9999-000000000000";

const BOOK: &str = "Title: Nachtwache\nCredit: von\nAuthor: Ada Müller\nSource: nach Zeiten\n\
Draft date: 7.12.2026\nContact: Ada Müller\n  ada@example.org\n\n\
INT. GARTEN - TAG #12#\n\n= Elisabeth kommt an.\n\n\
Licht fällt *durch* **die** _Fenster_.\nZweite Zeile.\n\n\
ELISABETH (V.O.)\n(leise)\nDer Weg war vereist.\nUnd lang.\n\n\
ANNA\nLinks.\n\nBERT ^\nRechts.\n\nCARL\nAllein.\n\nCUT TO:\n\n> ENDE <\n";

fn write_book(text: &str) -> (String, FadeInWriteLoss) {
    write_fadein(&crate::parse(text), UUID, DRAFT, PageSize::A4)
}

#[test]
fn the_book_reads_back_as_it_was_written() {
    let script = crate::parse(BOOK);
    let (xml, loss) = write_fadein(&script, UUID, DRAFT, PageSize::A4);

    let (back, read_loss) = read_fadein(&xml).unwrap();

    assert!(loss.is_empty(), "{loss:?}");
    assert_eq!(read_loss, FadeInLoss::default());
    assert_eq!(back.elements, script.elements);
    assert_eq!(back.title_page, script.title_page);
}

#[test]
fn every_element_has_its_style() {
    let (xml, _) = write_book(BOOK);

    for style in [
        "Scene Heading",
        "Action",
        "Character",
        "Character - Left",
        "Parenthetical",
        "Dialogue",
        "Dialogue - Left",
        "Transition",
    ] {
        assert!(
            xml.contains(&format!("<style basestyle=\"{style}\"/>")),
            "{style}\n{xml}"
        );
    }
    assert!(xml.contains("number=\"12\""), "{xml}");
    assert!(xml.contains("synopsis=\"Elisabeth kommt an.\""), "{xml}");
    assert!(xml.contains("<text italic=\"1\">durch</text>"), "{xml}");
    assert!(xml.contains("<text bold=\"1\">die</text>"), "{xml}");
    assert!(
        xml.contains("<text underline=\"1\">Fenster</text>"),
        "{xml}"
    );
    assert!(xml.contains("<text>Der Weg war vereist.</text>"), "{xml}");
    assert!(xml.contains("<text>Und lang.</text>"), "{xml}");
}

#[test]
fn the_document_is_made_like_fade_ins() {
    let (xml, _) = write_book(BOOK);

    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"));
    assert!(xml.contains("<document type=\"Open Screenplay Format document\" version=\"50\">"));
    assert!(xml.contains(&format!("<info uuid=\"{UUID}\" draft_uuid=\"{DRAFT}\"")));
    assert!(xml.contains("<style name=\"Character - Left\" basestyle=\"Character\""));
    assert!(xml.contains("<character>ELISABETH</character>"), "{xml}");
}

#[test]
fn the_title_page_is_laid_out_as_a_sheet() {
    let (xml, _) = write_book(BOOK);

    assert!(
        xml.contains("<text underline=\"1\">Nachtwache</text>"),
        "{xml}"
    );
    assert!(xml.contains("<text>7.12.2026</text>"), "{xml}");
    assert_eq!(xml.matches("align=\"right\"").count(), 1, "{xml}");
    // Four centered fields and one centered line.
    assert_eq!(xml.matches("align=\"center\"").count(), 4 + 1, "{xml}");
}

#[test]
fn what_fade_in_has_no_place_for_is_counted() {
    let text = "Title: Nachtwache\nFormat: Kino\n\n[[Vorweg]]\n\nINT. HOF - TAG\n\n# Akt\n\n\
===\n\n~Lalala\n\nANNA\nHallo.\n";

    let (xml, loss) = write_book(text);

    assert_eq!(
        loss,
        FadeInWriteLoss {
            sections: 1,
            notes: 1,
            lyrics: 1,
            page_breaks: 1,
            title_fields: 1,
            ..Default::default()
        }
    );
    assert!(!xml.contains("Vorweg"), "{xml}");
    assert!(xml.contains("Lalala"), "{xml}");
}

#[test]
fn a_synopsis_with_no_paragraph_is_counted_and_two_join() {
    let (_, loss) = write_book("= Vorweg\n\nINT. HOF - TAG\n\n= Eins\n\n= Zwei\n");
    // One has no paragraph before it, one joins the one before it.
    assert_eq!(loss.synopses, 2);

    let (xml, _) = write_book("INT. HOF - TAG\n\n= Eins\n\n= Zwei\n");
    assert!(xml.contains("synopsis=\"Eins Zwei\""), "{xml}");
}

#[test]
fn umlauts_and_reserved_characters_are_masked() {
    let text =
        "Title: Müller & \"Söhne\" <1>\n\nINT. BÄR & CO. - TAG\n\nEr sagt: \"a < b\" & geht.\n";

    let (xml, _) = write_book(text);
    let (back, _) = read_fadein(&xml).unwrap();

    assert!(xml.contains("BÄR &amp; CO."), "{xml}");
    assert!(xml.contains("a &lt; b"), "{xml}");
    assert!(!xml.contains("& "), "{xml}");
    assert_eq!(back.elements, crate::parse(text).elements);
    assert_eq!(back.title_page[0].1, "Müller & \"Söhne\" <1>");
}

#[test]
fn a_book_without_a_title_page_has_none() {
    let (xml, _) = write_book("INT. HOF - TAG\n\nText.\n");

    assert!(!xml.contains("<titlepage"), "{xml}");
}

#[test]
fn both_voices_of_a_dual_dialogue_are_columns() {
    let text = "INT. HOF - TAG\n\nANNA\n(leise)\nLinks.\n\nBERT ^\n(laut)\nRechts.\n";
    let script = crate::parse(text);

    let (xml, _) = write_fadein(&script, UUID, DRAFT, PageSize::A4);
    let (back, loss) = read_fadein(&xml).unwrap();

    for style in [
        "Character - Left",
        "Dialogue - Left",
        "Parenthetical - Left",
        "Character - Right",
        "Dialogue - Right",
        "Parenthetical - Right",
    ] {
        assert!(
            xml.contains(&format!("<style basestyle=\"{style}\"/>")),
            "{style}\n{xml}"
        );
    }
    assert_eq!(back.elements, script.elements);
    assert_eq!(loss, FadeInLoss::default());
    for (side, column) in [("Left", "1"), ("Right", "2")] {
        for kind in ["Character", "Dialogue", "Parenthetical"] {
            let def = format!("<style name=\"{kind} - {side}\"");
            let line = xml.lines().find(|l| l.contains(&def)).unwrap();
            assert!(line.contains(&format!("column=\"{column}\"")), "{line}");
        }
    }
}

#[test]
fn the_document_is_version_50() {
    let (xml, _) = write_book(BOOK);

    assert!(xml.contains("version=\"50\""), "{xml}");
}

#[test]
fn a_title_page_with_many_lines_and_gaps_reads_back() {
    let text =
        "Title:\n    Erste Zeile\n    Zweite Zeile\nCredit: von\nAuthor: Ada\nSource: Buch\n\
Draft date: 7.12.2026\nContact: Ada\n  ada@example.org\n\nINT. HOF - TAG\n";
    let script = crate::parse(text);

    let (xml, _) = write_fadein(&script, UUID, DRAFT, PageSize::A4);
    let (back, _) = read_fadein(&xml).unwrap();

    assert_eq!(back.title_page, script.title_page);
}

#[test]
fn title_fields_are_written_in_the_order_of_the_sheet() {
    let text = "Author: Ada\nCredit: von\nTitle: Nachtwache\n\nINT. HOF - TAG\n";
    let script = crate::parse(text);

    let (xml, _) = write_fadein(&script, UUID, DRAFT, PageSize::A4);
    let (back, _) = read_fadein(&xml).unwrap();

    let pair = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    assert_eq!(
        back.title_page,
        [
            pair("Title", "Nachtwache"),
            pair("Credit", "von"),
            pair("Author", "Ada")
        ]
    );
}

#[test]
fn title_pages_with_gaps_read_back() {
    for text in [
        "Title: T\nAuthor: Ada\n\nINT. HOF - TAG\n",
        "Title: T\nAuthor: Ada\nSource: Buch\n\nINT. HOF - TAG\n",
        "Title: T\nCredit: von\nSource: Buch\n\nINT. HOF - TAG\n",
        "Credit: von\nAuthor: Ada\n\nINT. HOF - TAG\n",
        "Title:\n    Erste Zeile\n    Zweite Zeile\nAuthor: Ada\nContact: Ada\n  Gasse 1\n  Berlin\n\nINT. HOF - TAG\n",
        "Title: T\nCopyright: 2026 Ada\nDraft date: 7.12.2026\n\nINT. HOF - TAG\n",
    ] {
        let script = crate::parse(text);

        let (xml, loss) = write_fadein(&script, UUID, DRAFT, PageSize::A4);
        let (back, _) = read_fadein(&xml).unwrap();

        assert_eq!(back.title_page, script.title_page, "{text}\n{xml}");
        assert!(loss.is_empty(), "{loss:?}");
    }
}

#[test]
fn the_title_page_has_the_marks_of_fade_in() {
    let (xml, _) = write_book(BOOK);

    for mark in ["Title", "Author", "Draft", "Contact"] {
        assert!(
            xml.contains(&format!("<para bookmark=\"{mark}\">")),
            "{mark}\n{xml}"
        );
    }
    // Credit and source are centered lines without a mark; the date stands at the left.
    assert!(!xml.contains("bookmark=\"Credit\"") && !xml.contains("bookmark=\"Source\""));
    assert!(
        xml.contains(
            "<para bookmark=\"Draft\">\n\t\t\t<style basestyle=\"Normal Text\" align=\"left\"/>"
        ),
        "{xml}"
    );
}

#[test]
fn a_key_is_known_as_the_form_knows_it() {
    let (xml, loss) = write_book("Title: T\nDraftDate: 1.1.2026\n\nINT. HOF - TAG\n");

    assert_eq!(loss.title_fields, 0);
    assert!(xml.contains("<para bookmark=\"Draft\">"), "{xml}");
}

#[test]
fn a_second_voice_without_a_first_is_counted() {
    let (_, loss) = write_book("INT. HOF - TAG\n\nBERT ^\nRechts.\n");

    assert_eq!(loss.dual_voices, 1);
    let (_, whole) = write_book("INT. HOF - TAG\n\nANNA\nLinks.\n\nBERT ^\nRechts.\n");
    assert_eq!(whole.dual_voices, 0);
}

#[test]
fn joined_synopses_are_counted() {
    let (_, loss) = write_book("INT. HOF - TAG\n\n= Eins\n\n= Zwei\n");

    assert_eq!(loss.synopses, 1);
}

#[test]
fn the_paper_of_the_project_is_the_paper_of_the_file() {
    let script = crate::parse("INT. HOF - TAG\n");

    let (a4, _) = write_fadein(&script, UUID, DRAFT, PageSize::A4);
    let (letter, _) = write_fadein(&script, UUID, DRAFT, PageSize::Letter);

    assert!(
        a4.contains("page_width=\"2100\" page_height=\"2970\""),
        "{a4}"
    );
    assert!(
        letter.contains("page_width=\"2159\" page_height=\"2794\""),
        "{letter}"
    );
}

#[test]
fn notes_stand_at_their_paragraph() {
    let text = "INT. HOF - TAG\n\n[[Regie]]\n\nEr geht [[leise]] fort.[[Und?]][[Nochmal]]\n\n\
ANNA\nHallo [[laut]].\n";

    let (xml, loss) = write_book(text);

    assert!(loss.is_empty(), "{loss:?}");
    assert!(xml.contains("note=\"Regie\""), "{xml}");
    assert!(xml.contains("note=\"leise Und? Nochmal\""), "{xml}");
    assert!(xml.contains("note=\"laut\""), "{xml}");
    assert!(xml.contains("<text>Er geht fort.</text>"), "{xml}");
    assert!(!xml.contains("[["), "{xml}");
}

#[test]
fn notes_come_back_behind_their_paragraph() {
    let text = "INT. HOF - TAG\n\n= Ankunft.\n\n[[Regie]]\n\nEr geht [[leise]] fort.\n\n\
ANNA\nHallo [[laut]].\n\nCUT TO:\n";
    let (xml, loss) = write_book(text);

    let (back, read_loss) = read_fadein(&xml).unwrap();

    assert!(loss.is_empty(), "{loss:?}");
    assert_eq!(read_loss, FadeInLoss::default());
    // A note inside a line comes back as a note on a line of its own behind the paragraph;
    // one inside a speech block waits for the block's end.
    let note = |text: &str| Element::Note(text.to_owned());
    assert_eq!(
        back.elements[1..],
        [
            Element::Synopsis("Ankunft.".to_owned()),
            note("Regie"),
            Element::Action("Er geht fort.".to_owned()),
            note("leise"),
            Element::Character {
                name: "ANNA".to_owned(),
                extension: None,
                dual: false
            },
            Element::Dialogue("Hallo .".to_owned()),
            note("laut"),
            Element::Transition("CUT TO:".to_owned()),
        ]
    );
}

#[test]
fn numbered_scenes_switch_the_numbering_on() {
    let (xml, _) = write_book("INT. HOF - TAG #12#\n\nEr geht.\n");

    let heading = xml
        .lines()
        .find(|l| l.contains("<style name=\"Scene Heading\""))
        .unwrap();
    for attr in [
        "numbering=\"true\"",
        "number_locked=\"false\"",
        "use_base_numbering=\"false\"",
        "autoomit=\"false\"",
        "number_skip_io=\"false\"",
        "number_mode=\"1AB\"",
        "omitted_text=\"OMITTED\"",
        "number_start=\"1\"",
        "number_format=\"#\"",
        "number_reset_after=\"0\"",
        "number_position=\"3\"",
    ] {
        assert!(heading.contains(attr), "{attr}\n{heading}");
    }
    assert_eq!(xml.matches(" numbering=").count(), 1, "{xml}");

    let (xml, _) = write_book("INT. HOF - TAG\n\nEr geht.\n");
    assert!(!xml.contains("numbering"), "{xml}");
}

#[test]
fn a_note_leaves_one_space_where_it_stood_between_two() {
    let text = "INT. HOF - TAG\n\nJonas [[zittert]] nickt ein.\n[[Anfang]] Zweite. [[Ende]]\n\
Dritte [[a]][[b]] Zeile.\n";

    let (xml, _) = write_book(text);

    assert!(
        xml.contains("<text>Jonas nickt ein.\nZweite.\nDritte Zeile.</text>"),
        "{xml}"
    );
}

#[test]
fn notes_with_a_space_between_leave_one_gap() {
    let text = "INT. HOF - TAG\n\nEr [[a]] [[b]] geht.\n[[c]] [[d]] Dann.\nEr geht [[e]] [[f]]\n";

    let (xml, _) = write_book(text);

    assert!(
        xml.contains("<text>Er geht.\nDann.\nEr geht</text>"),
        "{xml}"
    );
    assert!(xml.contains("note=\"a b c d e f\""), "{xml}");
}

#[test]
fn fdx_drops_the_same_gaps() {
    let mut notes = 0;

    let runs = crate::paragraphs::style_runs("Er [[a]] [[b]] geht.", &mut notes);

    assert_eq!(notes, 2);
    assert_eq!(runs[0].1, "Er geht.");
}

#[test]
fn notes_in_a_heading_cue_or_transition_are_the_paragraphs_note() {
    let text = "INT. HOF - TAG [[im Kopf]]\n\nANNA [[Stimme]]\nHallo.\n\nCUT TO: [[hart]]\n";

    let (xml, loss) = write_book(text);

    assert!(loss.is_empty(), "{loss:?}");
    assert!(!xml.contains("[["), "{xml}");
    for note in ["im Kopf", "Stimme", "hart"] {
        assert!(xml.contains(&format!("note=\"{note}\"")), "{note}\n{xml}");
    }
    assert!(xml.contains("<text>INT. HOF - TAG</text>"), "{xml}");
    assert!(xml.contains("<text>CUT TO:</text>"), "{xml}");
}
