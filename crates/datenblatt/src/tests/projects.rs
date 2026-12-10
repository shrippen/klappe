//! Several projects on a device: the name rule (LF-04), deleting a project (LF-63) and the
//! join of two devices' lists (LF-61).

use super::replicas::*;
use super::*;

/// `merge_projects(a, b)`, checked to be the same as `merge_projects(b, a)`.
fn join_lists(a: &[Sheet], b: &[Sheet]) -> Vec<Sheet> {
    let ab = merge_projects(a, b);
    let ba = merge_projects(b, a);

    assert_eq!(ab, ba, "merge_projects is not commutative");

    ab
}

#[test]
fn names_are_the_same_without_edge_spaces_and_case() {
    assert!(same_name("DT05", " dt05 "));
    assert!(same_name("Mythos Wartburg", "mythos wartburg"));
    assert!(same_name("Ärger", "äRGER"));
    assert!(!same_name("DT05", "DT 05"));
    assert!(!same_name("DT05", "DT06"));
}

#[test]
fn a_day_of_a_name_in_use_is_not_added_but_offered() {
    let mut sheet = new_sheet("P");
    let first = sheet.add_day("DT05", at(STAMP_A)).unwrap();

    let again = sheet.add_day("  dt05", at(STAMP_A)).unwrap();

    assert!(first.is_new());
    assert_eq!(again, Added::Existing(first.id()));
    assert_eq!(sheet.days.len(), 1);
    assert_eq!(sheet.days[0].name.v, "DT05");
}

#[test]
fn the_name_of_a_deleted_day_is_free_and_another_project_does_not_count() {
    let mut sheet = new_sheet("P");
    let old = sheet.add_day("DT05", at(STAMP_A)).unwrap().id();
    sheet.remove(EntityKind::Day, old, at(STAMP_A)).unwrap();

    let again = sheet.add_day("DT05", at(STAMP_A)).unwrap();
    let mut other = new_sheet("Q");

    assert!(again.is_new());
    assert!(other.add_day("DT05", at(STAMP_A)).unwrap().is_new());
}

#[test]
fn a_name_is_stored_without_edge_spaces() {
    let mut sheet = new_sheet("P");

    sheet.add_day("  DT05 ", at(STAMP_A)).unwrap();

    assert_eq!(sheet.days[0].name.v, "DT05");
}

#[test]
fn a_project_is_found_by_name_among_the_shown_ones() {
    let mut gone = new_sheet("Alt");
    gone.remove_project(at(STAMP_A));
    let sheets = [new_sheet("Mythos"), gone];

    assert_eq!(
        find_project(&sheets, " MYTHOS").map(|s| s.id),
        Some(sheets[0].id)
    );
    assert!(find_project(&sheets, "Alt").is_none());
    assert!(find_project(&sheets, "Neu").is_none());
}

#[test]
fn deleting_a_project_hides_it_with_its_days_and_nothing_is_removed() {
    let (mut a, day, take) = base();

    a.edit(30, |s, now| s.remove_project(now));

    assert!(!a.sheet.shown());
    assert!(a.sheet.day(day).is_err());
    assert!(a.sheet.take(take).is_err());
    assert_eq!(a.sheet.days.len(), 1);
    assert_eq!(a.sheet.takes.len(), 1);
}

#[test]
fn a_deleted_project_stays_while_the_other_device_made_a_day_in_it() {
    let (a0, _, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove_project(now));
    let day = b.edit(40, |s, now| s.add_day("DT06", now).unwrap().id());
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.shown());
    assert_eq!(merged.live_days().len(), 1);
    assert_eq!(merged.live_days()[0].id, day);
    assert!(merged.is_deleted());
}

#[test]
fn a_deleted_project_stays_while_the_other_device_made_a_take_on_a_known_day() {
    let (a0, day, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove_project(now));
    let take = b.take(40, day, slate("1", "1", 1));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.shown());
    assert_eq!(merged.takes_of(day).next().unwrap().id, take);
}

#[test]
fn a_deleted_project_that_the_other_device_only_changed_stays_deleted() {
    let (a0, _, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove_project(now));
    b.put(40, EntityKind::Take, take, "iso", json!(800));
    let merged = join(&a.sheet, &b.sheet);

    assert!(!merged.shown());
}

#[test]
fn a_replacing_import_keeps_only_the_hidden_projects_deleted_here_that_it_lacks() {
    let deleted = |name: &str| {
        let mut sheet = new_sheet(name);
        sheet.remove_project(at(STAMP_A));
        sheet
    };
    let gone = deleted("Alt");
    let live = new_sheet("Laufend");
    let both = deleted("Beide");
    // Deleted, then shown again by a day made after it.
    let mut again = deleted("Wieder");
    again.add_day("DT06", at(STAMP_A)).unwrap();
    assert!(again.is_deleted() && again.shown());
    let mut theirs = both.clone();
    theirs.rename("Beide neu", at(STAMP_A)).unwrap();
    let other = new_sheet("Fremd");

    let own = [gone.clone(), live, both, again];
    let next = replace_projects(&own, vec![theirs.clone(), other.clone()]);

    assert_eq!(next, [theirs, other, gone]);
}

