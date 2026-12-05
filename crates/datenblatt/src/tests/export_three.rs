//! take.yaml schema 3 and takes.csv: focus as numbers with their unit (LF-14), the shot
//! (LF-73) and the splat (LF-17).

use super::*;

type Yaml = serde_norway::Value;

fn parse(text: &str) -> Yaml {
    serde_norway::from_str(text).unwrap()
}

/// Key paths in file order.
fn key_paths(v: &Yaml, prefix: &str, out: &mut Vec<String>) {
    let Yaml::Mapping(m) = v else {
        return;
    };
    for (k, v) in m {
        let path = format!("{prefix}/{}", k.as_str().unwrap());
        out.push(path.clone());
        key_paths(v, &path, out);
    }
}

/// The spec sheet's take with focus `from` and `to` (JSON distances, or null).
fn focus_of(from: serde_json::Value, to: serde_json::Value) -> Yaml {
    let (mut fx, take) = spec_sheet();
    set(&mut fx.sheet, EntityKind::Take, take, "focus_start", from);
    set(&mut fx.sheet, EntityKind::Take, take, "focus_end", to);

    parse(&take_yaml(&fx.sheet, take).unwrap())["fokus"].clone()
}

#[test]
fn focus_is_written_in_the_unit_of_from_else_to_with_infinity() {
    let ft = |n: f64| json!({"reach": n, "unit": "ft"});
    let m = |n: f64| json!({"reach": n, "unit": "m"});

    let mixed = focus_of(ft(8.0), m(2.4384));
    assert_eq!(mixed["einheit"].as_str(), Some("ft"), "from decides");
    assert_eq!(mixed["start"].as_f64(), Some(8.0));
    assert_eq!(
        mixed["ende"].as_f64(),
        Some(8.0),
        "rounded, not 7.999999999999999"
    );

    let only_to = focus_of(serde_json::Value::Null, ft(10.0));
    assert_eq!(only_to["einheit"].as_str(), Some("ft"), "else to");
    assert!(only_to["start"].is_null());

    let far = focus_of(m(2.0), json!({"reach": "inf", "unit": "m"}));
    assert_eq!(far["ende"].as_f64(), Some(f64::INFINITY));
}

#[test]
fn focus_infinity_is_dot_inf_in_take_yaml_and_inf_in_csv() {
    let (mut fx, take) = spec_sheet();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "focus_end",
        json!({"reach": "inf", "unit": "m"}),
    );

    let yaml = take_yaml(&fx.sheet, take).unwrap();
    let csv = takes_csv(&fx.sheet, fx.day).unwrap();

    assert!(yaml.contains("  ende: .inf\n"), "{yaml}");
    assert!(csv.lines().nth(1).unwrap().contains(",2.4,inf,"), "{csv}");
}

#[test]
fn an_empty_focus_names_the_project_unit() {
    let (mut fx, take) = spec_sheet();
    fx.sheet.settings.v.focus_unit = Unit::Ft;
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "focus_start",
        serde_json::Value::Null,
    );
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "focus_end",
        serde_json::Value::Null,
    );

    let fokus = parse(&take_yaml(&fx.sheet, take).unwrap())["fokus"].clone();

    assert_eq!(fokus["einheit"].as_str(), Some("ft"));
}

#[test]
fn take_yaml_names_the_shot_and_the_splat() {
    let (mut fx, take) = spec_sheet();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    fx.sheet
        .set_take_splat(take, Some(splat), at(STAMP_A))
        .unwrap();
    let shot = ShotRef {
        id: Some("k3m7q2xa".into()),
        number: "12.4".into(),
    };
    let slate = fx.sheet.take(take).unwrap().slate.v.clone();
    fx.sheet
        .set_shot(fx.day, &slate, Some(shot), at(STAMP_A))
        .unwrap();

    let got = parse(&take_yaml(&fx.sheet, take).unwrap());
    let csv = takes_csv(&fx.sheet, fx.day).unwrap();

    assert_eq!(got["shot"]["id"].as_str(), Some("k3m7q2xa"));
    assert_eq!(got["shot"]["nummer"].as_str(), Some("12.4"));
    assert_eq!(got["splat"].as_str(), Some("S1"));
    assert!(
        csv.lines().nth(1).unwrap().starts_with("12,4,3,12.4,"),
        "{csv}"
    );
}

#[test]
fn an_empty_take_has_the_fixed_keys_and_nulls() {
    let mut fx = fixture();
    let take = fx
        .sheet
        .add_take(fx.day, slate("1", "2", 3), at(STAMP_A))
        .unwrap();

    let v = parse(&take_yaml(&fx.sheet, take).unwrap());

    assert_eq!(v["schema"], Yaml::Number(3.into()));
    assert_eq!(v["klappe"]["take"], Yaml::Number(3.into()));
    assert!(
        v["shot"].is_null() && v["splat"].is_null(),
        "always written"
    );
    assert_eq!(v["uhrzeit"].as_str(), Some(STAMP_A));
    assert!(v["hero"]["datei"].is_null() && v["witness"]["datei"].is_null());
    assert!(v["objektiv"]["name"].is_null());
    assert!(v["einstellung_neu"]["hdri"].is_null());
}

#[test]
fn a_group_without_fields_goes_right_after_splat() {
    let mut fx = fixture();
    for field in ["iso", "kelvin", "fps", "shutter", "osmo"] {
        let off = FieldEdit {
            enabled: Some(false),
            ..FieldEdit::default()
        };
        fx.sheet.edit_field(&id(field), off, at(STAMP_A)).unwrap();
    }
    let take = fx
        .sheet
        .add_take(fx.day, slate("1", "1", 1), at(STAMP_A))
        .unwrap();

    let mut keys = Vec::new();
    key_paths(&parse(&take_yaml(&fx.sheet, take).unwrap()), "", &mut keys);

    assert_eq!(
        keys[..12],
        [
            "/schema",
            "/klappe",
            "/klappe/bild",
            "/klappe/einstellung",
            "/klappe/take",
            "/shot",
            "/drehtag",
            "/drehtag/name",
            "/drehtag/datum",
            "/uhrzeit",
            "/splat",
            "/hero"
        ]
    );
    assert_eq!(keys[12], "/hero/datei");
    assert_eq!(keys[13], "/witness");
}
