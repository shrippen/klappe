//! Carrying values over, completeness, warnings.

use super::*;

/// Take 1 of picture 12, setup 4 with the values of a first take.
fn first_take(fx: &mut Fx) -> Uuid {
    let take = fx
        .sheet
        .add_take(fx.day, slate("12", "4", 1), at(STAMP_A))
        .unwrap();
    let values = [
        ("iso", json!(800)),
        ("aperture", json!(2.8)),
        ("lens", json!(fx.sirui.to_string())),
        ("osmo", json!(true)),
        ("focus_end", json!({"reach": 1.1, "unit": "m"})),
    ];
    for (field, value) in values {
        set(&mut fx.sheet, EntityKind::Take, take, field, value);
    }

    take
}

#[test]
fn next_take_counts_up_and_carries_enabled_carry_fields() {
    let mut fx = fixture();
    let first = first_take(&mut fx);
    // Switched off: not carried, its value stays on the first take (LF-43).
    let off = FieldEdit {
        enabled: Some(false),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&id("osmo"), off, at(STAMP_A)).unwrap();
    // A field without "carry": left empty.
    let fresh = FieldEdit {
        carry: Some(false),
        ..FieldEdit::default()
    };
    fx.sheet
        .edit_field(&id("focus_end"), fresh, at(STAMP_A))
        .unwrap();

    let next = fx.sheet.next_take(first, at(TAKE_TIME)).unwrap();

    let take = fx.sheet.take(next).unwrap();
    assert_eq!(take.slate.v, slate("12", "4", 2));
    assert_eq!(take.time.v, stamp(TAKE_TIME));
    assert_eq!(take.values.get(&id("iso")), Some(&Value::Number(800.0)));
    assert_eq!(take.values.get(&id("lens")), Some(&Value::Lens(fx.sirui)));
    assert_eq!(
        take.values.len(),
        3,
        "iso, aperture, lens: {:?}",
        take.values
    );
    assert!(fx
        .sheet
        .take(first)
        .unwrap()
        .values
        .contains_key(&id("osmo")));
}

#[test]
fn next_take_goes_past_the_highest_number_of_the_setup() {
    let mut fx = fixture();
    let first = first_take(&mut fx);
    let second = fx.sheet.next_take(first, at(STAMP_A)).unwrap();
    fx.sheet.next_take(second, at(STAMP_A)).unwrap();

    // From take 1 again: 1, 2, 3 exist, so 4.
    let again = fx.sheet.next_take(first, at(STAMP_A)).unwrap();

    assert_eq!(fx.sheet.take(again).unwrap().slate.v.take, 4);
}

#[test]
fn new_setup_starts_at_take_1_with_an_answers_record() {
    let (mut fx, take) = spec_sheet();
    assert_eq!(fx.sheet.setups.len(), 1);

    let made = fx.sheet.new_setup_in(take, "12", "5", at(STAMP_A)).unwrap();

    let made = fx.sheet.take(made).unwrap();
    assert_eq!(made.slate.v, slate("12", "5", 1));
    assert_eq!(made.values.get(&id("iso")), Some(&Value::Number(800.0)));
    assert_eq!(fx.sheet.setups.len(), 2);
    let answers = fx.sheet.answers_of(made).unwrap();
    assert!(answers.values.is_empty(), "HDRI is asked again");
    assert_eq!(answers.setup, "5");
}

#[test]
fn new_setup_in_another_picture_restarts_the_take_number() {
    let (mut fx, take) = spec_sheet();

    let made = fx.sheet.new_setup_in(take, "13", "1", at(STAMP_A)).unwrap();

    let made = fx.sheet.take(made).unwrap();
    assert_eq!(made.slate.v, slate("13", "1", 1));
    assert_eq!(fx.sheet.answers_of(made).unwrap().setup, "1");
    assert!(fx
        .sheet
        .new_setup_in(take, "1 3", "1", at(STAMP_A))
        .is_err());
}

