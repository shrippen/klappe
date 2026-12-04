//! Deleting and restoring (LF-63), and what a merge does with them (LF-61).

use super::replicas::*;
use super::*;

#[test]
fn a_deletes_an_empty_day_b_made_takes_on_it_the_day_stays() {
    let mut a0 = Rep::new(9, new_sheet("P"));
    let day = a0.edit(10, |s, now| s.add_day("DT05", now).unwrap().id());
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    let take = b.take(40, day, slate("1", "1", 1));
    let merged = join(&a.sheet, &b.sheet);

    assert!(a.sheet.day(day).is_err());
    assert_eq!(merged.live_days().len(), 1);
    assert_eq!(merged.takes_of(day).next().unwrap().id, take);
    assert!(merged.day(day).is_ok());
}

#[test]
fn a_deletes_a_day_with_the_takes_it_knew_it_stays_deleted() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    b.put(40, EntityKind::Take, take, "iso", json!(800));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.live_days().is_empty());
    assert_eq!(merged.takes_of(day).count(), 0);
    assert!(merged.day(day).is_err());
    // Not removed: the entry is deleted, its id stays taken.
    assert!(merged.takes.iter().all(|t| t.is_deleted()));
}

#[test]
fn a_take_deleted_on_a_and_changed_on_b_is_gone() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    b.put(40, EntityKind::Take, take, "iso", json!(800));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.take(take).is_err());
    assert!(merged.day(day).is_ok());
    // An older backup that still has it does not bring it back.
    assert!(join(&merged, &b.sheet).take(take).is_err());
}

#[test]
fn a_lens_deleted_on_a_and_used_on_b_reads_as_empty_without_an_error() {
    let (mut a, _, take) = base();
    let lens = a.edit(25, |s, now| s.add_lens("Nikkor", now));
    let (mut a, mut b) = (a.fork(1), a.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Lens, lens, now).unwrap());
    b.put(40, EntityKind::Take, take, "lens", json!(lens.to_string()));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.lens(lens).is_err());
    let yaml = take_yaml(&merged, take).unwrap();
    assert!(yaml.contains("objektiv:\n  name: null\n"), "{yaml}");
    let gaps = merged.gaps(Target::Take(take)).unwrap();
    assert!(gaps.iter().any(|g| g.field == Some(id("lens"))));
    assert!(takes_csv(&merged, merged.takes[0].day_id).is_ok());
}

#[test]
fn a_deleted_field_is_hidden_with_its_values_and_a_restore_brings_them_back() {
    let (mut a, _, take) = base();
    let field = a.edit(25, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    let (mut a, mut b) = (a.fork(1), a.fork(2));

    a.edit(30, |s, now| s.remove_field(&field, now).unwrap());
    b.put(40, EntityKind::Take, take, &field.0, json!("alt"));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.template.field(&field).is_none());
    let values = &merged.take(take).unwrap().values;
    assert_eq!(values.get(&field), Some(&Value::Text("alt".to_string())));
    assert!(take_yaml(&merged, take).unwrap().find("notiz").is_none());
    assert!(join(&merged, &b.sheet).template.field(&field).is_none());

    // Restored on one device, merged into the other: back, with the value.
    let mut back = Rep::new(1, merged);
    back.edit(50, |s, now| undelete_field(s, &field, now));
    let again = join(&back.sheet, &a.sheet);
    assert!(again.template.field(&field).is_some());
    assert_eq!(
        again.take(take).unwrap().values.get(&field),
        Some(&Value::Text("alt".to_string()))
    );
}

