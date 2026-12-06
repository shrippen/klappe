//! Field input: the slate (LF-10), units and numbers (LF-14, NF-04), suggestions (LF-46),
//! the focus pair (LF-14, 6.1) and the splat reminders (LF-31, 6.2).

use super::*;

fn field<'a>(sheet: &'a Sheet, name: &str) -> &'a Field {
    sheet.template.field(&id(name)).unwrap()
}

fn texts(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn slate_input_uppercases_the_picture_and_strips_zeros_of_the_setup() {
    let got = Slate::from_input(" 12a ", "04", 3).unwrap();

    assert_eq!(got, slate("12A", "4", 3));
    assert_eq!(Slate::from_input("7", "0", 1).unwrap().setup, "0");
    assert_eq!(Slate::from_input("7", "000", 1).unwrap().setup, "0");
}

#[test]
fn slate_input_refuses_what_is_no_picture_or_setup() {
    for (picture, setup) in [
        ("", "1"),
        ("1 2", "1"),
        ("12/", "1"),
        ("12", ""),
        ("12", "4A"),
    ] {
        assert!(
            Slate::from_input(picture, setup, 1).is_err(),
            "{picture:?} {setup:?}"
        );
    }
}

#[test]
fn the_standard_template_shows_units_and_offers_presets() {
    let sheet = new_sheet("P");
    let unit = |name: &str| match &field(&sheet, name).kind {
        Kind::Number { unit } => unit.clone(),
        _ => None,
    };

    assert_eq!(unit("iso"), None);
    assert_eq!(unit("aperture").as_deref(), Some("f/"));
    assert_eq!(unit("fps").as_deref(), Some("fps"));
    assert_eq!(unit("kelvin").as_deref(), Some("K"));
    assert_eq!(unit("height").as_deref(), Some("cm"));

    let presets = [
        (
            "iso",
            texts(&["100", "200", "400", "800", "1600", "3200", "6400"]),
        ),
        (
            "aperture",
            texts(&["1.4", "2", "2.8", "4", "5.6", "8", "11", "16"]),
        ),
        (
            "fps",
            texts(&["23.976", "24", "25", "30", "48", "50", "60", "120"]),
        ),
        ("shutter", texts(&["45°", "90°", "172.8°", "180°", "360°"])),
        ("kelvin", texts(&["2700", "3200", "4300", "5600", "6500"])),
    ];
    for (name, want) in presets {
        assert_eq!(field(&sheet, name).suggestions, want, "{name}");
    }
    assert!(field(&sheet, "focus_start").suggestions.is_empty());
}

#[test]
fn a_number_with_comma_or_point_is_the_same_value() {
    let (mut fx, take) = spec_sheet();

    for text in ["2,8", "2.8", " 2,8 "] {
        set(
            &mut fx.sheet,
            EntityKind::Take,
            take,
            "aperture",
            json!(text),
        );
        let value = fx.sheet.take(take).unwrap().values.get(&id("aperture"));
        assert_eq!(value, Some(&Value::Number(2.8)), "{text}");
    }

    let bad = fx.sheet.set_value(
        EntityKind::Take,
        take,
        &id("aperture"),
        &json!("2,8,1"),
        at(STAMP_A),
    );
    assert!(bad.is_err());
}

#[test]
fn shutter_keeps_its_sign_and_takes_a_comma() {
    let (mut fx, take) = spec_sheet();
    let cases = [
        ("180", "180°"),
        ("1/50", "1/50"),
        ("172,8", "172.8°"),
        ("1/47,952", "1/47.952"),
    ];

    for (typed, stored) in cases {
        set(
            &mut fx.sheet,
            EntityKind::Take,
            take,
            "shutter",
            json!(typed),
        );
        let value = fx.sheet.take(take).unwrap().values.get(&id("shutter"));
        assert_eq!(value, Some(&Value::Text(stored.to_string())), "{typed}");
    }
}

#[test]
fn suggestions_are_checked_like_values_and_kept_per_field() {
    let mut fx = fixture();
    let edit = |list: &[&str]| FieldEdit {
        suggestions: Some(texts(list)),
        ..FieldEdit::default()
    };

    fx.sheet
        .edit_field(&id("aperture"), edit(&["1,2", "2", "2.0"]), at(STAMP_A))
        .unwrap();
    assert_eq!(
        field(&fx.sheet, "aperture").suggestions,
        texts(&["1.2", "2"])
    );

    let bad = fx
        .sheet
        .edit_field(&id("aperture"), edit(&["x"]), at(STAMP_A));
    assert!(bad.is_err());
    assert_eq!(
        field(&fx.sheet, "aperture").suggestions,
        texts(&["1.2", "2"])
    );

    fx.sheet
        .edit_field(
            &id("shutter"),
            edit(&["180", " 1/50 ", "1/50", ""]),
            at(STAMP_A),
        )
        .unwrap();
    assert_eq!(
        field(&fx.sheet, "shutter").suggestions,
        texts(&["180°", "1/50"])
    );

    let on_check = fx
        .sheet
        .edit_field(&id("tripod"), edit(&["a"]), at(STAMP_A));
    assert!(on_check.is_err());

    fx.sheet
        .edit_field(&id("shutter"), edit(&[]), at(STAMP_A))
        .unwrap();
    assert!(field(&fx.sheet, "shutter").suggestions.is_empty());
}

#[test]
fn start_and_end_of_the_focus_are_a_pair() {
    let sheet = new_sheet("P");
    let template = &sheet.template;

    let start = template.field(&id("focus_start")).unwrap();
    let end = template.field(&id("focus_end")).unwrap();

    assert_eq!(template.pair_of(start).map(|f| &f.id), Some(&end.id));
    assert!(template.pair_of(end).is_none());
    assert!(template.pair_of(field(&sheet, "shutter")).is_none());
    assert_eq!(start.export_key, "fokus.start");
    assert_eq!(end.export_key, "fokus.ende");
}

#[test]
fn the_distometer_reminder_stands_in_the_order_of_6_2() {
    let mut fx = fixture();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();

    let order: Vec<&str> = fx
        .sheet
        .template
        .active(Level::Splat)
        .iter()
        .map(|f| f.export_key.as_str())
        .collect();
    assert_eq!(
        order,
        [
            "erinnerung.kalibriermuster",
            "erinnerung.farbtafel",
            "erinnerung.licht_wie_dreh",
            "erinnerung.distometer",
            "erinnerung.osmo",
            "erinnerung.nikon",
        ]
    );

    let open = fx.sheet.gaps(Target::Splat(splat)).unwrap();
    assert!(open.iter().any(|g| g.field == Some(id("splat_distometer"))));
}

/// `Kind::ALL` is the one list of kinds: each once, its key the catalogue's `vfx.kind.<name>`,
/// its name the stored `type`.
#[test]
fn every_kind_is_listed_once_with_its_key_and_stored_name() {
    let names: Vec<&str> = Kind::ALL.iter().map(Kind::name).collect();
    assert_eq!(
        names,
        ["check", "yes_no", "text", "number", "choice", "lens", "filter", "time", "distance"]
    );

    for kind in Kind::ALL {
        assert_eq!(kind.key(), format!("vfx.kind.{}", kind.name()));
        let stored = serde_json::to_value(&kind).unwrap();
        assert_eq!(stored["type"], kind.name());
    }
}

#[test]
fn only_numbers_and_texts_take_suggestions() {
    assert!(Kind::Text.takes_suggestions());
    assert!(Kind::Number { unit: None }.takes_suggestions());
    assert!(!Kind::Check.takes_suggestions());
    assert!(!Kind::Distance.takes_suggestions());
}