#[test]
fn the_setup_proposal_follows_the_picture() {
    let (mut fx, _) = spec_sheet();
    let day = fx.day;
    fx.sheet
        .add_take(day, slate("12", "9", 1), at(STAMP_A))
        .unwrap();
    fx.sheet
        .add_take(day, slate("13", "2", 1), at(STAMP_A))
        .unwrap();
    fx.sheet
        .add_take(day, slate("13", "x", 1), at(STAMP_A))
        .unwrap();

    // The highest in the picture plus one, not the last one made.
    assert_eq!(fx.sheet.setup_in(day, "12").unwrap(), "10");
    assert_eq!(fx.sheet.setup_in(day, "13").unwrap(), "3");
    // A picture without a take, or none typed yet, starts at 1.
    assert_eq!(fx.sheet.setup_in(day, "14").unwrap(), "1");
    assert_eq!(fx.sheet.setup_in(day, "").unwrap(), "1");
    // As typed: capitals and spaces do not matter.
    fx.sheet
        .add_take(day, slate("14A", "6", 1), at(STAMP_A))
        .unwrap();
    assert_eq!(fx.sheet.setup_in(day, " 14a ").unwrap(), "7");
}

#[test]
fn the_setup_proposal_counts_numbers_only() {
    let mut fx = fixture();
    let numeric = fx
        .sheet
        .add_take(fx.day, slate("12", "4", 1), at(STAMP_A))
        .unwrap();
    let letter = fx
        .sheet
        .add_take(fx.day, slate("12", "4A", 1), at(STAMP_A))
        .unwrap();

    assert_eq!(fx.sheet.propose_setup(numeric).unwrap(), "5");
    assert_eq!(fx.sheet.propose_setup(letter).unwrap(), "");
}

#[test]
fn a_gap_filled_later_names_the_takes_that_copied_it() {
    let mut fx = fixture();
    let first = first_take(&mut fx);
    let second = fx.sheet.next_take(first, at(STAMP_A)).unwrap();
    let third = fx.sheet.next_take(second, at(STAMP_A)).unwrap();
    let fourth = fx.sheet.next_take(third, at(STAMP_A)).unwrap();
    set(&mut fx.sheet, EntityKind::Take, fourth, "fps", json!(25));

    let fps = fx.sheet.gap_followers(first, &id("fps")).unwrap();
    let note = fx.sheet.gap_followers(first, &id("note")).unwrap();

    assert_eq!(fps, vec![second, third]);
    assert!(note.is_empty(), "a field not carried over is not offered");
}

#[test]
fn a_splat_new_since_the_take_before_is_a_change() {
    let mut fx = fixture();
    let first = first_take(&mut fx);
    let second = fx.sheet.next_take(first, at(STAMP_A)).unwrap();
    assert!(!fx.sheet.splat_changed(second).unwrap());

    let day = fx.sheet.take(first).unwrap().day_id;
    let splat = fx.sheet.add_splat(day, at(STAMP_A)).unwrap();
    fx.sheet
        .set_take_splat(second, Some(splat), at(STAMP_A))
        .unwrap();

    assert!(fx.sheet.splat_changed(second).unwrap());
    assert!(!fx.sheet.splat_changed(first).unwrap());
}

#[test]
fn a_deleted_splat_is_no_scan_and_no_change() {
    let mut fx = fixture();
    let first = first_take(&mut fx);
    let second = fx.sheet.next_take(first, at(STAMP_A)).unwrap();
    let day = fx.sheet.take(first).unwrap().day_id;
    let splat = fx.sheet.add_splat(day, at(STAMP_A)).unwrap();
    fx.sheet
        .set_take_splat(second, Some(splat), at(STAMP_A))
        .unwrap();

    fx.sheet
        .remove(EntityKind::Splat, splat, at(STAMP_A))
        .unwrap();

    assert!(
        !fx.sheet.splat_changed(second).unwrap(),
        "both takes have no scan"
    );
}

#[test]
fn a_tick_set_and_taken_back_is_no_change() {
    let mut fx = fixture();
    let first = first_take(&mut fx);
    let second = fx.sheet.next_take(first, at(STAMP_A)).unwrap();

    set(
        &mut fx.sheet,
        EntityKind::Take,
        second,
        "tripod",
        json!(true),
    );
    set(
        &mut fx.sheet,
        EntityKind::Take,
        second,
        "tripod",
        json!(false),
    );

    assert!(fx.sheet.changed_fields(second).unwrap().is_empty());
}

