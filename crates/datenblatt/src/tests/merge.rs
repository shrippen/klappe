//! Merging two devices' sheets (LF-61): the laws of a join, and the cases a review found in
//! the first merge (PR 4, rounds 2 and 3) or the design lists.
//!
//! Each case forks one base sheet into replicas, each with its device id and clock, edits
//! them apart and joins them. `join` checks both orders give the same sheet, as stored.

use super::keys::keyed;
use super::replicas::*;
use super::*;

#[test]
fn mark_names_its_device() {
    let device = DeviceId::new(0xa1b2_c3d4);

    assert_eq!(Mark::new(100, 5, device).device(), device);
    assert_eq!(Mark::ZERO.device(), DeviceId::ZERO);
}

#[test]
fn marks_only_go_up_and_read_back() {
    let device = DeviceId::new(0xa1b2_c3d4);
    let high = Mark::new(100, 5, DeviceId::new(7));

    // A clock ahead: the clock. Equal or behind: the same second, the next count.
    assert_eq!(Mark::after(high, 200, device), Mark::new(200, 0, device));
    assert_eq!(Mark::after(high, 100, device), Mark::new(100, 6, device));
    assert_eq!(Mark::after(high, 50, device), Mark::new(100, 6, device));
    assert!(Mark::after(high, 50, device) > high);

    let text = Mark::new(1_780_000_000, 3, device).to_string();
    assert_eq!(text, "1780000000-3-a1b2c3d4");
    assert_eq!(
        text.parse::<Mark>().unwrap(),
        Mark::new(1_780_000_000, 3, device)
    );
    assert!(Mark::ZERO < Mark::new(0, 1, DeviceId::ZERO));
    assert!("1-2".parse::<Mark>().is_err());
    assert!("1-2-xyz".parse::<Mark>().is_err());
}

#[test]
fn review_3a_clearing_holds_between_devices() {
    let (mut a, _, take) = base();
    a.put(30, EntityKind::Take, take, "iso", json!(800));
    let mut b = a.fork(2);

    a.put(100, EntityKind::Take, take, "iso", Json::Null);
    b.put(50, EntityKind::Take, take, "fps", json!(25));
    let merged = Rep::new(1, join(&a.sheet, &b.sheet));

    assert_eq!(merged.take_value(take, "iso"), None);
    assert_eq!(merged.take_value(take, "fps"), Some(Value::Number(25.0)));
}

#[test]
fn review_2_clearing_after_a_backup_holds_when_the_backup_is_merged() {
    let (mut a, _, take) = base();
    a.put(30, EntityKind::Take, take, "iso", json!(800));
    let backup = backup_json(&[a.sheet.clone()]).unwrap();

    a.put(100, EntityKind::Take, take, "iso", Json::Null);
    let older = restore(&backup).unwrap().remove(0);
    let merged = join(&a.sheet, &older);

    assert_eq!(merged, a.sheet);
    assert!(!merged.take(take).unwrap().values.contains_key(&id("iso")));
}

