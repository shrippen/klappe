//! The names of days (LF-04) and the join of two devices' lists of sheets (LF-61).

use super::replicas::*;
use super::*;

/// `merge_sheets(a, b)`, checked to be the same as `merge_sheets(b, a)`.
fn join_lists(a: &[Sheet], b: &[Sheet]) -> Vec<Sheet> {
    let ab = merge_sheets(a, b);
    let ba = merge_sheets(b, a);

    assert_eq!(ab, ba, "merge_sheets is not commutative");

    ab
}

#[test]
fn a_day_of_a_name_in_use_is_not_added_but_offered() {
    let mut sheet = new_sheet();
    let first = sheet.add_day("DT05", at(STAMP_A)).unwrap();

    let again = sheet.add_day("  dt05", at(STAMP_A)).unwrap();

    assert!(first.is_new());
    assert_eq!(again, Added::Existing(first.id()));
    assert_eq!(sheet.days.len(), 1);
    assert_eq!(sheet.days[0].name.v, "DT05");
}

#[test]
fn the_name_of_a_deleted_day_is_free_and_another_sheet_does_not_count() {
    let mut sheet = new_sheet();
    let old = sheet.add_day("DT05", at(STAMP_A)).unwrap().id();
    sheet.remove(EntityKind::Day, old, at(STAMP_A)).unwrap();

    let again = sheet.add_day("DT05", at(STAMP_A)).unwrap();
    let mut other = new_sheet();

    assert!(again.is_new());
    assert!(other.add_day("DT05", at(STAMP_A)).unwrap().is_new());
}

#[test]
fn a_name_is_stored_without_edge_spaces() {
    let mut sheet = new_sheet();

    sheet.add_day("  DT05 ", at(STAMP_A)).unwrap();

    assert_eq!(sheet.days[0].name.v, "DT05");
}

/// Device 1 has P and Q, device 2 has Q (changed) and R, device 3 has P (changed); with the
/// id of Q.
fn three_devices() -> ([Vec<Sheet>; 3], Uuid) {
    let p = new_sheet();
    let q = new_sheet();
    let r = new_sheet();
    let shared = q.id;

    let mut a = Rep::new(1, q.clone());
    a.edit(10, |s, now| s.add_day("DT01", now).unwrap());
    let mut b = Rep::new(2, q);
    b.edit(11, |s, now| s.add_day("DT02", now).unwrap());
    let mut c = Rep::new(3, p.clone());
    c.edit(12, |s, now| s.add_day("DT03", now).unwrap());

    ([vec![p, a.sheet], vec![b.sheet, r], vec![c.sheet]], shared)
}

#[test]
fn the_join_of_sheet_lists_is_commutative_idempotent_and_associative() {
    let ([a, b, c], _) = three_devices();

    assert_eq!(join_lists(&a, &a), a);
    assert_eq!(join_lists(&join_lists(&a, &b), &b), join_lists(&a, &b));
    assert_eq!(
        join_lists(&join_lists(&a, &b), &c),
        join_lists(&a, &join_lists(&b, &c))
    );
}

#[test]
fn sheets_of_different_ids_are_both_kept() {
    let (a, b) = (vec![new_sheet()], vec![new_sheet()]);

    let merged = join_lists(&a, &b);

    assert_eq!(merged.len(), 2);
    assert_ne!(merged[0].id, merged[1].id);
}

#[test]
fn a_sheet_in_both_lists_is_joined_by_its_id() {
    let ([a, b, _], q) = three_devices();

    let merged = join_lists(&a, &b);

    assert_eq!(merged.len(), 3);
    let q = merged.iter().find(|s| s.id == q).unwrap();
    assert_eq!(q.live_days().len(), 2);
}

#[test]
fn a_new_sheet_is_above_nothing_and_its_marks_count_in_high() {
    let now = at(STAMP_A);
    let mut sheet = Sheet::new(now);

    assert_eq!(sheet.high(), now.mark);

    let later = at(STAMP_A);
    sheet.add_lens("24 mm", later);

    assert_eq!(sheet.high(), later.mark);
}

#[test]
fn an_empty_name_is_refused_for_a_day() {
    let mut sheet = new_sheet();
    let day = sheet.add_day("DT05", at(STAMP_A)).unwrap().id();

    assert!(matches!(
        sheet.add_day("  ", at(STAMP_A)),
        Err(VfxError::Set(SetError::EmptyName))
    ));
    assert!(matches!(
        sheet.edit_day(day, " \t", date(2026, 12, 3), at(STAMP_A)),
        Err(VfxError::Set(SetError::EmptyName))
    ));

    assert_eq!(sheet.days.len(), 1);
    assert_eq!(sheet.days[0].name.v, "DT05");
}

#[test]
fn a_new_day_is_offered_the_next_name() {
    let mut sheet = new_sheet();
    assert_eq!(sheet.propose_day(), "DT01", "no day yet");

    for (made, offered) in [
        ("DT05", "DT06"),
        ("Tag 9", "Tag 10"),
        ("DT099", "DT100"),
        ("Nacht", ""),
        ("DT18446744073709551615", ""),
    ] {
        sheet.add_day(made, at(STAMP_A)).unwrap();
        assert_eq!(sheet.propose_day(), offered, "after {made}");
    }
}

#[test]
fn a_project_counts_on_from_its_first_day_name() {
    let mut sheet = new_sheet();
    sheet.settings.v.first_day = "Tag 01".to_string();
    assert_eq!(sheet.propose_day(), "Tag 01");

    sheet.add_day("Tag 01", at(STAMP_A)).unwrap();
    assert_eq!(sheet.propose_day(), "Tag 02");
}
