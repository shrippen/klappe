//! take.yaml, splat.yaml, drehtag.yaml, JSON, CSV, ZIP.

use super::*;

const SPEC_EXAMPLE: &str = r#"
schema: 3
klappe: {bild: "12", einstellung: "4", take: 3}
shot: null                     # the example's sheet has no Klappe link
drehtag: {name: "DT05", datum: "2026-12-03"}
uhrzeit: "2026-12-03T22:13:00+01:00"
splat: null                    # and no splat before the take
hero:
  datei: null                  # über die Klappe zugeordnet
  iso: 800
  weissabgleich_k: 3200
  fps: 25
  shutter: "180°"
objektiv:
  name: "SIRUI 75 mm 1,33x"
  brennweite_mm: 75
  anamorph: true
  squeeze: 1.33
  blende: 2.8
filter:
  - {name: "ND", staerke: "0.6"}
  - {name: "Pol", staerke: null}
kamera:
  stativ: true
  hoehe_cm: 142                # nur bei Stativ, sonst null
witness:
  datei: null                  # über die Klappe zugeordnet
  lief: true
fokus: {start: 2.4, ende: 1.1, einheit: "m"}
fokusring: {art: "band"}       # band | graviert
muster: {drin: true}
einstellung_neu:               # Felder der Ebene „Neue Einstellung“ dieser Einstellung
  hdri: true
"#;

const GOLDEN: &str = r#"schema: 3
klappe:
  bild: "12"
  einstellung: "4"
  take: 3
shot: null
drehtag:
  name: "DT05"
  datum: "2026-12-03"
uhrzeit: "2026-12-03T22:13:00+01:00"
splat: null
hero:
  datei: null
  iso: 800
  weissabgleich_k: 3200
  fps: 25
  shutter: "180°"
objektiv:
  name: "SIRUI 75 mm 1,33x"
  brennweite_mm: 75
  anamorph: true
  squeeze: 1.33
  blende: 2.8
filter:
  - {name: "ND", staerke: "0.6"}
  - {name: "Pol", staerke: null}
kamera:
  stativ: true
  hoehe_cm: 142
witness:
  datei: null
  lief: true
fokus:
  start: 2.4
  ende: 1.1
  einheit: "m"
fokusring:
  art: "band"
muster:
  drin: true
einstellung_neu:
  hdri: true
"#;

type Yaml = serde_norway::Value;

fn parse(text: &str) -> Yaml {
    serde_norway::from_str(text).unwrap()
}

/// Every number as a float, so `75` and `75.0` compare equal.
fn norm(v: Yaml) -> Yaml {
    match v {
        Yaml::Number(n) => Yaml::Number(n.as_f64().unwrap().into()),
        Yaml::Mapping(m) => Yaml::Mapping(m.into_iter().map(|(k, v)| (k, norm(v))).collect()),
        other => other,
    }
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

#[test]
fn take_yaml_is_the_example_of_6_1_in_content_and_key_order() {
    let (fx, take) = spec_sheet();
    let got = parse(&take_yaml(&fx.sheet, take).unwrap());
    let want = parse(SPEC_EXAMPLE);
    let (mut got_keys, mut want_keys) = (Vec::new(), Vec::new());
    key_paths(&got, "", &mut got_keys);
    key_paths(&want, "", &mut want_keys);

    assert_eq!(got_keys, want_keys);
    assert_eq!(norm(got), norm(want));
}

#[test]
fn take_yaml_golden_text() {
    let (fx, take) = spec_sheet();

    assert_eq!(take_yaml(&fx.sheet, take).unwrap(), GOLDEN);
}

#[test]
fn take_yaml_spherical_hidden_and_empty_values() {
    let (mut fx, take) = spec_sheet();
    fx.sheet.lenses[0].spec.v.optics = Optics::Spherical;
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "tripod",
        json!(false),
    );
    set(&mut fx.sheet, EntityKind::Take, take, "iso", Json::Null);
    set(&mut fx.sheet, EntityKind::Take, take, "osmo", Json::Null);
    set(&mut fx.sheet, EntityKind::Take, take, "ring", Json::Null);

    let text = take_yaml(&fx.sheet, take).unwrap();

    let v = parse(&text);
    assert_eq!(v["objektiv"]["anamorph"], Yaml::Bool(false));
    assert!(v["objektiv"]["squeeze"].is_null());
    // The height has a value but its condition (tripod) is off: null.
    assert!(v["kamera"]["hoehe_cm"].is_null());
    assert!(v["hero"]["iso"].is_null());
    assert!(v["fokusring"]["art"].is_null());
    // An unticked check is false.
    assert_eq!(v["witness"]["lief"], Yaml::Bool(false));
    assert!(text.contains("  squeeze: null\n"));
}