#[test]
fn one_take_a_sets_the_aperture_b_the_iso_both_stay() {
    let (a0, _, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.put(30, EntityKind::Take, take, "aperture", json!(2.8));
    b.put(31, EntityKind::Take, take, "iso", json!(800));
    let merged = Rep::new(1, join(&a.sheet, &b.sheet));

    assert_eq!(
        merged.take_value(take, "aperture"),
        Some(Value::Number(2.8))
    );
    assert_eq!(merged.take_value(take, "iso"), Some(Value::Number(800.0)));
}

#[test]
fn the_later_change_of_one_value_wins_on_both_devices() {
    let (a0, _, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.put(40, EntityKind::Take, take, "iso", json!(400));
    b.put(30, EntityKind::Take, take, "iso", json!(800));

    assert_eq!(
        Rep::new(1, join(&a.sheet, &b.sheet)).take_value(take, "iso"),
        Some(Value::Number(400.0))
    );
}

#[test]
fn review_3b_both_devices_scan_s1_both_keep_it_and_the_export_agrees() {
    let (a0, day, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    let s_a = a.edit(30, |s, now| s.add_splat(day, now).unwrap());
    let s_b = b.edit(31, |s, now| s.add_splat(day, now).unwrap());
    let ab = merge(&a.sheet, &b.sheet);
    let ba = merge(&b.sheet, &a.sheet);

    for merged in [&ab, &ba] {
        assert_eq!(merged.splat(s_a).unwrap().label(), "S1");
        assert_eq!(merged.splat(s_b).unwrap().label(), "S1");
        for splat in [s_a, s_b] {
            let gaps = merged.gaps(Target::Splat(splat)).unwrap();
            assert!(gaps.iter().any(|g| g.kind == GapKind::DuplicateSlate));
        }
        let folders = names(merged, day);
        assert!(folders.contains(&"DT05/Splats/S1/splat.yaml".to_string()));
        assert!(folders.contains(&"DT05/Splats/S1_2/splat.yaml".to_string()));
    }
    assert_eq!(day_zip(&ab, day).unwrap(), day_zip(&ba, day).unwrap());
}

#[test]
fn days_of_one_name_made_on_two_devices_stay_two_days() {
    let origin = new_sheet("P");
    let mut a = Rep::new(1, origin.clone());
    let mut b = Rep::new(2, origin);

    let day_a = a.edit(10, |s, now| s.add_day("DT05", now).unwrap().id());
    let day_b = b.edit(12, |s, now| s.add_day("DT05", now).unwrap().id());
    let t_a1 = a.take(20, day_a, slate("1", "1", 1));
    let t_b1 = b.take(21, day_b, slate("1", "1", 2));
    let merged = join(&a.sheet, &b.sheet);

    // The ids are random: nothing is joined by name (LF-05 does that, by hand).
    assert_ne!(day_a, day_b);
    assert_eq!(merged.live_days().len(), 2);
    assert_eq!(
        merged.takes_of(day_a).map(|t| t.id).collect::<Vec<_>>(),
        [t_a1]
    );
    assert_eq!(
        merged.takes_of(day_b).map(|t| t.id).collect::<Vec<_>>(),
        [t_b1]
    );
    assert!(merged.previous_take(t_b1).unwrap().is_none());
}

#[test]
fn a_takes_f2_8_at_21_00_b_takes_f8_at_23_00_the_next_take_carries_f8() {
    let (a0, day, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    const H: i64 = 3600;

    let t_a = a.take(21 * H, day, slate("12", "4", 2));
    a.put(21 * H + 1, EntityKind::Take, t_a, "aperture", json!(2.8));
    let t_b = b.take(23 * H, day, slate("12", "4", 3));
    b.put(23 * H + 1, EntityKind::Take, t_b, "aperture", json!(8));
    let mut ab = Rep::new(1, join(&a.sheet, &b.sheet));
    let mut ba = Rep::new(2, join(&b.sheet, &a.sheet));

    let next_ab = ab.edit(24 * H, |s, now| s.next_take(t_a, now).unwrap());
    let next_ba = ba.edit(24 * H, |s, now| s.next_take(t_a, now).unwrap());

    assert_eq!(ab.take_value(next_ab, "aperture"), Some(Value::Number(8.0)));
    assert_eq!(ba.take_value(next_ba, "aperture"), Some(Value::Number(8.0)));
    assert_eq!(ab.sheet.previous_take(next_ab).unwrap().unwrap().id, t_b);
}

#[test]
fn takes_made_in_the_same_second_keep_their_order() {
    let (a0, day, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    // One device: the count tells them apart. Two devices: the count, then the device id,
    // the same on both.
    let first = a.take(30, day, slate("1", "1", 1));
    let second = a.take(30, day, slate("1", "1", 2));
    let other = b.take(30, day, slate("1", "1", 3));
    let merged = join(&a.sheet, &b.sheet);

    let order: Vec<_> = merged.takes_of(day).skip(1).map(|t| t.id).collect();
    assert_eq!(order, [first, other, second]);
    assert!(a
        .sheet
        .takes_of(day)
        .skip(1)
        .map(|t| t.id)
        .eq([first, second]));
}

#[test]
fn review_3c_switching_a_check_off_and_merging_twice_keeps_the_condition_of_height() {
    let (mut a, _, _) = base();
    let b = a.fork(2);

    let off = FieldEdit {
        enabled: Some(false),
        ..FieldEdit::default()
    };
    a.field_edit(30, &id("tripod"), off);
    let once = join(&a.sheet, &b.sheet);
    let twice = join(&once, &b.sheet);
    let again = join(&twice, &once);

    for sheet in [&once, &twice, &again] {
        let height = sheet.template.field(&id("height")).unwrap();
        assert_eq!(height.condition, Some(id("tripod")));
        assert!(!sheet.template.field(&id("tripod")).unwrap().enabled);
        assert_eq!(sheet.template.condition_of(height), Some(&id("tripod")));
    }
    assert_eq!(once, twice);
    assert_eq!(twice, again);
}

#[test]
fn x_becomes_text_y_is_conditioned_on_x_no_field_goes_off_and_y_has_no_condition() {
    let (mut a, _, take) = base();
    let (x, y) = a.edit(30, |s, now| {
        let x = s.add_field(Level::Take, "X", Kind::Check, now).unwrap();
        let y = s.add_field(Level::Take, "Y", Kind::Text, now).unwrap();
        (x, y)
    });
    let mut b = a.fork(2);

    let retype = FieldEdit {
        kind: Some(Kind::Text),
        ..FieldEdit::default()
    };
    a.field_edit(40, &x, retype);
    let condition = FieldEdit {
        condition: Some(Some(x.clone())),
        ..FieldEdit::default()
    };
    b.field_edit(41, &y, condition);
    let merged = Rep::new(1, join(&a.sheet, &b.sheet));

    let template = &merged.sheet.template;
    let field = template.field(&y).unwrap();
    assert_eq!(field.condition, Some(x.clone()));
    assert_eq!(template.condition_of(field), None);
    assert!(template.effective_off().is_empty());
    let values = &merged.sheet.take(take).unwrap().values;
    let shown: Vec<_> = template
        .visible(Level::Take, values)
        .iter()
        .map(|f| f.id.clone())
        .collect();
    assert!(shown.contains(&x) && shown.contains(&y));
}

#[test]
fn a_value_of_another_type_than_its_field_reads_as_empty() {
    let (mut a, _, take) = base();
    let field = a.edit(25, |s, now| {
        s.add_field(Level::Take, "Maß", Kind::Text, now).unwrap()
    });
    let (mut a, mut b) = (a.fork(1), a.fork(2));

    let retype = FieldEdit {
        kind: Some(Kind::Number { unit: None }),
        ..FieldEdit::default()
    };
    a.field_edit(30, &field, retype);
    b.put(40, EntityKind::Take, take, &field.0, json!("viel"));
    let merged = join(&a.sheet, &b.sheet);

    let stored = merged.take(take).unwrap().values.get(&field);
    assert_eq!(stored, Some(&Value::Text("viel".to_string())));
    let template_field = merged.template.field(&field).unwrap();
    assert_eq!(
        merged.read(template_field, &merged.take(take).unwrap().values),
        None
    );
}

#[test]
fn equal_marks_with_different_values_give_the_same_result_both_ways() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(1));

    // Two devices with one id (a cloned device), the same edit second, different values.
    a.put(30, EntityKind::Take, take, "iso", json!(400));
    b.put(30, EntityKind::Take, take, "iso", json!(800));
    for rep in [&mut a, &mut b] {
        rep.edit(31, |s, now| {
            s.edit_day(day, "DT05", date(2026, 1, 1), now).unwrap()
        });
    }
    b.edit(32, |s, now| {
        s.edit_day(day, "DT05", date(2027, 1, 1), now).unwrap()
    });
    a.edit(32, |s, now| {
        s.edit_day(day, "DT05", date(2026, 2, 2), now).unwrap()
    });

    let merged = join(&a.sheet, &b.sheet);

    assert_eq!(
        merged.take(take).unwrap().values.get(&id("iso")),
        Some(&Value::Number(800.0))
    );
    assert_eq!(merged.day(day).unwrap().date.v, date(2027, 1, 1));
}

#[test]
fn project_and_settings_are_values_too() {
    let (a0, _, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    let wide = Settings {
        scan_gap_h: 5.0,
        ..Settings::default()
    };

    a.edit(30, |s, now| {
        s.project = Reg::new("Neu".to_string(), now.mark)
    });
    b.edit(40, |s, now| {
        s.project = Reg::new("Neuer".to_string(), now.mark)
    });
    a.edit(50, |s, now| s.settings = Reg::new(wide.clone(), now.mark));
    let merged = join(&a.sheet, &b.sheet);

    assert_eq!(merged.project.v, "Neuer");
    assert_eq!(merged.settings.v, wide);
}

#[test]
fn both_devices_answer_the_same_setup_it_is_one_record_with_both_answers() {
    let (a0, _, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    let record = |rep: &Rep, take: Uuid| {
        let sheet = &rep.sheet;

        sheet.answers_of(sheet.take(take).unwrap()).unwrap().id
    };

    // Setup 5 started on both devices from the same take, with different answers.
    let t_a = a.edit(30, |s, now| s.new_setup_in(take, "12", "5", now).unwrap());
    let t_b = b.edit(31, |s, now| s.new_setup_in(take, "12", "5", now).unwrap());
    let (r_a, r_b) = (record(&a, t_a), record(&b, t_b));
    a.put(32, EntityKind::Setup, r_a, "hdri", json!(true));
    b.put(33, EntityKind::Setup, r_b, "setup_note", json!("Kran"));
    let merged = join(&a.sheet, &b.sheet);

    assert_eq!(r_a, r_b);
    assert_eq!(merged.setups.len(), 2);
    let values = &merged.setup(r_a).unwrap().values;
    assert_eq!(values.get(&id("hdri")), Some(&Value::Bool(true)));
    assert_eq!(
        values.get(&id("setup_note")),
        Some(&Value::Text("Kran".to_string()))
    );
}

#[test]
fn merging_never_renumbers_twin_slates_are_warned_and_exported_twice() {
    let (a0, day, _) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    let t_a = a.take(30, day, slate("12", "4", 2));
    let t_b = b.take(31, day, slate("12", "4", 2));
    let merged = join(&a.sheet, &b.sheet);

    for take in [t_a, t_b] {
        assert_eq!(merged.take(take).unwrap().slate.v, slate("12", "4", 2));
        let gaps = merged.gaps(Target::Take(take)).unwrap();
        assert!(gaps.iter().any(|g| g.kind == GapKind::DuplicateSlate));
    }
    let folders = names(&merged, day);
    assert!(folders.contains(&"DT05/Takes/12_4_T2/take.yaml".to_string()));
    assert!(folders.contains(&"DT05/Takes/12_4_T2_2/take.yaml".to_string()));
}

/// Three devices that edited apart from one base: values (set, cleared, in conflict), takes,
/// splats, days, lenses, fields, the template, project and settings.
fn three() -> (Rep, Rep, Rep) {
    let (mut base, day, take) = base();
    let lens = base.edit(25, |s, now| s.add_lens("Nikkor", now));
    let field = base.edit(26, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    base.put(27, EntityKind::Take, take, "iso", json!(800));
    base.put(28, EntityKind::Take, take, "lens", json!(lens.to_string()));
    let splat = base.edit(29, |s, now| s.add_splat(day, now).unwrap());
    let (mut a, mut b, mut c) = (base.fork(1), base.fork(2), base.fork(3));

    a.put(100, EntityKind::Take, take, "iso", Json::Null);
    a.put(101, EntityKind::Take, take, "aperture", json!(2.8));
    let a_take = a.take(102, day, slate("12", "4", 2));
    a.edit(103, |s, now| {
        s.edit_day(day, "DT05 Nacht", date(2026, 12, 4), now)
            .unwrap()
    });
    a.edit(104, |s, now| {
        s.project = Reg::new("Mythos 2".to_string(), now.mark)
    });
    a.edit(105, |s, now| s.remove(EntityKind::Lens, lens, now).unwrap());

    b.put(100, EntityKind::Take, take, "iso", json!(1600));
    b.put(101, EntityKind::Take, take, &field.0, json!("B"));
    b.take(102, day, slate("12", "4", 2));
    b.edit(103, |s, now| s.add_splat(day, now).unwrap());
    b.put(104, EntityKind::Splat, splat, "splat_pattern", json!(true));
    b.edit(105, |s, now| s.remove_field(&field, now).unwrap());
    let scan = Settings {
        scan_gap_h: 3.0,
        ..Settings::default()
    };
    b.edit(106, |s, now| s.settings = Reg::new(scan, now.mark));

    c.edit(100, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    let day_c = c.edit(101, |s, now| s.add_day("DT06", now).unwrap().id());
    c.take(102, day_c, slate("1", "1", 1));
    c.edit(103, |s, now| {
        s.edit_lens(
            lens,
            LensEdit {
                focal_mm: Some(Some(35.0)),
                ..LensEdit::default()
            },
            now,
        )
        .unwrap()
    });
    keyed(&mut b, 107, "Wort", "wort");
    keyed(&mut c, 104, "Hinweis", "wort");
    a.put(107, EntityKind::Splat, splat, "splat_light", json!(true));
    let _ = a_take;

    (a, b, c)
}

#[test]
fn the_join_is_commutative_idempotent_and_associative_over_three_devices() {
    let (a, b, c) = three();
    let (a, b, c) = (a.sheet, b.sheet, c.sheet);

    for x in [&a, &b, &c] {
        assert_eq!(&merge(x, x), x, "idempotent");
    }
    let all = [("a", &a), ("b", &b), ("c", &c)];
    let want = join(&join(&a, &b), &c);
    for (n1, x) in all {
        for (n2, y) in all {
            for (n3, z) in all {
                if n1 == n2 || n2 == n3 || n1 == n3 {
                    continue;
                }
                let left = merge(&merge(x, y), z);
                let right = merge(x, &merge(y, z));

                assert_eq!(left, want, "({n1} {n2}) {n3}");
                assert_eq!(right, want, "{n1} ({n2} {n3})");
            }
        }
    }
    // Neither the result nor a replica was changed by merging.
    assert_eq!(merge(&want, &want), want);
}

#[test]
fn an_older_state_of_any_replica_merged_again_changes_nothing() {
    let (a, b, c) = three();
    let merged = join(&join(&a.sheet, &b.sheet), &c.sheet);

    for older in [&a, &b, &c] {
        assert_eq!(join(&merged, &older.sheet), merged);
        // As a backup file, too.
        let backup = restore(&backup_json(std::slice::from_ref(&older.sheet)).unwrap())
            .unwrap()
            .remove(0);
        assert_eq!(join(&merged, &backup), merged);
    }
    // A backup is read back as it was written.
    assert_eq!(
        restore(&backup_json(std::slice::from_ref(&merged)).unwrap()).unwrap(),
        [merged]
    );
}

#[test]
fn the_scripted_edits_have_the_outcome_the_rules_say() {
    let (a, b, c) = three();
    let merged = join(&join(&a.sheet, &b.sheet), &c.sheet);
    let day = merged.live_days()[0].id;

    assert_eq!(merged.project.v, "Mythos 2");
    assert_eq!(merged.settings.v.scan_gap_h, 3.0);
    assert_eq!(merged.live_days().len(), 2);
    // The take c deleted is deleted though a and b changed it; the other takes stay.
    assert_eq!(merged.takes.len(), 4);
    assert_eq!(merged.takes_of(day).count(), 2);
    // The lens a deleted is deleted, c's edit of it did not bring it back.
    assert!(merged.live_lenses().is_empty());
    // The base splat and b's.
    let numbers: Vec<_> = merged.splats.iter().map(|s| s.number).collect();
    assert_eq!(numbers, [1, 2]);
    // b deleted the field: hidden, its value is still there.
    assert!(merged
        .template
        .of_level(Level::Take)
        .iter()
        .all(|f| f.label != Label::Text("Notiz".to_string())));
    // b's and c's new fields have the key `wort`: c's, the later made, is off.
    assert_eq!(merged.template.effective_off().len(), 1);
}

#[test]
fn an_edit_after_a_merge_beats_everything_merged() {
    let (a, b, c) = three();
    let mut merged = Rep::new(1, join(&join(&a.sheet, &b.sheet), &c.sheet));
    let day = merged.sheet.live_days()[0].id;
    let take = merged.sheet.takes_of(day).next().unwrap().id;

    // The clock of this device is behind everything it merged: the mark still goes up.
    merged.put(1, EntityKind::Take, take, "aperture", json!(11));
    let again = join(&merged.sheet, &a.sheet);

    assert_eq!(
        again.take(take).unwrap().values.get(&id("aperture")),
        Some(&Value::Number(11.0))
    );
}

#[test]
fn merging_changes_neither_input() {
    let (a, b, _) = three();
    let (before_a, before_b) = (a.sheet.clone(), b.sheet.clone());

    let _ = merge(&a.sheet, &b.sheet);

    assert_eq!((a.sheet, b.sheet), (before_a, before_b));
}

#[test]
fn changing_a_fields_kind_touches_no_value_so_a_later_edit_with_the_old_kind_keeps_it() {
    let (mut a, _, take) = base();
    let field = a.edit(25, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    a.put(26, EntityKind::Take, take, &field.0, json!("abc"));
    let (mut a, mut b) = (a.fork(1), a.fork(2));

    let number = FieldEdit {
        kind: Some(Kind::Number { unit: None }),
        ..FieldEdit::default()
    };
    a.field_edit(40, &field, number);
    let rename = FieldEdit {
        label: Some("Anmerkung".to_string()),
        ..FieldEdit::default()
    };
    b.field_edit(50, &field, rename);
    let merged = join(&a.sheet, &b.sheet);

    // b's whole-field edit is later: kind Text. The value was not cleared by a's change.
    assert_eq!(merged.template.field(&field).unwrap().kind, Kind::Text);
    assert_eq!(
        merged.take(take).unwrap().values.get(&field),
        Some(&Value::Text("abc".to_string()))
    );
    // Where the new kind stays, the old value reads as empty.
    let field_a = a.sheet.template.field(&field).unwrap().clone();
    assert_eq!(
        a.sheet.read(&field_a, &a.sheet.take(take).unwrap().values),
        None
    );
}