#[test]
fn a_restore_wins_over_an_older_delete_across_a_merge_and_a_later_delete_over_a_restore() {
    let (a0, _, take) = base();
    let (mut a, b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    let deleted = join(&a.sheet, &b.sheet);
    assert!(deleted.take(take).is_err());

    // b takes it back after a's delete came over; a's old copy does not delete it again.
    let mut b = Rep::new(2, deleted);
    b.edit(40, |s, now| undelete(s, EntityKind::Take, take, now));
    let back = join(&a.sheet, &b.sheet);
    assert!(back.take(take).is_ok());
    assert!(join(&back, &a.sheet).take(take).is_ok());

    // A delete after the restore wins again, on both devices.
    let mut a = Rep::new(1, back);
    a.edit(50, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    assert!(join(&a.sheet, &b.sheet).take(take).is_err());
}

#[test]
fn a_deleted_day_stays_with_the_takes_the_deleting_device_did_not_know() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    let new_take = b.take(40, day, slate("12", "4", 2));
    let merged = join(&a.sheet, &b.sheet);

    // The day shows with the new take; the one a knew is deleted with it.
    assert_eq!(merged.live_days().len(), 1);
    assert_eq!(
        merged.takes_of(day).map(|t| t.id).collect::<Vec<_>>(),
        [new_take]
    );
    assert!(merged.take(take).is_err());
}

#[test]
fn a_restore_with_a_lagging_clock_survives_a_second_merge_for_a_lens_and_a_field() {
    let (mut base, _, _) = base();
    let lens = base.edit(21, |s, now| s.add_lens("Nikkor", now));
    let field = base.edit(22, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    let (a, mut b) = (base.fork(1), base.fork(2));

    // b deletes both at 23:00 on its clock; a merges that, its own clock two minutes behind.
    b.edit(82_800, |s, now| {
        s.remove(EntityKind::Lens, lens, now).unwrap();
        s.remove_field(&field, now).unwrap();
    });
    let mut a = Rep::new(1, join(&a.sheet, &b.sheet));
    a.edit(82_680, |s, now| {
        undelete(s, EntityKind::Lens, lens, now);
        undelete_field(s, &field, now);
    });

    // Merging b's file again, or b's into the result, does not delete them again.
    let again = join(&a.sheet, &b.sheet);
    assert!(again.lens(lens).is_ok(), "lens deleted again");
    assert!(
        again.template.field(&field).is_some(),
        "field deleted again"
    );
    assert_eq!(again, a.sheet);
}

#[test]
fn deleting_a_day_again_works_while_it_is_shown_only_by_takes_it_did_not_know() {
    let (a0, day, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    let unknown = b.take(40, day, slate("12", "4", 2));
    let mut merged = Rep::new(1, join(&a.sheet, &b.sheet));
    assert_eq!(merged.sheet.live_days().len(), 1);

    // Deleted again: the day and the take that kept it shown.
    merged.edit(50, |s, now| s.remove(EntityKind::Day, day, now).unwrap());

    assert!(merged.sheet.live_days().is_empty());
    assert!(merged.sheet.take(unknown).is_err());
}

#[test]
fn restore_brings_back_every_kind_with_a_later_mark() {
    let (mut a, day, take) = base();
    let splat = a.edit(21, |s, now| s.add_splat(day, now).unwrap());
    let lens = a.edit(22, |s, now| s.add_lens("Nikkor", now));
    let filter = a.edit(23, |s, now| s.add_filter("Mist", now).unwrap());
    let field = a.edit(24, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    let mut project = a.fork(2);

    a.edit(30, |s, now| {
        s.remove(EntityKind::Take, take, now).unwrap();
        s.remove(EntityKind::Splat, splat, now).unwrap();
        s.remove(EntityKind::Lens, lens, now).unwrap();
        s.remove(EntityKind::Filter, filter, now).unwrap();
        s.remove_field(&field, now).unwrap();
    });
    assert_eq!(a.sheet.trash().len(), 5);

    for (kind, key) in [
        (TrashKind::Take, take.to_string()),
        (TrashKind::Splat, splat.to_string()),
        (TrashKind::Lens, lens.to_string()),
        (TrashKind::Filter, filter.to_string()),
        (TrashKind::Field, field.0.clone()),
    ] {
        a.edit(40, |s, now| s.restore(kind, &key, now).unwrap());
    }

    assert!(a.sheet.trash().is_empty());
    assert!(a.sheet.take(take).is_ok());
    assert!(a.sheet.splat(splat).is_ok());
    assert!(a.sheet.lens(lens).is_ok());
    assert!(a.sheet.filter(filter).is_ok());
    assert!(a.sheet.template.field(&field).is_some());

    // The restore is an edit with a mark: it wins over the delete that came before it.
    project.edit(35, |s, now| s.remove(EntityKind::Lens, lens, now).unwrap());
    assert!(join(&a.sheet, &project.sheet).lens(lens).is_ok());

    // Project: restored with its days, which went along.
    let mut p = Rep::new(3, new_sheet("P"));
    let pday = p.edit(10, |s, now| s.add_day("DT01", now).unwrap().id());
    p.edit(20, |s, now| s.remove_project(now));
    assert!(!p.sheet.shown());
    assert_eq!(p.sheet.trash().len(), 1);
    let key = p.sheet.id.to_string();
    p.edit(30, |s, now| {
        s.restore(TrashKind::Project, &key, now).unwrap()
    });
    assert!(p.sheet.shown());
    assert!(p.sheet.day(pday).is_ok());
}

#[test]
fn a_restore_brings_the_values_of_a_field_and_a_lens_back() {
    let (mut a, _, take) = base();
    let lens = a.edit(21, |s, now| s.add_lens("Nikkor", now));
    let field = a.edit(22, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    a.put(23, EntityKind::Take, take, &field.0, json!("alt"));
    a.put(24, EntityKind::Take, take, "lens", json!(lens.to_string()));

    a.edit(30, |s, now| {
        s.remove(EntityKind::Lens, lens, now).unwrap();
        s.remove_field(&field, now).unwrap();
    });
    assert!(a.sheet.template.field(&field).is_none());
    a.edit(40, |s, now| {
        s.restore(TrashKind::Lens, &lens.to_string(), now).unwrap();
        s.restore(TrashKind::Field, &field.0, now).unwrap();
    });

    assert_eq!(
        a.take_value(take, &field.0),
        Some(Value::Text("alt".into()))
    );
    assert_eq!(a.take_value(take, "lens"), Some(Value::Lens(lens)));
    assert!(a.sheet.lens(lens).is_ok());
}

#[test]
fn restoring_a_take_of_a_deleted_day_restores_the_day_but_not_its_other_takes() {
    let (mut a, day, early) = base();
    let late = a.take(21, day, slate("12", "4", 2));
    a.edit(30, |s, now| s.remove(EntityKind::Take, early, now).unwrap());
    a.edit(40, |s, now| s.remove(EntityKind::Day, day, now).unwrap());

    // The take deleted with the day is no entry of its own; the one deleted before is.
    let kinds: Vec<_> = a.sheet.trash().iter().map(|e| e.kind).collect();
    assert_eq!(kinds.len(), 2, "{kinds:?}");
    assert!(kinds.contains(&TrashKind::Day) && kinds.contains(&TrashKind::Take));

    a.edit(50, |s, now| {
        s.restore(TrashKind::Take, &early.to_string(), now).unwrap()
    });

    assert!(a.sheet.day(day).is_ok());
    assert!(a.sheet.take(early).is_ok());
    assert!(a.sheet.take(late).is_err());
    // The one that went with the day is an entry of its own now.
    assert_eq!(a.sheet.trash().len(), 1);
    assert_eq!(a.sheet.trash()[0].key, late.to_string());
}

#[test]
fn restoring_a_day_brings_back_the_takes_deleted_with_it_only() {
    let (mut a, day, early) = base();
    let late = a.take(21, day, slate("12", "4", 2));
    let splat = a.edit(22, |s, now| s.add_splat(day, now).unwrap());
    a.edit(30, |s, now| s.remove(EntityKind::Take, early, now).unwrap());
    a.edit(40, |s, now| s.remove(EntityKind::Day, day, now).unwrap());

    a.edit(50, |s, now| {
        s.restore(TrashKind::Day, &day.to_string(), now).unwrap()
    });

    assert!(a.sheet.day(day).is_ok());
    assert!(a.sheet.take(late).is_ok());
    assert!(a.sheet.splat(splat).is_ok());
    assert!(a.sheet.take(early).is_err());
    assert_eq!(a.sheet.trash().len(), 1);
}

#[test]
fn the_trash_lists_every_deleted_entry_however_old() {
    let (mut a, day, take) = base();
    let other = a.take(21, day, slate("12", "4", 2));
    a.edit(30, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    a.edit(50_000_000, |s, now| {
        s.remove(EntityKind::Take, other, now).unwrap()
    });

    let all = a.sheet.trash();

    assert_eq!(all.len(), 2);
    let second = all.iter().find(|e| e.key == other.to_string()).unwrap();
    assert_eq!(second.label, TrashName::Slate(slate("12", "4", 2)));
    assert_eq!(second.day.as_deref(), Some("DT05"));
}

#[test]
fn restoring_what_is_not_deleted_is_an_error() {
    let (mut a, _, take) = base();

    let err = a.edit(30, |s, now| {
        s.restore(TrashKind::Take, &take.to_string(), now)
    });

    assert!(err.is_err());
    assert!(a
        .edit(31, |s, now| s.restore(TrashKind::Take, "no id", now))
        .is_err());
}

#[test]
fn a_take_deleted_with_a_day_that_another_device_keeps_shown_is_an_entry_of_its_own() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    b.take(40, day, slate("12", "4", 2));
    let mut merged = Rep::new(1, join(&a.sheet, &b.sheet));

    // The day is shown by b's take; the take a deleted with it is hidden and must be listed.
    assert_eq!(merged.sheet.live_days().len(), 1);
    let listed: Vec<_> = merged.sheet.trash().iter().map(|e| e.key.clone()).collect();
    assert_eq!(listed, [take.to_string()]);

    merged.edit(50, |s, now| {
        s.restore(TrashKind::Take, &take.to_string(), now).unwrap()
    });

    assert!(merged.sheet.take(take).is_ok());
    assert!(merged.sheet.trash().is_empty());
}

#[test]
fn a_day_deleted_with_a_project_that_another_device_keeps_shown_is_an_entry_of_its_own() {
    let (a0, day, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    a.edit(30, |s, now| s.remove_project(now));
    b.edit(40, |s, now| s.add_day("DT06", now).unwrap().id());
    let mut merged = Rep::new(1, join(&a.sheet, &b.sheet));

    assert!(merged.sheet.shown());
    let listed: Vec<_> = merged.sheet.trash().iter().map(|e| e.key.clone()).collect();
    assert_eq!(listed, [day.to_string()]);

    merged.edit(50, |s, now| {
        s.restore(TrashKind::Day, &day.to_string(), now).unwrap()
    });

    assert!(merged.sheet.day(day).is_ok());
    assert!(merged.sheet.trash().is_empty());
}

#[test]
fn restoring_one_day_of_a_deleted_project_leaves_its_other_days_deleted() {
    let (mut a0, day5, take5) = base();
    let day7 = a0.edit(21, |s, now| s.add_day("DT07", now).unwrap().id());
    let take7 = a0.take(22, day7, slate("13", "1", 1));
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    a.edit(30, |s, now| s.remove_project(now));
    b.edit(40, |s, now| s.add_day("DT06", now).unwrap().id());
    let mut merged = Rep::new(1, join(&a.sheet, &b.sheet));

    // All days share the project's mark; restoring DT05 must bring back DT05's take only.
    merged.edit(50, |s, now| {
        s.restore(TrashKind::Day, &day5.to_string(), now).unwrap()
    });

    assert!(merged.sheet.take(take5).is_ok());
    assert!(merged.sheet.take(take7).is_err(), "take of DT07 came back");
    assert!(merged.sheet.day(day7).is_err(), "DT07 came back");
}