#[test]
fn new_setup_answers_are_written_into_every_take_of_the_setup() {
    let (mut fx, take) = spec_sheet();
    let second = fx.sheet.next_take(take, at(STAMP_A)).unwrap();

    let v = parse(&take_yaml(&fx.sheet, second).unwrap());

    assert_eq!(v["einstellung_neu"]["hdri"], Yaml::Bool(true));
    assert_eq!(v["klappe"]["take"], Yaml::Number(4.into()));
}

#[test]
fn switching_a_field_off_and_on_again_brings_the_value_back() {
    let (mut fx, take) = spec_sheet();
    let flip = |sheet: &mut Sheet, on: bool| {
        let edit = FieldEdit {
            enabled: Some(on),
            ..FieldEdit::default()
        };
        sheet
            .edit_field(&id("aperture"), edit, at(STAMP_A))
            .unwrap();
    };

    flip(&mut fx.sheet, false);
    let off = parse(&take_yaml(&fx.sheet, take).unwrap());
    assert!(off["objektiv"]
        .as_mapping()
        .unwrap()
        .get("blende")
        .is_none());

    flip(&mut fx.sheet, true);
    let on = parse(&take_yaml(&fx.sheet, take).unwrap());
    assert_eq!(on["objektiv"]["blende"].as_f64(), Some(2.8));
}

#[test]
fn a_user_field_is_exported_at_its_key() {
    let (mut fx, take) = spec_sheet();
    let field = fx
        .sheet
        .add_field(Level::Take, "Filter", Kind::Text, at(STAMP_A))
        .unwrap();
    let edit = FieldEdit {
        export_key: Some("zubehoer.nd".to_string()),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, edit, at(STAMP_A)).unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        &field.0,
        json!("ND 0.6"),
    );

    let text = take_yaml(&fx.sheet, take).unwrap();

    assert!(text.contains("zubehoer:\n  nd: \"ND 0.6\"\n"), "{text}");
}

#[test]
fn numbers_use_a_point_and_whole_numbers_none() {
    let (mut fx, take) = spec_sheet();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "aperture",
        json!(0.5),
    );
    set(&mut fx.sheet, EntityKind::Take, take, "fps", json!(23.976));

    let text = take_yaml(&fx.sheet, take).unwrap();

    assert!(text.contains("  blende: 0.5\n") && text.contains("  fps: 23.976\n"));
    assert!(text.contains("  iso: 800\n"));
}

#[test]
fn splat_yaml_is_6_2() {
    let mut fx = fixture();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    // Its time cleared: a splat without one.
    let cleared = SplatEdit {
        time: Some(None),
        ..SplatEdit::default()
    };
    fx.sheet.edit_splat(splat, cleared, at(STAMP_A)).unwrap();
    fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let third = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let edit = SplatEdit {
        room: Some("Salon".to_string()),
        light: Some("Nacht".to_string()),
        time: Some(Some(stamp("2026-12-03T21:30:00+01:00"))),
    };
    fx.sheet.edit_splat(third, edit, at(STAMP_A)).unwrap();
    for (field, on) in [
        ("splat_pattern", true),
        ("splat_colorcard", false),
        ("splat_light", true),
        ("splat_distometer", true),
        ("splat_osmo", true),
    ] {
        set(&mut fx.sheet, EntityKind::Splat, third, field, json!(on));
    }

    let text = splat_yaml(&fx.sheet, third).unwrap();

    let want = r#"schema: 2
splat: "S3"
drehtag:
  name: "DT05"
  datum: "2026-12-03"
raum: "Salon"
licht: "Nacht"
uhrzeit: "2026-12-03T21:30:00+01:00"
erinnerung:
  kalibriermuster: true
  farbtafel: false
  licht_wie_dreh: true
  distometer: true
  osmo: true
  nikon: false
"#;
    assert_eq!(text, want);
    let blank = parse(&splat_yaml(&fx.sheet, splat).unwrap());
    assert!(blank["uhrzeit"].is_null());
    assert_eq!(blank["splat"].as_str(), Some("S1"));
}

