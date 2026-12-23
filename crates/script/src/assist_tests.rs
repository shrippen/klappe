//! The suggestions of `assist.rs`.

use super::*;
use crate::flow::{Gap, Slot};
use crate::parse_located;

fn vocab(text: &str) -> Vocabulary {
    Vocabulary::from_located(&parse_located(text))
}

const SAMPLE: &str = "INT. KÜCHE - TAG\n\nA.\n\nANNA\nHi.\n\nBEN\nHo.\n\nANNA\nNa.\n\nEXT. HOF - NACHT\n\nCARL\nHm.\n\nINT. KÜCHE - NACHT\n\nB.\n";

#[test]
fn context_follows_slot() {
    assert_eq!(Context::of_slot(Some(Slot::Heading)), Context::Heading);
    assert_eq!(Context::of_slot(Some(Slot::Character)), Context::Cue);
    assert_eq!(Context::of_slot(Some(Slot::Dialogue)), Context::Line);
    assert_eq!(Context::of_slot(None), Context::Line);
}

#[test]
fn open_line_is_its_slot() {
    let open = Some(Slot::Character);
    assert_eq!(line_slot(TextKind::Blank, open, "AN"), open);
    assert_eq!(line_slot(TextKind::Action, open, "AN"), open);
    assert_eq!(
        line_slot(TextKind::Dialogue, open, "AN"),
        Some(Slot::Dialogue)
    );
    assert_eq!(line_slot(TextKind::Blank, None, ""), None);
    assert_eq!(line_slot(TextKind::Action, None, "x"), Some(Slot::Action));
}

#[test]
fn open_heading_needs_heading_look() {
    let open = Some(Slot::Heading);
    assert_eq!(line_slot(TextKind::Blank, open, "IN"), open);
    assert_eq!(line_slot(TextKind::Blank, open, "Es regnet"), None);
    assert_eq!(
        line_slot(TextKind::Action, open, "Es regnet"),
        Some(Slot::Action)
    );
}

#[test]
fn next_after_stage() {
    let heading = (Slot::Action, Gap::Blank);
    let cue = (Slot::Dialogue, Gap::None);
    assert_eq!(Stage::Time.next_element(), heading);
    assert_eq!(Stage::Name.next_element(), cue);
    assert_eq!(Stage::Extension.next_element(), cue);
}

fn options(v: &Vocabulary, line: &str, ctx: Context) -> Vec<String> {
    suggest(v, line, 99, ctx)
        .map(|s| s.options)
        .unwrap_or_default()
}

#[test]
fn names_come_most_frequent_first() {
    let v = vocab(SAMPLE);

    assert_eq!(v.characters(), ["ANNA", "BEN", "CARL"]);
    assert_eq!(v.locations(), ["KÜCHE", "HOF"]);
    assert_eq!(options(&v, "", Context::Cue), ["ANNA"]);
    assert_eq!(options(&v, "B", Context::Cue), ["BEN"]);
    assert_eq!(options(&v, "@c", Context::Line), ["CARL"]);
}

#[test]
fn a_cue_prefix_finds_the_spelling_it_starts() {
    let v = vocab("WEIẞ\nx\n\nWEISS\ny\n\nANNA\nz\n");

    assert_eq!(options(&v, "WEIS", Context::Cue), ["WEISS"]);
}

#[test]
fn a_cue_prefix_offers_one_entry_per_character() {
    let v = vocab("WEIẞ\nx\n\nWEISS\ny\n\nANNA\nz\n");

    assert_eq!(options(&v, "WEI", Context::Cue), ["WEIẞ"]);
}

#[test]
fn an_empty_cue_proposes_the_other_speaker() {
    let v = vocab("A\n\nANNA\nx\n\nBEN\ny\n");

    assert_eq!(v.other_speaker(99), Some("ANNA"));
    assert_eq!(options(&v, "", Context::Cue), ["ANNA"]);
    // Above the second cue only one has spoken.
    assert_eq!(v.other_speaker(5), None);
}

#[test]
fn the_other_speaker_skips_repeats() {
    let v = vocab("ANNA\nx\n\nBEN\ny\n\nBEN\nz\n");

    assert_eq!(v.other_speaker(99), Some("ANNA"));
}

