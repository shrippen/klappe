//! Backup and restore.

use super::export::acceptance_day;
use super::*;

#[test]
fn sheet_survives_a_yaml_round_trip() {
    let (fx, _) = acceptance_day_with_user_field();

    let text = serde_norway::to_string(&fx.sheet).unwrap();
    let again: Sheet = serde_norway::from_value(serde_norway::from_str(&text).unwrap()).unwrap();

    assert_eq!(again, fx.sheet);
}

fn acceptance_day_with_user_field() -> (Fx, FieldId) {
    let mut fx = acceptance_day();
    let field = fx
        .sheet
        .add_field(
            Level::Take,
            "Filter",
            Kind::Choice {
                options: vec![ChoiceOption {
                    value: "nd".to_string(),
                    label: Label::Text("ND".to_string()),
                }],
            },
            at(STAMP_A),
        )
        .unwrap();
    let take = fx.sheet.takes[0].id;
    set(&mut fx.sheet, EntityKind::Take, take, &field.0, json!("nd"));
    let splat = fx.sheet.splats[0].id;
    set(
        &mut fx.sheet,
        EntityKind::Splat,
        splat,
        "splat_pattern",
        json!(true),
    );
    let day = fx.day;
    set(
        &mut fx.sheet,
        EntityKind::Day,
        day,
        "after_backup",
        json!(true),
    );

    (fx, field)
}

#[test]
fn backup_round_trip_and_schema_check() {
    let (fx, _) = acceptance_day_with_user_field();

    let back = restore(&backup_json(std::slice::from_ref(&fx.sheet)).unwrap()).unwrap();

    assert_eq!(back, [fx.sheet]);
    let newer = r#"{"schema": 9}"#;
    assert!(matches!(
        restore(newer),
        Err(VfxError::SchemaTooNew { found: 9, max: 8 })
    ));
    let older = r#"{"schema": 1}"#;
    assert!(matches!(
        restore(older),
        Err(VfxError::SchemaTooOld { found: 1, min: 4 })
    ));
    // Schema 3 was one project without the list: refused, not migrated.
    let before_projects = r#"{"schema": 3}"#;
    assert!(matches!(
        restore(before_projects),
        Err(VfxError::SchemaTooOld { found: 3, min: 4 })
    ));
    assert!(matches!(restore("{}"), Err(VfxError::NoSchema)));
}

#[test]
fn settings_need_a_span_of_zero_or_more_hours() {
    let ok = Settings::default();
    assert!(ok.validate().is_ok());

    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let settings = Settings {
            scan_gap_h: bad,
            ..Settings::default()
        };
        assert!(
            matches!(settings.validate(), Err(VfxError::BadSpan)),
            "{bad}"
        );
    }
}

#[test]
fn a_backup_with_a_bad_span_is_refused_and_one_check_serves_both_readers() {
    let mut sheet = fixture().sheet;
    sheet.settings.v.scan_gap_h = -2.0;
    let json = backup_json(&[sheet]).unwrap();

    assert!(matches!(restore(&json), Err(VfxError::BadSpan)));
    assert!(check_schema(Some(4)).is_ok());
    assert!(check_schema(Some(5)).is_ok());
    assert!(check_schema(Some(8)).is_ok());
    assert!(matches!(
        check_schema(Some(9)),
        Err(VfxError::SchemaTooNew { .. })
    ));
    assert!(matches!(
        check_schema(Some(1)),
        Err(VfxError::SchemaTooOld { .. })
    ));
    assert!(matches!(check_schema(None), Err(VfxError::NoSchema)));
}

#[test]
fn device_file_round_trip() {
    let (fx, _) = acceptance_day_with_user_field();

    let yaml = device_yaml(std::slice::from_ref(&fx.sheet)).unwrap();

    assert!(yaml.starts_with("schema: 8\nprojects:\n"), "{yaml}");
    assert_eq!(read_device(&yaml).unwrap(), [fx.sheet]);
    assert_eq!(read_device("schema: 4\nprojects: []\n").unwrap(), []);
}

#[test]
fn device_file_is_named_by_the_device() {
    assert_eq!(device_file(DeviceId::new(0x00ab_12cd)), "00ab12cd.yaml");
    assert_eq!(DEVICE_FOLDER, "unterwegs/vfx");
}

#[test]
fn device_file_of_newer_schema_or_with_conflict_is_refused() {
    assert!(matches!(
        read_device("schema: 9\nprojects: []\n"),
        Err(VfxError::SchemaTooNew { found: 9, max: 8 })
    ));
    assert!(matches!(
        read_device("projects: []\n"),
        Err(VfxError::NoSchema)
    ));

    let conflict = "schema: 4\n<<<<<<< HEAD\nprojects: []\n=======\nprojects: []\n>>>>>>> b\n";
    assert!(matches!(
        read_device(conflict),
        Err(VfxError::Conflict { line: 2 })
    ));
}

/// The data sheet of an older schema as phones on set hold it: 5 has no splat on the takes,
/// 4 no shot on the setups either, none before 8 has media.
fn older(sheet: &Sheet, schema: u32) -> String {
    let mut backup: Json =
        serde_json::from_str(&backup_json(std::slice::from_ref(sheet)).unwrap()).unwrap();
    backup["schema"] = json!(schema);
    let project = &mut backup["projects"][0];
    project["schema"] = json!(schema);
    project.as_object_mut().unwrap().remove("media");
    for take in project["takes"].as_array_mut().unwrap() {
        take.as_object_mut().unwrap().remove("splat");
    }
    if schema == 4 {
        for setup in project["setups"].as_array_mut().unwrap() {
            setup.as_object_mut().unwrap().remove("shot");
        }
    }

    backup.to_string()
}

#[test]
fn older_schemas_read_without_shot_or_splat_and_are_written_as_current() {
    let (fx, _) = acceptance_day_with_user_field();
    assert!(!fx.sheet.setups.is_empty());
    assert!(!fx.sheet.takes.is_empty());

    // What an older schema can hold: the takes without a splat.
    let mut want = fx.sheet.clone();
    for take in &mut want.takes {
        take.splat = Reg::zero(None);
    }

    for schema in [4, 5, 7] {
        let back = restore(&older(&fx.sheet, schema)).unwrap();

        assert_eq!(back, std::slice::from_ref(&want), "schema {schema}");
        assert!(back[0].setups.iter().all(|s| s.shot.v.is_none()));
        assert!(back[0].takes.iter().all(|t| t.splat.v.is_none()));
        assert_eq!(back[0].schema, SCHEMA);
        let device = device_yaml(&back).unwrap();
        assert!(
            device.starts_with(&format!("schema: {SCHEMA}\n")),
            "{device}"
        );
    }
}

#[test]
fn the_first_day_name_must_end_in_a_digit() {
    for bad in ["", "  ", "Tag"] {
        let settings = Settings {
            first_day: bad.to_string(),
            ..Settings::default()
        };
        assert!(
            matches!(settings.validate(), Err(VfxError::BadDayName)),
            "{bad:?}"
        );
    }

    for preset in DAY_PRESETS {
        let settings = Settings {
            first_day: preset.to_string(),
            ..Settings::default()
        };
        assert!(settings.validate().is_ok(), "{preset}");
    }
}