#[test]
fn changed_fields_are_the_ones_that_differ_from_the_previous_take() {
    let mut fx = fixture();
    let first = first_take(&mut fx);
    assert!(fx.sheet.changed_fields(first).unwrap().is_empty());

    let second = fx.sheet.next_take(first, at(STAMP_A)).unwrap();
    assert!(fx.sheet.changed_fields(second).unwrap().is_empty());

    // fps was empty before, aperture 2.8 -> 4: both differ, in template order.
    set(
        &mut fx.sheet,
        EntityKind::Take,
        second,
        "aperture",
        json!(4),
    );
    set(&mut fx.sheet, EntityKind::Take, second, "fps", json!(25));
    let want = vec![id("fps"), id("aperture")];
    assert_eq!(fx.sheet.changed_fields(second).unwrap(), want);

    // Clearing a value is a change too.
    set(&mut fx.sheet, EntityKind::Take, second, "iso", Json::Null);
    let want = vec![id("iso"), id("fps"), id("aperture")];
    assert_eq!(fx.sheet.changed_fields(second).unwrap(), want);
}

#[test]
fn the_previous_take_is_the_one_created_right_before_in_the_day() {
    let mut fx = fixture();
    let a1 = first_take(&mut fx);
    let b1 = fx
        .sheet
        .add_take(fx.day, slate("12", "5", 1), at(STAMP_A))
        .unwrap();
    let a2 = fx.sheet.next_take(a1, at(STAMP_A)).unwrap();
    let other_day = fx.sheet.add_day("DT06", at(STAMP_A)).unwrap().id();
    let c1 = fx
        .sheet
        .add_take(other_day, slate("1", "1", 1), at(STAMP_A))
        .unwrap();

    assert!(fx.sheet.previous_take(a1).unwrap().is_none());
    assert_eq!(fx.sheet.previous_take(b1).unwrap().unwrap().id, a1);
    assert_eq!(fx.sheet.previous_take(a2).unwrap().unwrap().id, b1);
    // Another day does not count.
    assert!(fx.sheet.previous_take(c1).unwrap().is_none());
}

/// Take 1 of 12/4 with aperture 2.8, take 2 with 4.
fn two_takes(fx: &mut Fx) -> (Uuid, Uuid) {
    let t1 = first_take(fx);
    let t2 = fx.sheet.next_take(t1, at(STAMP_A)).unwrap();
    set(&mut fx.sheet, EntityKind::Take, t2, "aperture", json!(4));

    (t1, t2)
}

#[test]
fn the_first_take_of_a_new_setup_marks_what_changed_against_the_last_take() {
    let mut fx = fixture();
    let (_, t2) = two_takes(&mut fx);

    let made = fx.sheet.new_setup_in(t2, "12", "5", at(STAMP_A)).unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        made,
        "aperture",
        json!(5.6),
    );

    assert_eq!(fx.sheet.changed_fields(made).unwrap(), [id("aperture")]);
}

#[test]
fn next_take_carries_from_the_last_take_of_the_day_whichever_is_shown() {
    let mut fx = fixture();
    let (t1, t2) = two_takes(&mut fx);

    let t3 = fx.sheet.next_take(t1, at(STAMP_A)).unwrap();

    let take = fx.sheet.take(t3).unwrap();
    assert_eq!(take.slate.v.take, 3);
    assert_eq!(take.values.get(&id("aperture")), Some(&Value::Number(4.0)));
    assert_eq!(fx.sheet.previous_take(t3).unwrap().unwrap().id, t2);
    assert!(fx.sheet.changed_fields(t3).unwrap().is_empty());
}

#[test]
fn visible_fields_follow_order_enabled_and_condition() {
    let mut fx = fixture();
    let template = &fx.sheet.template;
    let mut values = Values::new();

    let ids: Vec<_> = template
        .visible(Level::Take, &values)
        .iter()
        .map(|f| f.id.0.clone())
        .collect();
    // Standard order of 6.1; `height` waits for the tripod; version 1 fields are off.
    let want = [
        "iso",
        "kelvin",
        "fps",
        "shutter",
        "lens",
        "aperture",
        "filter",
        "tripod",
        "osmo",
        "focus_start",
        "focus_end",
        "ring",
        "pattern",
    ];
    assert_eq!(ids, want);

    values.set(id("tripod"), Some(Value::Bool(true)), at(STAMP_A).mark);
    assert!(template
        .visible(Level::Take, &values)
        .iter()
        .any(|f| f.id == id("height")));
    // A false check hides it again.
    values.set(id("tripod"), Some(Value::Bool(false)), at(STAMP_A).mark);
    assert!(!template
        .visible(Level::Take, &values)
        .iter()
        .any(|f| f.id == id("height")));

    fx.sheet
        .add_field(Level::Take, "Notiz", Kind::Text, at(STAMP_A))
        .unwrap();
    let last = fx
        .sheet
        .template
        .visible(Level::Take, &values)
        .pop()
        .unwrap();
    assert_eq!(last.label, Label::Text("Notiz".to_string()));
}

