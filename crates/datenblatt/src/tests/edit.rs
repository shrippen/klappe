//! Values, template, lens list, splats, deleting.

use super::*;

#[test]
fn a_value_of_the_wrong_type_is_refused_and_changes_nothing() {
    let (mut fx, take) = spec_sheet();
    let before = fx.sheet.clone();
    let bad = [
        ("iso", json!("fast")),
        ("tripod", json!(1)),
        ("shutter", json!(180)),
        ("ring", json!("gold")),
        ("lens", json!("not-a-uuid")),
        ("lens", json!(Uuid::new_v4().to_string())),
        ("nope", json!(1)),
        // A new-setup field on a take.
        ("hdri", json!(true)),
    ];

    for (field, value) in bad {
        let done = fx
            .sheet
            .set_value(EntityKind::Take, take, &id(field), &value, at(TAKE_TIME));
        assert!(done.is_err(), "{field} = {value}");
    }
    let done = fx.sheet.set_value(
        EntityKind::Lens,
        fx.sirui,
        &id("iso"),
        &json!(1),
        at(TAKE_TIME),
    );
    assert!(matches!(done, Err(VfxError::NoValues)));
    assert_eq!(fx.sheet, before);
}

#[test]
fn null_and_empty_text_clear_a_value() {
    let (mut fx, take) = spec_sheet();

    set(&mut fx.sheet, EntityKind::Take, take, "iso", Json::Null);
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "shutter",
        json!("  "),
    );

    let values = &fx.sheet.take(take).unwrap().values;
    assert!(!values.contains_key(&id("iso")) && !values.contains_key(&id("shutter")));
}

#[test]
fn a_value_edit_carries_the_mark_of_its_edit() {
    let (mut fx, take) = spec_sheet();
    let later = at("2026-12-03T23:00:00+01:00");

    let field = id("fps");
    fx.sheet
        .set_value(EntityKind::Take, take, &field, &json!(24), later)
        .unwrap();

    assert_eq!(fx.sheet.high(), later.mark);
    assert_eq!(
        fx.sheet.take(take).unwrap().values.get(&field),
        Some(&Value::Number(24.0))
    );
}

#[test]
fn a_switched_off_field_keeps_its_value() {
    let (mut fx, take) = spec_sheet();
    let off = FieldEdit {
        enabled: Some(false),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&id("iso"), off, at(STAMP_A)).unwrap();
    assert!(fx.sheet.gaps(Target::Take(take)).unwrap().is_empty());

    let on = FieldEdit {
        enabled: Some(true),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&id("iso"), on, at(STAMP_A)).unwrap();

    let value = fx.sheet.take(take).unwrap().values.get(&id("iso"));
    assert_eq!(value, Some(&Value::Number(800.0)));
}

#[test]
fn user_fields_are_added_edited_and_removed_with_their_values() {
    let (mut fx, take) = spec_sheet();
    let field = fx
        .sheet
        .add_field(Level::Take, "Filter", Kind::Text, at(STAMP_A))
        .unwrap();
    assert!(field.is_user());
    let order = |s: &Sheet| s.template.field(&field).unwrap().order;
    // Standard orders go in steps of 10, 30 take fields: the new one is after them.
    assert!(order(&fx.sheet) > 300);

    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        &field.0,
        json!("ND 0.6"),
    );
    let edit = FieldEdit {
        label: Some("ND-Filter".to_string()),
        export_key: Some("zubehoer.nd".to_string()),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, edit, at(STAMP_A)).unwrap();
    let got = fx.sheet.template.field(&field).unwrap();
    assert_eq!(got.label, Label::Text("ND-Filter".to_string()));
    assert_eq!(got.export_key, "zubehoer.nd");

    // Deleting hides the field and keeps its value; restoring brings both back.
    fx.sheet.remove_field(&field, at(STAMP_A)).unwrap();
    assert!(fx.sheet.template.field(&field).is_none());
    assert!(fx.sheet.take(take).unwrap().values.contains_key(&field));
    assert!(fx
        .sheet
        .template
        .of_level(Level::Take)
        .iter()
        .all(|f| f.id != field));
    let now = at(STAMP_A);
    undelete_field(&mut fx.sheet, &field, now);
    assert_eq!(
        fx.sheet.take(take).unwrap().values.get(&field),
        Some(&Value::Text("ND 0.6".to_string()))
    );
    assert!(fx.sheet.template.field(&field).is_some());
}

