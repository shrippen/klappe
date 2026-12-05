//! The shot of a setup (LF-73): one choice for all takes of day + picture + setup, a plan
//! shot or free text; the later choice wins between devices.

use super::replicas::{base, join};
use super::*;

fn plan(id: &str, number: &str) -> Option<ShotRef> {
    Some(ShotRef {
        id: Some(id.to_string()),
        number: number.to_string(),
    })
}

fn free(text: &str) -> Option<ShotRef> {
    Some(ShotRef {
        id: None,
        number: text.to_string(),
    })
}

fn shot_of(sheet: &Sheet, day: Uuid, picture: &str, setup: &str) -> Option<ShotRef> {
    let id = SetupAnswers::make_id(day, picture, setup);
    sheet.setup(id).unwrap().shot.v.clone()
}

#[test]
fn shot_is_set_changed_and_cleared_for_the_setup() {
    let (mut rep, day, _) = base();
    let s = slate("12", "4", 1);

    rep.edit(30, |sheet, now| {
        sheet.set_shot(day, &s, plan("s12-4", "12.4"), now)
    })
    .unwrap();
    assert_eq!(shot_of(&rep.sheet, day, "12", "4"), plan("s12-4", "12.4"));

    rep.edit(31, |sheet, now| {
        sheet.set_shot(day, &s, free("Insert Tür"), now)
    })
    .unwrap();
    assert_eq!(shot_of(&rep.sheet, day, "12", "4"), free("Insert Tür"));

    rep.edit(32, |sheet, now| sheet.set_shot(day, &s, None, now))
        .unwrap();
    assert_eq!(shot_of(&rep.sheet, day, "12", "4"), None);
}

#[test]
fn shot_can_be_chosen_before_the_first_take() {
    let (mut rep, day, _) = base();

    rep.edit(30, |sheet, now| {
        sheet.set_shot(day, &slate("12", "5", 1), plan("s12-5", "12.5"), now)
    })
    .unwrap();

    assert_eq!(shot_of(&rep.sheet, day, "12", "5"), plan("s12-5", "12.5"));
}

#[test]
fn shot_of_an_unknown_day_is_refused() {
    let (mut rep, _, _) = base();

    let set = rep.edit(30, |sheet, now| {
        sheet.set_shot(Uuid::new_v4(), &slate("12", "4", 1), None, now)
    });

    assert!(matches!(set, Err(VfxError::NotFound { .. })));
}

#[test]
fn later_shot_wins_between_devices() {
    let (mut a, day, _) = base();
    let mut b = a.fork(2);
    let s = slate("12", "4", 1);

    a.edit(40, |sheet, now| {
        sheet.set_shot(day, &s, plan("s12-4", "12.4"), now)
    })
    .unwrap();
    b.edit(50, |sheet, now| {
        sheet.set_shot(day, &s, free("12.4 neu"), now)
    })
    .unwrap();
    let merged = join(&a.sheet, &b.sheet);

    assert_eq!(shot_of(&merged, day, "12", "4"), free("12.4 neu"));
}

#[test]
fn shot_choice_counts_for_the_highest_mark() {
    let (mut rep, day, _) = base();

    // A clock ahead: the choice is the latest change of the sheet.
    rep.edit(900, |sheet, now| {
        sheet.set_shot(day, &slate("12", "4", 1), plan("s12-4", "12.4"), now)
    })
    .unwrap();

    let id = SetupAnswers::make_id(day, "12", "4");
    assert_eq!(rep.sheet.high(), rep.sheet.setup(id).unwrap().shot.at);
}