#[test]
fn drehtag_yaml_holds_the_enabled_day_fields() {
    let mut fx = fixture();
    let on = FieldEdit {
        enabled: Some(true),
        ..FieldEdit::default()
    };
    for field in ["after_backup", "after_clean_plate_clip"] {
        fx.sheet
            .edit_field(&id(field), on.clone(), at(STAMP_A))
            .unwrap();
    }
    set(
        &mut fx.sheet,
        EntityKind::Day,
        fx.day,
        "after_backup",
        json!(true),
    );
    set(
        &mut fx.sheet,
        EntityKind::Day,
        fx.day,
        "after_clean_plate_clip",
        json!("no"),
    );

    let text = drehtag_yaml(&fx.sheet, fx.day).unwrap();

    let want = r#"schema: 2
drehtag:
  name: "DT05"
  datum: "2026-12-03"
nachher:
  sicherung: true
  clean_plate_clip: "no"
"#;
    assert_eq!(text, want);
}

#[test]
fn csv_has_a_column_per_enabled_take_field() {
    let (mut fx, take) = spec_sheet();
    fx.sheet.next_take(take, at(STAMP_A)).unwrap();

    let csv = takes_csv(&fx.sheet, fx.day).unwrap();

    let lines: Vec<_> = csv.lines().collect();
    assert_eq!(
        lines[0],
        "bild,einstellung,take,shot,uhrzeit,splat,hero.iso,hero.weissabgleich_k,hero.fps,hero.shutter,objektiv,objektiv.blende,filter,kamera.stativ,kamera.hoehe_cm,witness.lief,fokus.start,fokus.ende,fokusring.art,muster.drin,fokus.einheit,einstellung_neu.hdri"
    );
    assert_eq!(
        lines[1],
        format!("12,4,3,,{TAKE_TIME},,800,3200,25,180°,\"SIRUI 75 mm 1,33x\",2.8,ND=0.6|Pol,true,142,true,2.4,1.1,band,true,m,true")
    );
    assert_eq!(lines.len(), 3, "header and two takes");
}

/// A box nobody ticked is false in `take.yaml`; the table left its cell empty, like "not asked".
#[test]
fn an_unticked_box_is_false_in_the_csv_too() {
    let mut fx = fixture();
    fx.sheet
        .add_take(fx.day, slate("1", "1", 1), at(STAMP_A))
        .unwrap();

    let csv = takes_csv(&fx.sheet, fx.day).unwrap();

    let lines: Vec<Vec<_>> = csv.lines().map(|l| l.split(',').collect()).collect();
    let cell = |name| lines[1][lines[0].iter().position(|c| *c == name).unwrap()];
    assert_eq!(cell("kamera.stativ"), "false", "{csv}");
    assert_eq!(
        cell("einstellung_neu.hdri"),
        "",
        "a question nobody answered"
    );
}

#[test]
fn json_holds_the_day_with_template_lenses_and_answers() {
    let (mut fx, _) = spec_sheet();
    let other = fx.sheet.add_day("DT06", at(STAMP_A)).unwrap().id();
    let elsewhere = fx
        .sheet
        .add_take(other, slate("1", "1", 1), at(STAMP_A))
        .unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        elsewhere,
        "lens",
        json!(fx.nikkor.to_string()),
    );

    let text = day_json(PROJECT, &fx.sheet, fx.day).unwrap();
    let back: Json = serde_json::from_str(&text).unwrap();

    assert_eq!(back["schema"], json!(EXPORT_SCHEMA));
    assert_eq!(back["project"], json!("Mythos Wartburg"));
    assert_eq!(
        back["template"].as_array().unwrap().len(),
        fx.sheet.template.fields.len()
    );
    assert_eq!(back["settings"]["scan_gap_h"], json!(2.0));
    let count = |key: &str| back[key].as_array().unwrap().len();
    assert_eq!((count("days"), count("takes"), count("setups")), (1, 1, 1));
    // Only the lens the day uses.
    assert_eq!(count("lenses"), 1);
    assert_eq!(back["lenses"][0]["id"], json!(fx.sirui.to_string()));
    // The day's values are plain: field id to value.
    let take = &back["takes"][0];
    assert_eq!(
        take["values"]["iso"],
        json!({"type": "number", "value": 800.0})
    );
    assert_eq!(take["slate"]["picture"], json!("12"));
}

