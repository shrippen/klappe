//! The splat of a take (LF-17): proposed when the take is made, changeable, also to none; a
//! deleted splat reads as none; the later choice wins between devices.

use super::replicas::{base, join};
use super::*;

fn splat_of(sheet: &Sheet, take: Uuid) -> Option<Uuid> {
    sheet.take_splat(sheet.take(take).unwrap()).map(|s| s.id)
}

#[test]
fn take_starts_with_the_last_splat_before_it() {
    let (mut rep, day, first) = base();
    let s1 = rep.edit(30, |s, now| s.add_splat(day, now).unwrap());
    let s2 = rep.edit(40, |s, now| s.add_splat(day, now).unwrap());

    let take = rep.take(50, day, slate("12", "5", 1));
    rep.edit(60, |s, now| s.add_splat(day, now).unwrap());

    assert_eq!(splat_of(&rep.sheet, first), None, "made before any splat");
    assert_eq!(splat_of(&rep.sheet, take), Some(s2));
    assert_ne!(Some(s1), Some(s2));
}

#[test]
fn splat_is_changed_and_cleared() {
    let (mut rep, day, take) = base();
    let s1 = rep.edit(30, |s, now| s.add_splat(day, now).unwrap());

    rep.edit(31, |s, now| s.set_take_splat(take, Some(s1), now))
        .unwrap();
    assert_eq!(splat_of(&rep.sheet, take), Some(s1));

    rep.edit(32, |s, now| s.set_take_splat(take, None, now))
        .unwrap();
    assert_eq!(splat_of(&rep.sheet, take), None);
}

#[test]
fn splat_of_another_day_is_refused() {
    let (mut rep, _, take) = base();
    let other = rep.edit(30, |s, now| s.add_day("DT06", now).unwrap().id());
    let foreign = rep.edit(31, |s, now| s.add_splat(other, now).unwrap());

    let set = rep.edit(32, |s, now| s.set_take_splat(take, Some(foreign), now));

    assert!(matches!(set, Err(VfxError::NotFound { kind: "splat", .. })));
    assert_eq!(splat_of(&rep.sheet, take), None);
}

#[test]
fn deleted_splat_reads_as_none() {
    let (mut rep, day, _) = base();
    let s1 = rep.edit(30, |s, now| s.add_splat(day, now).unwrap());
    let take = rep.take(40, day, slate("12", "5", 1));

    rep.edit(50, |s, now| s.remove(EntityKind::Splat, s1, now))
        .unwrap();

    assert_eq!(splat_of(&rep.sheet, take), None);
    assert_eq!(
        rep.sheet.take(take).unwrap().splat.v,
        Some(s1),
        "the id stays"
    );
}

#[test]
fn later_choice_wins_between_devices() {
    let (mut a, day, take) = base();
    let s1 = a.edit(30, |s, now| s.add_splat(day, now).unwrap());
    let s2 = a.edit(31, |s, now| s.add_splat(day, now).unwrap());
    let mut b = a.fork(2);

    a.edit(40, |s, now| s.set_take_splat(take, Some(s1), now))
        .unwrap();
    b.edit(41, |s, now| s.set_take_splat(take, Some(s2), now))
        .unwrap();

    assert_eq!(splat_of(&join(&a.sheet, &b.sheet), take), Some(s2));
}

#[test]
fn splats_of_the_same_time_propose_the_one_made_last() {
    // The ids are random: many rounds, so an order by id would fail almost surely.
    for _ in 0..32 {
        let (mut rep, day, _) = base();
        let first = rep.edit(30, |s, now| s.add_splat(day, now).unwrap());
        let last = rep.edit(40, |s, now| s.add_splat(day, now).unwrap());
        let same = rep.sheet.splat(first).unwrap().time.v;
        let edit = SplatEdit {
            time: Some(same),
            ..SplatEdit::default()
        };
        rep.edit(41, |s, now| s.edit_splat(last, edit, now))
            .unwrap();

        let take = rep.take(50, day, slate("12", "5", 1));

        assert_eq!(splat_of(&rep.sheet, take), Some(last));
    }
}

#[test]
fn splat_choice_counts_for_the_highest_mark() {
    let (mut rep, day, take) = base();
    let s1 = rep.edit(30, |s, now| s.add_splat(day, now).unwrap());

    // A clock ahead: the choice is the latest change of the sheet.
    rep.edit(900, |s, now| s.set_take_splat(take, Some(s1), now))
        .unwrap();

    let chosen = rep.sheet.take(take).unwrap().splat.at;
    assert_eq!(rep.sheet.high(), chosen);
}
