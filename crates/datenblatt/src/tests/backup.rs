//! Backup and restore.

use super::export::acceptance_day;
use super::*;

#[test]
fn sheet_survives_a_yaml_round_trip() {
    let (fx, _) = acceptance_day_with_user_field();

    let text = serde_yaml_ng::to_string(&fx.sheet).unwrap();
    let again: Sheet = serde_yaml_ng::from_value(serde_yaml_ng::from_str(&text).unwrap()).unwrap();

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
    let newer = r#"{"schema": 5}"#;
    assert!(matches!(
        restore(newer),
        Err(VfxError::SchemaTooNew { found: 5, max: 4 })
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
    assert!(matches!(
        check_schema(Some(5)),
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

    assert!(yaml.starts_with("schema: 4\nprojects:\n"), "{yaml}");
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
        read_device("schema: 5\nprojects: []\n"),
        Err(VfxError::SchemaTooNew { found: 5, max: 4 })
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