#[test]
fn a_standard_field_cannot_be_removed_or_retyped() {
    let mut fx = fixture();

    let removed = fx.sheet.remove_field(&id("iso"), at(STAMP_A));
    assert!(matches!(removed, Err(VfxError::StandardField(_))));
    let retype = FieldEdit {
        kind: Some(Kind::Text),
        ..FieldEdit::default()
    };
    let retyped = fx.sheet.edit_field(&id("iso"), retype, at(STAMP_A));
    assert!(matches!(retyped, Err(VfxError::StandardField(_))));
}

#[test]
fn export_keys_may_not_clash() {
    let mut fx = fixture();
    let before = fx.sheet.template.clone();
    let key = |k: &str| FieldEdit {
        export_key: Some(k.to_string()),
        ..FieldEdit::default()
    };

    // Same key as fps; below a leaf (`hero.iso.x`); a group over a leaf (`hero`); under
    // the lens key a lens writes itself; the app's own keys; an empty part.
    for bad in [
        "hero.fps",
        "hero.iso.x",
        "hero",
        "objektiv.name",
        "klappe",
        "hero.datei",
        "a..b",
        "",
    ] {
        let done = fx.sheet.edit_field(&id("kelvin"), key(bad), at(STAMP_A));
        assert!(matches!(done, Err(VfxError::BadKey(_))), "{bad:?}");
    }
    assert_eq!(fx.sheet.template, before);

    // `objektiv.blende` beside the lens is how the standard does it.
    fx.sheet
        .edit_field(&id("kelvin"), key("objektiv.kelvin"), at(STAMP_A))
        .unwrap();
}

#[test]
fn a_switched_off_field_does_not_block_its_key() {
    let mut fx = fixture();
    let off = FieldEdit {
        enabled: Some(false),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&id("fps"), off, at(STAMP_A)).unwrap();
    let key = FieldEdit {
        export_key: Some("hero.fps".to_string()),
        ..FieldEdit::default()
    };

    fx.sheet
        .edit_field(&id("kelvin"), key, at(STAMP_A))
        .unwrap();

    let on = FieldEdit {
        enabled: Some(true),
        ..FieldEdit::default()
    };
    assert!(fx.sheet.edit_field(&id("fps"), on, at(STAMP_A)).is_err());
}

#[test]
fn a_condition_must_be_a_check_of_the_same_level() {
    let mut fx = fixture();
    let cond = |c: &str| FieldEdit {
        condition: Some(Some(id(c))),
        ..FieldEdit::default()
    };

    for bad in ["iso", "hdri", "nope", "kelvin"] {
        let done = fx.sheet.edit_field(&id("kelvin"), cond(bad), at(STAMP_A));
        assert!(matches!(done, Err(VfxError::BadCondition(_))), "{bad}");
    }
    fx.sheet
        .edit_field(&id("kelvin"), cond("osmo"), at(STAMP_A))
        .unwrap();
    let clear = FieldEdit {
        condition: Some(None),
        ..FieldEdit::default()
    };
    fx.sheet
        .edit_field(&id("kelvin"), clear, at(STAMP_A))
        .unwrap();
    assert!(fx
        .sheet
        .template
        .field(&id("kelvin"))
        .unwrap()
        .condition
        .is_none());
}

#[test]
fn a_template_edit_carries_the_mark_of_its_edit() {
    let mut fx = fixture();
    let now = at(TAKE_TIME);

    let field = fx
        .sheet
        .add_field(Level::Splat, "Notiz", Kind::Text, now)
        .unwrap();
    assert_eq!(fx.sheet.template.field(&field).unwrap().at, now.mark);

    let later = at("2026-12-03T23:30:00+01:00");
    assert!(later.mark > now.mark);
    let off = FieldEdit {
        enabled: Some(false),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, off, later).unwrap();
    let got = fx.sheet.template.field(&field).unwrap();
    assert_eq!((got.born, got.at), (now.mark, later.mark));
    assert_ne!(got.at, now.mark);
}

#[test]
fn splats_count_per_day_and_do_not_reuse_numbers() {
    let mut fx = fixture();
    let other = fx.sheet.add_day("DT06", at(STAMP_A)).unwrap().id();
    let s1 = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let first_of_other = fx.sheet.add_splat(other, at(STAMP_A)).unwrap();

    fx.sheet.remove(EntityKind::Splat, s1, at(STAMP_A)).unwrap();
    let s3 = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();

    assert_eq!(fx.sheet.splat(first_of_other).unwrap().label(), "S1");
    assert_eq!(fx.sheet.splat(s3).unwrap().label(), "S3");
}