#[test]
fn json_has_no_marks_and_no_deletion_status() {
    let (mut fx, take) = spec_sheet();
    set(&mut fx.sheet, EntityKind::Take, take, "iso", Json::Null);
    fx.sheet
        .remove(EntityKind::Lens, fx.nikkor, at(STAMP_A))
        .unwrap();

    let text = day_json(PROJECT, &fx.sheet, fx.day).unwrap();

    // Marks read `<secs>-<n>-<device>`; none of the keys that hold them is there either.
    for word in ["\"born\"", "\"at\"", "\"deleted\"", "-00000001\""] {
        assert!(!text.contains(word), "{word} in\n{text}");
    }
    let back: Json = serde_json::from_str(&text).unwrap();
    assert!(back["takes"][0]["values"].get("iso").is_none());
    // The device file is the one that has them, and only it is read.
    assert!(read_device(&text).is_err());
    assert!(device_yaml(&[fx.sheet.clone()])
        .unwrap()
        .contains("deleted:"));
}

/// Entries of a stored ZIP, read back through the local headers.
pub(super) fn unzip(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let u16_at = |at: usize| usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let mut out = Vec::new();
    let mut at = 0;
    while u32_at(at) == 0x0403_4B50 {
        let (size, name_len, extra) = (u32_at(at + 18), u16_at(at + 26), u16_at(at + 28));
        let name = String::from_utf8(bytes[at + 30..at + 30 + name_len].to_vec()).unwrap();
        let data_at = at + 30 + name_len + extra;
        out.push((name, bytes[data_at..data_at + size].to_vec()));
        at = data_at + size;
    }

    out
}

/// A day of 3 setups and 12 takes, two splats.
pub(super) fn acceptance_day() -> Fx {
    let (mut fx, first) = spec_sheet();
    let mut last = first;
    for _ in 0..3 {
        last = fx.sheet.next_take(last, at(STAMP_A)).unwrap();
    }
    for setup in ["5", "6"] {
        let mut take = fx
            .sheet
            .new_setup_in(last, "12", setup, at(STAMP_A))
            .unwrap();
        for _ in 0..3 {
            take = fx.sheet.next_take(take, at(STAMP_A)).unwrap();
        }
        last = take;
    }
    fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();

    fx
}

#[test]
fn zip_has_the_tree_of_lf_60() {
    let fx = acceptance_day();
    assert_eq!(fx.sheet.takes.len(), 12);

    let zip = zip_of(&fx.sheet, fx.day);

    let names: Vec<_> = unzip(&zip).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names[0], "DT05/Takes/12_4_T3/take.yaml");
    assert!(names.contains(&"DT05/Takes/12_5_T1/take.yaml".to_string()));
    assert!(names.contains(&"DT05/Takes/12_6_T4/take.yaml".to_string()));
    assert!(names.contains(&"DT05/Splats/S1/splat.yaml".to_string()));
    assert!(names.contains(&"DT05/Splats/S2/splat.yaml".to_string()));
    for file in ["drehtag.yaml", "datenblatt.json", "takes.csv"] {
        assert!(names.contains(&format!("DT05/{file}")), "{file}");
    }
    assert_eq!(names.len(), 12 + 2 + 3);
}

#[test]
fn every_take_yaml_of_the_zip_has_the_fixed_keys() {
    let fx = acceptance_day();

    for (name, bytes) in unzip(&zip_of(&fx.sheet, fx.day)) {
        if !name.ends_with("take.yaml") {
            continue;
        }
        let v = parse(std::str::from_utf8(&bytes).unwrap());
        for key in ["schema", "klappe", "drehtag", "uhrzeit"] {
            assert!(!v[key].is_null(), "{name}: {key}");
        }
        assert!(v["hero"]["datei"].is_null() && v["witness"]["datei"].is_null());
    }
}

#[test]
fn twin_slates_get_numbered_folders() {
    let (mut fx, _) = spec_sheet();
    fx.sheet
        .add_take(fx.day, slate("12", "4", 3), at(STAMP_A))
        .unwrap();
    fx.sheet
        .add_take(fx.day, slate("12", "4", 3), at(STAMP_A))
        .unwrap();
    // "12/4" and "12_4" are one name once cleaned.
    fx.sheet
        .add_take(fx.day, slate("12", "4/", 3), at(STAMP_A))
        .unwrap();

    let zip = zip_of(&fx.sheet, fx.day);

    let names: Vec<_> = unzip(&zip).into_iter().map(|(n, _)| n).collect();
    for folder in ["12_4_T3", "12_4_T3_2", "12_4_T3_3", "12_4__T3"] {
        let name = format!("DT05/Takes/{folder}/take.yaml");
        assert!(names.contains(&name), "{name} in {names:?}");
    }
}