#[test]
fn an_empty_take_misses_the_required_fields_in_order() {
    let mut fx = fixture();
    let take = fx
        .sheet
        .add_take(fx.day, slate("1", "1", 1), at(STAMP_A))
        .unwrap();
    let names = |sheet: &Sheet| -> Vec<String> {
        sheet
            .gaps(Target::Take(take))
            .unwrap()
            .into_iter()
            .map(|g| g.field.unwrap().0)
            .collect()
    };

    // `height` is required but hidden without a tripod.
    assert_eq!(
        names(&fx.sheet),
        ["iso", "kelvin", "fps", "shutter", "lens", "aperture"]
    );

    set(&mut fx.sheet, EntityKind::Take, take, "tripod", json!(true));
    set(&mut fx.sheet, EntityKind::Take, take, "iso", json!(800));
    assert_eq!(
        names(&fx.sheet),
        ["kelvin", "fps", "shutter", "lens", "aperture", "height"]
    );
}

#[test]
fn a_complete_take_has_no_gaps() {
    let (fx, take) = spec_sheet();

    assert!(fx.sheet.gaps(Target::Take(take)).unwrap().is_empty());
}

#[test]
fn a_required_new_setup_field_counts_for_the_takes() {
    let (mut fx, take) = spec_sheet();
    let edit = FieldEdit {
        required: Some(true),
        ..FieldEdit::default()
    };
    fx.sheet
        .edit_field(&id("resolution"), edit.clone(), at(STAMP_A))
        .unwrap();
    // Still off: not asked.
    assert!(fx.sheet.gaps(Target::Take(take)).unwrap().is_empty());

    let on = FieldEdit {
        enabled: Some(true),
        ..edit
    };
    fx.sheet
        .edit_field(&id("resolution"), on, at(STAMP_A))
        .unwrap();

    let gaps = fx.sheet.gaps(Target::Take(take)).unwrap();
    assert_eq!(
        gaps,
        [Gap {
            field: Some(id("resolution")),
            kind: GapKind::Missing
        }]
    );
}

#[test]
fn unchecked_splat_reminders_are_gaps() {
    let mut fx = fixture();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    assert_eq!(fx.sheet.gaps(Target::Splat(splat)).unwrap().len(), 6);

    set(
        &mut fx.sheet,
        EntityKind::Splat,
        splat,
        "splat_pattern",
        json!(true),
    );
    set(
        &mut fx.sheet,
        EntityKind::Splat,
        splat,
        "splat_osmo",
        json!(false),
    );

    let gaps = fx.sheet.gaps(Target::Splat(splat)).unwrap();
    let names: Vec<_> = gaps.iter().map(|g| g.field.clone().unwrap().0).collect();
    assert_eq!(
        names,
        [
            "splat_colorcard",
            "splat_light",
            "splat_distometer",
            "splat_osmo",
            "splat_nikon"
        ]
    );
    assert!(gaps.iter().all(|g| g.kind == GapKind::Unchecked));
}

#[test]
fn a_twin_slate_is_a_gap_on_both_takes() {
    let (mut fx, take) = spec_sheet();
    let twin = fx
        .sheet
        .add_take(fx.day, slate("12", "4", 3), at(STAMP_A))
        .unwrap();

    for id in [take, twin] {
        let gaps = fx.sheet.gaps(Target::Take(id)).unwrap();
        assert!(gaps
            .iter()
            .any(|g| g.kind == GapKind::DuplicateSlate && g.field.is_none()));
    }
}

#[test]
fn open_lists_the_day_then_takes_then_splats() {
    let (mut fx, take) = spec_sheet();
    assert!(fx.sheet.open(fx.day).unwrap().is_empty());

    let empty = fx
        .sheet
        .add_take(fx.day, slate("12", "5", 1), at(STAMP_A))
        .unwrap();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let field = fx
        .sheet
        .add_field(Level::Day, "Wetter", Kind::Text, at(STAMP_A))
        .unwrap();
    let edit = FieldEdit {
        required: Some(true),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, edit, at(STAMP_A)).unwrap();

    let open = fx.sheet.open(fx.day).unwrap();

    let targets: Vec<_> = open.iter().map(|o| o.target).collect();
    assert_eq!(
        targets,
        [
            Target::Day(fx.day),
            Target::Take(empty),
            Target::Splat(splat)
        ]
    );
    assert!(!targets.contains(&Target::Take(take)));
}