#[test]
fn the_line_being_typed_does_not_suggest_itself() {
    // Line 4 is the cue being typed; it is a cue already, with its dialogue below.
    let v = vocab("INT. KÜ\n\nx\n\nAN\nHi.\n\nANNA\nHo.\n");

    assert_eq!(options_at(&v, "AN", 4, Context::Cue), ["ANNA"]);
    assert_eq!(
        options_at(&v, "INT. KÜ", 0, Context::Heading),
        Vec::<String>::new()
    );

    let v = vocab("INT. KÜCHE\n\nx\n\nINT. KÜ\n\ny\n");
    assert_eq!(options_at(&v, "INT. KÜ", 4, Context::Heading), ["KÜCHE - "]);
}

fn options_at(v: &Vocabulary, line: &str, at: usize, ctx: Context) -> Vec<String> {
    suggest(v, line, at, ctx)
        .map(|s| s.options)
        .unwrap_or_default()
}

#[test]
fn an_exact_name_offers_nothing() {
    let v = vocab(SAMPLE);

    assert!(options(&v, "ANNA", Context::Cue).is_empty());
    assert_eq!(options(&v, "AN", Context::Cue), ["ANNA"]);
}

#[test]
fn extensions_follow_an_open_parenthesis() {
    let v = vocab(SAMPLE);
    let s = suggest(&v, "ANNA (v", 0, Context::Cue);

    assert_eq!(s.as_ref().map(|s| s.stage), Some(Stage::Extension));
    assert_eq!(s.as_ref().map(|s| s.from), Some(5));
    assert_eq!(s.map(|s| s.options), Some(vec!["(V.O.)".to_string()]));
    assert!(options(&v, "ANNA (", Context::Cue).contains(&"(CONT'D)".to_string()));
    assert!(options(&v, "ANNA (OFF)", Context::Cue).is_empty());
}

#[test]
fn prefixes_complete_with_a_space() {
    let v = vocab(SAMPLE);

    assert_eq!(options(&v, "IN", Context::Heading), ["INT. ", "INT./EXT. "]);
    assert_eq!(options(&v, "e", Context::Heading), ["EXT. ", "EST. "]);
    assert_eq!(
        options(&v, ".inn", Context::Heading),
        [".INNEN ", ".INNEN/AUSSEN "]
    );
    assert!(options(&v, "", Context::Heading).len() >= 5);
}

#[test]
fn only_an_exterior_heading_is_outdoor() {
    for (heading, outdoor) in [
        ("EXT. HOF - NACHT", true),
        ("ext. hof", true),
        ("AUSSEN WIESE - TAG", true),
        ("AUẞEN WIESE - TAG", true),
        ("INT. SÄNGERSAAL - TAG", false),
        ("INNEN KÜCHE", false),
        ("INT./EXT. AUTO", false),
        ("INNEN/AUSSEN AUTO", false),
        ("EST. BURG - TAG", false),
        (".WALD", false),
    ] {
        assert_eq!(heading_outdoor(heading), outdoor, "{heading}");
    }
}

#[test]
fn a_heading_names_its_place() {
    for (heading, place) in [
        ("INT. SÄNGERSAAL – TAG", "SÄNGERSAAL"),
        ("EXT. BURG - HOF - NACHT", "BURG - HOF"),
        ("INNEN KÜCHE - DAY", "KÜCHE"),
        (".WALD", "WALD"),
        ("INT./EXT. AUTO", "AUTO"),
        ("AUẞEN WIESE - TAG", "WIESE"),
        ("AUSSEN WIESE - TAG", "WIESE"),
    ] {
        assert_eq!(heading_place(heading), place, "{heading}");
    }
}

#[test]
fn locations_then_times() {
    let v = vocab(SAMPLE);
    let s = suggest(&v, "INT. kü", 0, Context::Heading);

    assert_eq!(s.as_ref().map(|s| s.stage), Some(Stage::Location));
    assert_eq!(s.as_ref().map(|s| s.from), Some(5));
    assert_eq!(s.map(|s| s.options), Some(vec!["KÜCHE - ".to_string()]));

    let s = suggest(&v, "INT. KÜCHE - N", 0, Context::Heading);
    assert_eq!(s.as_ref().map(|s| s.stage), Some(Stage::Time));
    assert_eq!(s.as_ref().map(|s| s.from), Some(13));
    // The script's own times first, then German, then English.
    assert_eq!(
        s.map(|s| s.options),
        Some(vec!["NACHT".to_string(), "NIGHT".to_string()])
    );
}