#[test]
fn deleting_a_day_takes_everything_of_it_along() {
    let (mut fx, _) = spec_sheet();
    let other = fx.sheet.add_day("DT06", at(STAMP_A)).unwrap().id();
    fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let kept = fx
        .sheet
        .add_take(other, slate("1", "1", 1), at(STAMP_A))
        .unwrap();

    fx.sheet
        .remove(EntityKind::Day, fx.day, at(STAMP_A))
        .unwrap();

    // Nothing is removed: the day, its takes and splats are marked deleted, hidden.
    assert_eq!(fx.sheet.live_days().len(), 1);
    assert_eq!(fx.sheet.days.len(), 2);
    assert!(fx.sheet.day(fx.day).is_err());
    assert_eq!(fx.sheet.takes.iter().filter(|t| !t.is_deleted()).count(), 1);
    assert_eq!(fx.sheet.takes_of(other).next().unwrap().id, kept);
    assert!(fx.sheet.splats.iter().all(|s| s.is_deleted()));
    assert_eq!(fx.sheet.takes.len(), 2);
    assert_eq!(fx.sheet.setups.len(), 2);
    assert!(fx
        .sheet
        .days
        .iter()
        .any(|d| d.id == fx.day && d.is_deleted()));
}

#[test]
fn a_deleted_lens_reads_as_empty_and_keeps_its_values_for_a_restore() {
    let (mut fx, take) = spec_sheet();

    fx.sheet
        .remove(EntityKind::Lens, fx.sirui, at(STAMP_A))
        .unwrap();

    // Hidden, the value stays and reads as empty.
    assert_eq!(fx.sheet.live_lenses().len(), 1);
    assert!(fx.sheet.lens(fx.sirui).is_err());
    let values = &fx.sheet.take(take).unwrap().values;
    assert!(values.contains_key(&id("lens")));
    let field = fx.sheet.template.field(&id("lens")).cloned().unwrap();
    assert_eq!(fx.sheet.read(&field, values), None);
    assert_eq!(
        fx.sheet.lens(fx.nikkor).unwrap().spec.v.name,
        "Nikkor 35 mm"
    );

    let now = at(STAMP_A);
    undelete(&mut fx.sheet, EntityKind::Lens, fx.sirui, now);
    let values = &fx.sheet.take(take).unwrap().values;
    assert_eq!(fx.sheet.read(&field, values), Some(&Value::Lens(fx.sirui)));
}

#[test]
fn set_slate_makes_the_answers_of_the_new_setup() {
    let (mut fx, take) = spec_sheet();

    fx.sheet
        .set_slate(take, slate("13", "1", 1), at(STAMP_A))
        .unwrap();

    assert_eq!(fx.sheet.take(take).unwrap().slate.v, slate("13", "1", 1));
    assert!(fx.sheet.answers_of(fx.sheet.take(take).unwrap()).is_some());
}

#[test]
fn an_unknown_day_or_take_is_not_found() {
    let mut fx = fixture();
    let nobody = Uuid::new_v4();

    assert!(fx
        .sheet
        .add_take(nobody, slate("1", "1", 1), at(STAMP_A))
        .is_err());
    assert!(fx.sheet.add_splat(nobody, at(STAMP_A)).is_err());
    assert!(fx.sheet.next_take(nobody, at(STAMP_A)).is_err());
    assert!(fx
        .sheet
        .remove(EntityKind::Take, nobody, at(STAMP_A))
        .is_err());
}

#[test]
fn the_standard_template_is_consistent_and_complete() {
    let template = Template::standard();

    template.check().unwrap();
    // 14 + 18 version-1 take fields, 1 + 14 new setup, 6 splat, 4 day.
    let count = |level| template.of_level(level).len();
    assert_eq!(count(Level::Take), 14 + 18);
    assert_eq!(count(Level::NewSetup), 1 + 14);
    assert_eq!(count(Level::Splat), 6);
    assert_eq!(count(Level::Day), 4);
    let on = template.fields.iter().filter(|f| f.enabled).count();
    assert_eq!(on, 14 + 1 + 6);
}

#[test]
fn a_new_splat_is_numbered_after_the_deleted_ones_too() {
    let mut fx = fixture();
    fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let s2 = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    fx.sheet.remove(EntityKind::Splat, s2, at(STAMP_A)).unwrap();

    // S2 may come back through a merge, so its number is taken.
    let s3 = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();

    assert_eq!(fx.sheet.splat(s3).unwrap().label(), "S3");
}