fn light_fixture() -> (Fx, Uuid, Uuid) {
    let mut fx = fixture();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let take = fx
        .sheet
        .add_take(fx.day, slate("1", "1", 1), at(STAMP_A))
        .unwrap();

    (fx, splat, take)
}

fn light(fx: &mut Fx, splat: Uuid, splat_at: &str, take: Uuid, take_at: &str) -> Vec<LightWarning> {
    let edit = SplatEdit {
        time: Some(Some(stamp(splat_at))),
        ..SplatEdit::default()
    };
    fx.sheet.edit_splat(splat, edit, at(STAMP_A)).unwrap();
    fx.sheet
        .set_take_time(take, stamp(take_at), at(STAMP_A))
        .unwrap();

    fx.sheet.light_warnings(take).unwrap()
}

#[test]
fn the_light_warning_needs_a_gap_over_the_span_or_a_day_night_change() {
    let (mut fx, splat, take) = light_fixture();
    let (gap, night) = (LightWarning::GapTooLarge, LightWarning::DayNightChange);

    // 21:30 -> 22:30: 1 h, both night.
    let t = "2026-12-03T22:30:00+01:00";
    assert!(light(&mut fx, splat, "2026-12-03T21:30:00+01:00", take, t).is_empty());
    // 21:30 -> 23:30: exactly 2 h is not over the span.
    let t = "2026-12-03T23:30:00+01:00";
    assert!(light(&mut fx, splat, "2026-12-03T21:30:00+01:00", take, t).is_empty());
    // 21:30 -> 00:10: 2 h 40, both night.
    let t = "2026-12-04T00:10:00+01:00";
    assert_eq!(
        light(&mut fx, splat, "2026-12-03T21:30:00+01:00", take, t),
        [gap]
    );
    // 18:00 (day) -> 19:30 (day): 1 h 30.
    let t = "2026-12-03T19:30:00+01:00";
    assert!(light(&mut fx, splat, "2026-12-03T18:00:00+01:00", take, t).is_empty());
    // 18:00 -> 20:30: 2 h 30 and day to night.
    let t = "2026-12-03T20:30:00+01:00";
    assert_eq!(
        light(&mut fx, splat, "2026-12-03T18:00:00+01:00", take, t),
        [gap, night]
    );
    // 19:30 -> 20:10: 40 min but the window closes at 20:00.
    let t = "2026-12-03T20:10:00+01:00";
    assert_eq!(
        light(&mut fx, splat, "2026-12-03T19:30:00+01:00", take, t),
        [night]
    );
}

#[test]
fn only_the_last_splat_before_the_take_counts() {
    let (mut fx, early, take) = light_fixture();
    let late = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let after = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    for (splat, time) in [
        (early, "2026-12-03T10:00:00+01:00"),
        (late, "2026-12-03T14:30:00+01:00"),
        (after, "2026-12-03T16:00:00+01:00"),
    ] {
        let edit = SplatEdit {
            time: Some(Some(stamp(time))),
            ..SplatEdit::default()
        };
        fx.sheet.edit_splat(splat, edit, at(STAMP_A)).unwrap();
    }

    // Take at 15:00: last splat before it is 14:30, 30 min.
    fx.sheet
        .set_take_time(take, stamp("2026-12-03T15:00:00+01:00"), at(STAMP_A))
        .unwrap();
    assert!(fx.sheet.light_warnings(take).unwrap().is_empty());

    // Take at 13:00: last before it is 10:00, 3 h.
    fx.sheet
        .set_take_time(take, stamp("2026-12-03T13:00:00+01:00"), at(STAMP_A))
        .unwrap();
    assert_eq!(
        fx.sheet.light_warnings(take).unwrap(),
        [LightWarning::GapTooLarge]
    );

    // Take at 09:00: no splat before it.
    fx.sheet
        .set_take_time(take, stamp("2026-12-03T09:00:00+01:00"), at(STAMP_A))
        .unwrap();
    assert!(fx.sheet.light_warnings(take).unwrap().is_empty());
}