#[test]
fn folder_names_cannot_leave_the_tree() {
    let (mut fx, take) = spec_sheet();
    fx.sheet.days[0].name.v = "../DT:05".to_string();
    fx.sheet
        .set_slate(take, slate("..", "a/b", 1), at(STAMP_A))
        .unwrap();

    let zip = zip_of(&fx.sheet, fx.day);

    let names: Vec<_> = unzip(&zip).into_iter().map(|(n, _)| n).collect();
    assert_eq!(day_folder(&fx.sheet.days[0]), "_DT_05");
    assert!(names
        .iter()
        .all(|n| n.starts_with("_DT_05/") && !n.contains("..")));
    assert!(names.contains(&"_DT_05/Takes/x_a_b_T1/take.yaml".to_string()));
}

#[test]
fn zip_holds_the_pdf_only_when_given() {
    let fx = fixture();
    let name = format!("{}/datenblatt.pdf", day_folder(&fx.sheet.days[0]));
    let with = day_zip(PROJECT, &fx.sheet, fx.day, &no_media, Some(b"%PDF-x")).unwrap();
    let without = zip_of(&fx.sheet, fx.day);

    let got = unzip(&with.bytes);
    assert_eq!(
        got.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, b)| b.as_slice()),
        Some(b"%PDF-x".as_slice())
    );
    assert!(unzip(&without).iter().all(|(n, _)| *n != name));
}

#[test]
fn zip_of_an_unknown_day_is_an_error() {
    let fx = fixture();

    assert!(matches!(
        day_zip(PROJECT, &fx.sheet, Uuid::new_v4(), &no_media, None),
        Err(VfxError::NotFound { .. })
    ));
}

/// Writes exports into `EXPORT_DIR` for a check with PyYAML and `zipfile`:
/// `EXPORT_DIR=<dir> cargo test -p klappe-datenblatt -- --ignored`. `take.yaml` is the spec
/// take; `lookalike-<n>.yaml` has free text YAML 1.1 misreads.
#[test]
#[ignore = "writes files for the PyYAML check"]
fn write_exports_for_python() {
    let dir = std::path::PathBuf::from(std::env::var("EXPORT_DIR").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let (mut fx, take) = spec_sheet();
    std::fs::write(dir.join("take.yaml"), take_yaml(&fx.sheet, take).unwrap()).unwrap();
    let inf = json!({"reach": "inf", "unit": "m"});
    set(&mut fx.sheet, EntityKind::Take, take, "focus_end", inf);
    std::fs::write(dir.join("far.yaml"), take_yaml(&fx.sheet, take).unwrap()).unwrap();

    for (n, value) in LOOKALIKES.iter().enumerate() {
        lookalike(&mut fx, take, value);
        let name = format!("lookalike-{n}.yaml");
        std::fs::write(dir.join(name), take_yaml(&fx.sheet, take).unwrap()).unwrap();
    }

    lookalike(&mut fx, take, "erste Zeile\ndatum: 2026-12-03 \"falsch\"");
    std::fs::write(dir.join("hard.yaml"), take_yaml(&fx.sheet, take).unwrap()).unwrap();

    let day = acceptance_day();
    std::fs::write(dir.join("day.zip"), zip_of(&day.sheet, day.day)).unwrap();
}

/// Free text that YAML 1.1 loaders read as a bool, date, sexagesimal or int.
const LOOKALIKES: [&str; 5] = ["no", "on", "2026-12-03", "1:30", "1_000"];

/// `text` as picture, setup, shutter and a free text field.
fn lookalike(fx: &mut Fx, take: Uuid, text: &str) {
    fx.sheet
        .set_slate(take, slate(text, text, 3), at(STAMP_A))
        .unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "shutter",
        json!(text),
    );
    // The colour profile, switched on: a free text field at `hero.farbraum`.
    let on = FieldEdit {
        enabled: Some(true),
        ..FieldEdit::default()
    };
    fx.sheet
        .edit_field(&id("hero_profile"), on, at(STAMP_A))
        .unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "hero_profile",
        json!(text),
    );
}