#[test]
fn a_kind_that_other_fields_use_as_a_condition_cannot_change() {
    let mut fx = fixture();
    let retype = FieldEdit {
        kind: Some(Kind::Text),
        ..FieldEdit::default()
    };
    let check = fx
        .sheet
        .add_field(Level::Take, "Flag", Kind::Check, at(STAMP_A))
        .unwrap();
    let cond = FieldEdit {
        condition: Some(Some(check.clone())),
        ..FieldEdit::default()
    };
    let dependent = fx
        .sheet
        .add_field(Level::Take, "Folge", Kind::Text, at(STAMP_A))
        .unwrap();
    fx.sheet.edit_field(&dependent, cond, at(STAMP_A)).unwrap();

    let done = fx.sheet.edit_field(&check, retype.clone(), at(STAMP_A));

    assert!(matches!(done, Err(VfxError::BadCondition(_))));
    assert_eq!(fx.sheet.template.field(&check).unwrap().kind, Kind::Check);
    // Without the condition it works.
    let clear = FieldEdit {
        condition: Some(None),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&dependent, clear, at(STAMP_A)).unwrap();
    fx.sheet.edit_field(&check, retype, at(STAMP_A)).unwrap();
}

fn weather(options: &[&str]) -> Kind {
    let options = options
        .iter()
        .map(|o| ChoiceOption {
            value: (*o).to_string(),
            label: Label::Text((*o).to_string()),
        })
        .collect();

    Kind::Choice { options }
}

#[test]
fn a_choice_that_left_the_options_reads_as_empty_and_comes_back_with_the_option() {
    let (mut fx, take) = spec_sheet();
    let field = fx
        .sheet
        .add_field(
            Level::Take,
            "Wetter",
            weather(&["sonne", "regen"]),
            at(STAMP_A),
        )
        .unwrap();
    let key = FieldEdit {
        export_key: Some("wetter".to_string()),
        required: Some(true),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, key, at(STAMP_A)).unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        &field.0,
        json!("regen"),
    );
    let filled = |fx: &Fx| fx.sheet.gaps(Target::Take(take)).unwrap().is_empty();
    assert!(take_yaml(&fx.sheet, take)
        .unwrap()
        .contains("wetter: \"regen\"\n"));
    assert!(filled(&fx));

    let other = FieldEdit {
        kind: Some(weather(&["sonne", "wolken"])),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, other, at(STAMP_A)).unwrap();

    // Still stored, but it reads as empty: not exported, a gap.
    let values = &fx.sheet.take(take).unwrap().values;
    assert_eq!(
        values.get(&field),
        Some(&Value::Choice("regen".to_string()))
    );
    assert!(take_yaml(&fx.sheet, take)
        .unwrap()
        .contains("wetter: null\n"));
    assert!(!filled(&fx));

    let back = FieldEdit {
        kind: Some(weather(&["sonne", "wolken", "regen"])),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, back, at(STAMP_A)).unwrap();
    assert!(take_yaml(&fx.sheet, take)
        .unwrap()
        .contains("wetter: \"regen\"\n"));
    assert!(filled(&fx));
}

#[test]
fn a_new_splat_has_the_time_it_was_made() {
    let mut fx = fixture();

    let splat = fx.sheet.add_splat(fx.day, at(TAKE_TIME)).unwrap();

    assert_eq!(
        fx.sheet.splat(splat).unwrap().time.v,
        Some(stamp(TAKE_TIME))
    );
}

#[test]
fn the_first_take_is_made_only_on_a_day_without_takes() {
    let mut fx = fixture();

    let first = fx
        .sheet
        .add_first_take(fx.day, slate("12", "4", 1), at(STAMP_A))
        .unwrap();
    let before = fx.sheet.clone();
    let again = fx
        .sheet
        .add_first_take(fx.day, slate("13", "1", 1), at(STAMP_A));

    assert_eq!(fx.sheet.take(first).unwrap().slate.v, slate("12", "4", 1));
    assert!(matches!(again, Err(VfxError::DayHasTakes)), "{again:?}");
    assert_eq!(fx.sheet, before);
    let nowhere = fx
        .sheet
        .add_first_take(Uuid::new_v4(), slate("1", "1", 1), at(STAMP_A));
    assert!(matches!(nowhere, Err(VfxError::NotFound { .. })));
}

#[test]
fn an_answer_goes_to_the_take_or_to_the_answers_of_its_setup() {
    let (fx, take) = spec_sheet();
    let setup = fx
        .sheet
        .answers_of(fx.sheet.take(take).unwrap())
        .unwrap()
        .id;
    let owner = |name: &str| fx.sheet.answer_owner(take, &id(name));

    assert_eq!(owner("iso").unwrap(), (EntityKind::Take, take));
    assert_eq!(owner("hdri").unwrap(), (EntityKind::Setup, setup));
    // Asked once per day or per splat, not with a take.
    for name in ["after_backup", "splat_osmo"] {
        assert!(
            matches!(owner(name), Err(VfxError::NotAnAnswer(_))),
            "{name}"
        );
    }
    assert!(matches!(owner("nope"), Err(VfxError::UnknownField(_))));
}