#[test]
fn a_rename_on_one_device_and_a_delete_on_the_other_both_hold() {
    let (a0, _, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| {
        s.project = Reg::new("Neu".to_string(), now.mark)
    });
    b.edit(40, |s, now| s.remove_project(now));
    let merged = join(&a.sheet, &b.sheet);

    assert_eq!(merged.project.v, "Neu");
    assert!(!merged.shown());
}

/// Device 1 has P and Q, device 2 has Q (changed) and R, device 3 has P deleted.
fn three_devices() -> [Vec<Sheet>; 3] {
    let p = new_sheet("P");
    let q = new_sheet("Q");
    let r = new_sheet("R");

    let mut a = Rep::new(1, q.clone());
    a.edit(10, |s, now| s.add_day("DT01", now).unwrap());
    let mut b = Rep::new(2, q);
    b.edit(11, |s, now| s.add_day("DT02", now).unwrap());
    let mut c = Rep::new(3, p.clone());
    c.edit(12, |s, now| s.remove_project(now));

    [vec![p, a.sheet], vec![b.sheet, r], vec![c.sheet]]
}

#[test]
fn the_join_of_project_lists_is_commutative_idempotent_and_associative() {
    let [a, b, c] = three_devices();

    assert_eq!(join_lists(&a, &a), a);
    assert_eq!(join_lists(&join_lists(&a, &b), &b), join_lists(&a, &b));
    assert_eq!(
        join_lists(&join_lists(&a, &b), &c),
        join_lists(&a, &join_lists(&b, &c))
    );
}

#[test]
fn projects_of_different_ids_are_both_kept_even_with_the_same_name() {
    let (a, b) = (vec![new_sheet("P")], vec![new_sheet("P")]);

    let merged = join_lists(&a, &b);

    assert_eq!(merged.len(), 2);
    assert_ne!(merged[0].id, merged[1].id);
}

#[test]
fn a_project_in_both_lists_is_joined_by_its_id() {
    let [a, b, _] = three_devices();

    let merged = join_lists(&a, &b);

    assert_eq!(merged.len(), 3);
    let q = merged.iter().find(|s| s.project.v == "Q").unwrap();
    assert_eq!(q.live_days().len(), 2);
}

#[test]
fn a_backup_holds_all_projects_and_reads_back() {
    let [a, b, c] = three_devices();
    let all = join_lists(&join_lists(&a, &b), &c);

    let json = backup_json(&all).unwrap();

    assert_eq!(restore(&json).unwrap(), all);
    let doc: Json = serde_json::from_str(&json).unwrap();
    assert_eq!(doc["schema"], SCHEMA);
    assert_eq!(doc["projects"].as_array().unwrap().len(), 3);
}

#[test]
fn a_new_project_is_above_nothing_and_its_marks_count_in_high() {
    let now = at(STAMP_A);
    let mut sheet = Sheet::new("P", now);

    assert_eq!(sheet.high(), now.mark);

    let later = at(STAMP_A);
    sheet.remove_project(later);

    assert_eq!(sheet.high(), later.mark);
}

#[test]
fn an_empty_name_is_refused_for_days_and_projects() {
    let mut sheet = new_sheet("P");
    let day = sheet.add_day("DT05", at(STAMP_A)).unwrap().id();

    assert!(matches!(
        sheet.add_day("  ", at(STAMP_A)),
        Err(VfxError::Set(SetError::EmptyName))
    ));
    assert!(matches!(
        sheet.edit_day(day, " \t", date(2026, 12, 3), at(STAMP_A)),
        Err(VfxError::Set(SetError::EmptyName))
    ));
    assert!(matches!(
        sheet.rename("", at(STAMP_A)),
        Err(VfxError::Set(SetError::EmptyName))
    ));

    assert_eq!(sheet.days.len(), 1);
    assert_eq!(sheet.days[0].name.v, "DT05");
    assert_eq!(sheet.project.v, "P");
}

#[test]
fn a_new_day_is_offered_the_next_name() {
    let mut sheet = new_sheet("P");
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
    let mut sheet = new_sheet("P");
    sheet.settings.v.first_day = "Tag 01".to_string();
    assert_eq!(sheet.propose_day(), "Tag 01");

    sheet.add_day("Tag 01", at(STAMP_A)).unwrap();
    assert_eq!(sheet.propose_day(), "Tag 02");
}