#[test]
fn a_take_warns_of_the_light_then_of_its_twin_and_a_splat_of_its_twin() {
    let (mut fx, splat, take) = light_fixture();
    let twin = fx
        .sheet
        .add_take(fx.day, slate("1", "1", 1), at(STAMP_A))
        .unwrap();
    let other = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let warnings = |fx: &Fx, target| fx.sheet.warnings(target).unwrap();

    // Splat 18:00 (day), take 20:30 (night): 2 h 30 and day to night, and 1/1 T1 twice.
    let t = "2026-12-03T20:30:00+01:00";
    light(&mut fx, splat, "2026-12-03T18:00:00+01:00", take, t);
    assert_eq!(
        warnings(&fx, Target::Take(take)),
        [
            "vfx.warn.light_gap",
            "vfx.warn.light_day_night",
            "vfx.warn.duplicate_slate"
        ]
    );
    // The twin and splat S2 were both made at 21:30: no light warning.
    assert_eq!(
        warnings(&fx, Target::Take(twin)),
        ["vfx.warn.duplicate_slate"]
    );
    assert!(warnings(&fx, Target::Splat(other)).is_empty());
    assert!(warnings(&fx, Target::Day(fx.day)).is_empty());

    // Two devices gave both splats the number 1.
    fx.sheet.splats.iter_mut().for_each(|s| s.number = 1);
    for id in [splat, other] {
        assert_eq!(
            warnings(&fx, Target::Splat(id)),
            ["vfx.warn.duplicate_slate"]
        );
    }
}

#[test]
fn a_time_input_starts_with_the_date_of_its_own_time() {
    let own = stamp("2026-12-04T00:30:00+01:00");
    let now = stamp("2026-12-05T10:00:00+01:00");

    assert_eq!(
        default_date(Some(&own), date(2026, 12, 3), &now),
        date(2026, 12, 4)
    );
}

#[test]
fn without_a_time_of_its_own_today_counts_while_the_shooting_day_is_today_or_yesterday() {
    let day = date(2026, 12, 3);

    // The shooting day itself, and the night after it (00:35 on the 4th).
    assert_eq!(
        default_date(None, day, &stamp("2026-12-03T21:30:00+01:00")),
        date(2026, 12, 3)
    );
    assert_eq!(
        default_date(None, day, &stamp("2026-12-04T00:35:00+01:00")),
        date(2026, 12, 4)
    );
    // Entered two days later: the shooting day's own date, not today's.
    assert_eq!(
        default_date(None, day, &stamp("2026-12-05T09:00:00+01:00")),
        day
    );
}

#[test]
fn a_shooting_day_in_the_future_keeps_its_own_date() {
    let now = stamp("2026-12-01T09:00:00+01:00");

    assert_eq!(
        default_date(None, date(2026, 12, 3), &now),
        date(2026, 12, 3)
    );
}

#[test]
fn a_typed_time_is_read_in_the_offset_of_the_first_take_of_its_day() {
    let mut fx = fixture();
    let first = fx
        .sheet
        .add_first_take(fx.day, slate("1", "1", 1), at(STAMP_A))
        .unwrap();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let setup = fx
        .sheet
        .answers_of(fx.sheet.take(first).unwrap())
        .unwrap()
        .id;
    let empty = fx.sheet.add_day("DT06", at(STAMP_A)).unwrap().id();
    // The phone moved on to summer time after midnight; a later take is made in it.
    let now = stamp("2026-12-04T03:00:00+02:00");
    let later = fx.sheet.next_take(first, at(&now.to_string())).unwrap();
    let (winter, summer) = (jiff::tz::offset(1), jiff::tz::offset(2));

    for (kind, id) in [
        (EntityKind::Take, later),
        (EntityKind::Splat, splat),
        (EntityKind::Setup, setup),
        (EntityKind::Day, fx.day),
    ] {
        assert_eq!(
            fx.sheet.offset_of(kind, id, now).unwrap(),
            winter,
            "{kind:?}"
        );
    }
    // No take on the day, or no day at all: the clock's.
    let lens = fx.sirui;
    assert_eq!(
        fx.sheet.offset_of(EntityKind::Day, empty, now).unwrap(),
        summer
    );
    assert_eq!(
        fx.sheet.offset_of(EntityKind::Lens, lens, now).unwrap(),
        summer
    );
}