#[test]
fn every_time_of_day_is_offered_after_the_dash() {
    let v = Vocabulary::default();
    let all = options(&v, "INT. X – ", Context::Heading);

    assert_eq!(all.first().map(String::as_str), Some("TAG"));
    assert!(all.contains(&"CONTINUOUS".to_string()));
    assert!(options(&v, "INT. X – TAG", Context::Heading).is_empty());
}

#[test]
fn a_plain_line_gets_suggestions_only_when_it_became_a_heading_or_cue() {
    let v = vocab(SAMPLE);

    assert!(options(&v, "Anna geht", Context::Line).is_empty());
    assert!(options(&v, "Ein Tag", Context::Line).is_empty());
    assert_eq!(options(&v, "int. h", Context::Line), ["HOF - "]);
    assert_eq!(options(&v, "@b", Context::Line), ["BEN"]);
    assert!(options(&v, "INT. KÜCHE #3#", Context::Line).is_empty());
    assert!(options(&v, "...und", Context::Line).is_empty());
}

#[test]
fn a_pending_heading_with_prose_is_no_heading() {
    assert!(heading_like(""));
    assert!(heading_like("IN"));
    assert!(!heading_like("Sie g"));
    assert!(!heading_like("INT. GARTEN - TAG"));
}

#[test]
fn plain_lines_cannot_suggest() {
    assert!(!can_suggest("Sie geht.", Context::Line));
    assert!(can_suggest("@an", Context::Line));
    assert!(can_suggest("INT. K", Context::Line));
    assert!(can_suggest("x", Context::Cue));
}

#[test]
fn the_enter_and_tab_table_of_fade_in() {
    use Gap::{Blank, None as Close};
    use Slot::*;

    for (slot, enter, tab) in [
        (Heading, (Action, Blank), None),
        (Action, (Action, Blank), Some(Character)),
        (Character, (Dialogue, Close), Some(Action)),
        (Parenthetical, (Dialogue, Close), Some(Dialogue)),
        (Dialogue, (Action, Blank), Some(Parenthetical)),
        (Transition, (Heading, Blank), None),
    ] {
        assert_eq!(slot.after_enter(), enter, "{slot:?}");
        assert_eq!(slot.on_tab(), tab, "{slot:?}");
    }
}

#[test]
fn slots_of_elements() {
    let els = crate::parse("INT. A\n\nx\n\nCUT TO:\n\nB\n(c)\nd\n").elements;
    let slots: Vec<_> = els.iter().map(Slot::of).collect();

    assert_eq!(
        slots,
        [
            Some(Slot::Heading),
            Some(Slot::Action),
            Some(Slot::Transition),
            Some(Slot::Character),
            Some(Slot::Parenthetical),
            Some(Slot::Dialogue),
        ]
    );
    assert_eq!(Slot::of(&Element::PageBreak), None);
}

#[test]
fn one_character_is_listed_once_whatever_its_eszett() {
    let v = vocab("WEISS\nx\n\nWEIẞ\ny\n\n@Weiß\nz\n\nBEN\nw\n");

    assert_eq!(v.characters(), ["WEISS", "BEN"]);
}

#[test]
fn the_other_speaker_is_found_with_unicode_case() {
    let v = vocab("ÄRZTIN\nx\n\nBEN\ny\n\n@ärztin\nz\n");

    assert_eq!(v.other_speaker(99), Some("BEN"));
    let v = vocab("BEN\nx\n\nÄRZTIN\ny\n\n@ärztin\nz\n");
    assert_eq!(v.other_speaker(99), Some("BEN"));
}

#[test]
fn forced_german_headings_give_their_place() {
    let v = vocab(".INNEN KÜCHE - TAG\n\nx\n\n.AUSSEN/INNEN HOF - NACHT\n\ny\n\n.INNEN/AUSSEN BAD\n\nz\n\n.GARTEN - TAG\n\nw\n");

    assert_eq!(v.locations(), ["KÜCHE", "HOF", "BAD", "GARTEN"]);
    assert_eq!(options(&v, ".innen k", Context::Line), ["KÜCHE - "]);
    assert_eq!(options(&v, ".innen ", Context::Heading).len(), 4);
}
