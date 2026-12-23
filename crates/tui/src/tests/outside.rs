//! The screenplay changed outside (the window beside the terminal): the editor follows while
//! untouched, a save asks when it changed both here and there.

use klappe_services::{Daylight, OnOutside, Session, WordList};

use super::support::*;
use super::*;

const BOOK: &str = "INT. A - TAG\n\nx";
const OTHER_BOOK: &str = "INT. A - TAG\n\nx\n\nVon draussen.\n";

/// What another program does: saves its own text of the screenplay.
fn change_outside(scratch: &Scratch) {
    let mut other = Session::open(&scratch.dir).unwrap_or_else(|e| unreachable!("{e}"));
    other.set_script_text(OTHER_BOOK);
    other
        .save_script(OnOutside::Overwrite)
        .unwrap_or_else(|e| unreachable!("{e}"));
}

/// An app with typed text, and the screenplay changed outside meanwhile, then Ctrl+S.
fn asked() -> (Scratch, App) {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    typed(&mut app, "neu ");
    change_outside(&scratch);
    ctrl(&mut app, 's');

    (scratch, app)
}

#[test]
fn a_save_asks_when_both_changed_the_screenplay() {
    let (scratch, mut app) = asked();

    assert_eq!(app.mode, Mode::Outside);
    assert_eq!(scratch.script(), OTHER_BOOK, "nothing was written");
    assert!(screen(&mut app, 100, 24).contains("Changed outside and here: Screenplay."));
}

#[test]
fn reload_takes_the_file_and_drops_the_typing_and_its_history() {
    let (_scratch, mut app) = asked();

    press(&mut app, KeyCode::Char('r'));

    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(app.text(), OTHER_BOOK);
    assert!(!app.is_modified());
    assert!(screen(&mut app, 100, 24).contains("Reloaded: Screenplay"));
    ctrl(&mut app, 'z');
    assert_eq!(app.text(), OTHER_BOOK, "the editor's history starts over");
}

#[test]
fn overwrite_writes_the_editor_text() {
    let (scratch, mut app) = asked();

    press(&mut app, KeyCode::Char('o'));

    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(scratch.script(), format!("neu {BOOK}"));
    assert!(!app.is_modified());
}

#[test]
fn escape_cancels_and_changes_nothing() {
    let (scratch, mut app) = asked();

    press(&mut app, KeyCode::Esc);

    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(scratch.script(), OTHER_BOOK);
    assert_eq!(app.text(), format!("neu {BOOK}"));
    assert!(app.is_modified());
}

#[test]
fn an_untouched_editor_follows_a_change_outside() {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    change_outside(&scratch);

    ctrl(&mut app, 's');

    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(app.text(), OTHER_BOOK);
    assert!(!app.is_modified());
    assert!(screen(&mut app, 100, 24).contains("Reloaded: Screenplay"));
    ctrl(&mut app, 'z');
    assert_eq!(app.text(), OTHER_BOOK);
}

/// Opens the numbering form and confirms it unchanged (Ctrl+N, Enter).
fn confirm_numbers(app: &mut App) {
    ctrl(app, 'n');
    press(app, KeyCode::Enter);
}

#[test]
fn a_writer_of_the_project_keeps_the_editor_in_step_with_a_change_outside() {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    change_outside(&scratch);

    confirm_numbers(&mut app);
    assert_eq!(app.text(), OTHER_BOOK);
    assert!(screen(&mut app, 100, 24).contains("Reloaded: Screenplay"));

    ctrl(&mut app, 's');
    assert_eq!(scratch.script(), OTHER_BOOK);
}

#[test]
fn a_writer_of_the_project_leaves_typing_to_the_question_of_the_save() {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    typed(&mut app, "neu ");
    change_outside(&scratch);

    confirm_numbers(&mut app);
    ctrl(&mut app, 's');

    assert_eq!(app.mode, Mode::Outside);
    assert_eq!(scratch.script(), OTHER_BOOK, "nothing was written");
    assert_eq!(app.text(), format!("neu {BOOK}"));
}

// Review #668: words added outside reread the untouched editor's book and its pages.
#[test]
fn words_changed_outside_reread_the_book() {
    let scratch = Scratch::new("INT. A - TAG\n\nx\n\nTRAUM HOF - VORABEND\n\ny\n");
    let mut app = scratch.app();
    let _ = screen(&mut app, 100, 24);
    assert_eq!(app.analysis.scenes.len(), 1);

    let mut other = Session::open(&scratch.dir).unwrap_or_else(|e| unreachable!("{e}"));
    other
        .add_word(WordList::Prefixes, "TRAUM", Daylight::Day)
        .unwrap_or_else(|e| unreachable!("{e}"));
    other
        .save(OnOutside::Overwrite)
        .unwrap_or_else(|e| unreachable!("{e}"));
    ctrl(&mut app, 's');
    let _ = screen(&mut app, 100, 24);

    assert_eq!(app.analysis.scenes.len(), 2);
    assert!(
        app.pages_wait(Instant::now()).is_some(),
        "the pages are due"
    );
}

// Review #668: capitals without `>` mark no transition; Enter breaks the line.
#[test]
fn enter_takes_no_unasked_transition() {
    let (_scratch, mut app) = app_with("INT. A - TAG\n\n");

    typed(&mut app, "ABBL");
    press(&mut app, KeyCode::Enter);

    assert!(app.text().contains("\nABBL\n"), "{:?}", app.text());
}

/// What a sync brings: an agency text beside another agency of the same person.
fn agency_back(scratch: &Scratch) {
    let write = |name, text| {
        std::fs::write(scratch.dir.join(name), text).unwrap_or_else(|e| unreachable!("{e}"));
    };
    write(
        "personen.toml",
        "[[person]]\nid = \"p1\"\nname = \"Ines\"\nagency = \"Nordlicht\"\n",
    );
    write(
        "kontakte.toml",
        "[[kontakt]]\nperson = \"p1\"\nagency = \"a1\"\n\n[[agentur]]\nid = \"a1\"\nname = \"Funke\"\n",
    );
}

/// `personen.toml` came back in the old form while typing: the save converts it and says that
/// the other agency was kept.
#[test]
fn a_save_tells_a_differing_agency() {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    typed(&mut app, "neu ");
    agency_back(&scratch);

    ctrl(&mut app, 's');

    let shown = screen(&mut app, 200, 24);
    assert!(shown.contains("Ines: the agency stays “Funke”"), "{shown}");
}

#[test]
fn a_taken_screenplay_and_a_differing_agency_are_both_told() {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    change_outside(&scratch);
    agency_back(&scratch);

    ctrl(&mut app, 's');

    let shown = screen(&mut app, 200, 24);
    assert!(shown.contains("Screenplay"), "{shown}");
    assert!(shown.contains("Ines: the agency stays “Funke”"), "{shown}");
}

#[test]
fn a_pdf_export_tells_a_differing_agency() {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    ctrl(&mut app, 'e');
    agency_back(&scratch);

    press(&mut app, KeyCode::Enter);

    let shown = screen(&mut app, 200, 24);
    assert!(shown.contains("PDF written"), "{shown}");
    assert!(shown.contains("Ines: the agency stays “Funke”"), "{shown}");
}

/// Nothing typed and the screenplay unchanged: "saved" must not replace what was converted.
#[test]
fn an_untouched_save_tells_a_differing_agency() {
    let scratch = Scratch::new(BOOK);
    let mut app = scratch.app();
    agency_back(&scratch);

    ctrl(&mut app, 's');

    let shown = screen(&mut app, 200, 24);
    assert!(shown.contains("Ines: the agency stays “Funke”"), "{shown}");
}