#[test]
fn lookalike_strings_are_double_quoted() {
    for value in LOOKALIKES {
        let (mut fx, take) = spec_sheet();
        lookalike(&mut fx, take, value);
        let text = take_yaml(&fx.sheet, take).unwrap();

        for line in [
            format!("  bild: \"{value}\"\n"),
            format!("  einstellung: \"{value}\"\n"),
            format!("  shutter: \"{value}\"\n"),
            format!("  farbraum: \"{value}\"\n"),
        ] {
            assert!(text.contains(&line), "{value}: {line:?} missing in\n{text}");
        }
    }
}

#[test]
fn hard_text_round_trips() {
    let (mut fx, take) = spec_sheet();
    let note = "erste Zeile\ndatum: 2026-12-03 \"falsch\"\u{2028}Ende";
    lookalike(&mut fx, take, note);

    let v = parse(&take_yaml(&fx.sheet, take).unwrap());

    assert_eq!(v["hero"]["farbraum"].as_str(), Some(note));
    assert_eq!(v["klappe"]["bild"].as_str(), Some(note));
}

#[test]
fn a_key_a_loader_would_misread_is_quoted() {
    let (mut fx, take) = spec_sheet();
    let field = fx
        .sheet
        .add_field(Level::Take, "Ja", Kind::Check, at(STAMP_A))
        .unwrap();
    let edit = FieldEdit {
        export_key: Some("no.1".to_string()),
        ..FieldEdit::default()
    };
    fx.sheet.edit_field(&field, edit, at(STAMP_A)).unwrap();

    let text = take_yaml(&fx.sheet, take).unwrap();

    assert!(text.contains("\"no\":\n  \"1\": false\n"), "{text}");
    assert!(parse(&text)["no"]["1"] == Yaml::Bool(false));
}

#[test]
fn the_shutter_is_stored_with_its_sign_and_a_point() {
    let (mut fx, take) = spec_sheet();
    let stored = |fx: &Fx| {
        fx.sheet
            .take(take)
            .unwrap()
            .values
            .get(&id("shutter"))
            .cloned()
    };

    for (typed, want) in [
        ("180", "180°"),
        ("172,8", "172.8°"),
        ("172.8°", "172.8°"),
        ("1/50", "1/50"),
        (" 90 ", "90°"),
        ("1/50 s", "1/50 s"),
    ] {
        set(
            &mut fx.sheet,
            EntityKind::Take,
            take,
            "shutter",
            json!(typed),
        );
        assert_eq!(stored(&fx), Some(Value::Text(want.to_string())), "{typed}");
    }
    // Another text field keeps what was typed.
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        "hero_profile",
        json!("2,4 m"),
    );
    let value = fx
        .sheet
        .take(take)
        .unwrap()
        .values
        .get(&id("hero_profile"))
        .cloned();
    assert_eq!(value, Some(Value::Text("2,4 m".to_string())));
}

#[test]
fn json_has_no_deleted_lens_no_deleted_field_and_no_mismatched_value() {
    let (mut fx, take) = spec_sheet();
    let field = fx
        .sheet
        .add_field(Level::Take, "Notiz", Kind::Text, at(STAMP_A))
        .unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        &field.0,
        json!("geheim"),
    );
    // A value of another type than its field, as a merge can leave one.
    let typed = fx
        .sheet
        .add_field(Level::Take, "Maß", Kind::Text, at(STAMP_A))
        .unwrap();
    set(
        &mut fx.sheet,
        EntityKind::Take,
        take,
        &typed.0,
        json!("viel"),
    );
    fx.sheet.template.fields.iter_mut().for_each(|f| {
        if f.id == typed {
            f.kind = Kind::Number { unit: None };
        }
    });
    fx.sheet
        .remove(EntityKind::Lens, fx.sirui, at(STAMP_A))
        .unwrap();
    fx.sheet.remove_field(&field, at(STAMP_A)).unwrap();

    let text = day_json(PROJECT, &fx.sheet, fx.day).unwrap();

    let back: Json = serde_json::from_str(&text).unwrap();
    let values = &back["takes"][0]["values"];
    assert!(
        !text.contains(&fx.sirui.to_string()),
        "deleted lens in\n{text}"
    );
    assert!(values.get("lens").is_none());
    assert!(!text.contains("geheim"));
    assert!(values.get(&field.0).is_none());
    assert!(values.get(&typed.0).is_none());
    assert!(values.get("iso").is_some());
}
