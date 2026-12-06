//! Focus as a distance (LF-14, LF-18): the old text read up per register, unreadable text
//! kept and read as itself, the read-up agreeing with the merge.

use super::replicas::{base, join, Rep};
use super::*;

const START: &str = "focus_start";
const END: &str = "focus_end";

fn metres(n: f64) -> Value {
    Value::Distance(Distance {
        reach: Reach::Finite(n),
        unit: Unit::M,
    })
}

fn infinite() -> Value {
    Value::Distance(Distance {
        reach: Reach::Infinite,
        unit: Unit::M,
    })
}

/// The sheet as schema 6 kept it: the focus fields are text.
fn old(rep: &mut Rep) {
    rep.sheet.schema = 6;
    for field in &mut rep.sheet.template.fields {
        if [START, END].contains(&field.id.as_str()) {
            field.kind = Kind::Text;
            field.suggestions = vec!["2,4 m".into()];
        }
    }
}

/// A focus text typed on an old device at `secs`.
fn typed(rep: &mut Rep, secs: i64, take: Uuid, field: &str, text: &str) {
    let mark = rep.now(secs).mark;
    let take = rep.sheet.takes.iter_mut().find(|t| t.id == take).unwrap();
    take.values
        .set(FieldId::new(field), Some(Value::Text(text.into())), mark);
}

/// The stored value, deleted takes included.
fn value(sheet: &Sheet, take: Uuid, field: &str) -> Option<Value> {
    let take = sheet.takes.iter().find(|t| t.id == take).unwrap();
    take.values.get(&FieldId::new(field)).cloned()
}

#[test]
fn old_focus_text_reads_as_metres() {
    let cases = [
        ("2,4 m", Some(metres(2.4))),
        ("2.4m", Some(metres(2.4))),
        ("8 ft", Some(metres(2.44))),
        ("8'", Some(metres(2.44))),
        ("240 cm", Some(metres(2.4))),
        ("3", Some(metres(3.0))),
        ("∞", Some(infinite())),
        ("unendlich", Some(infinite())),
        ("Wand", None),
        ("-1 m", None),
    ];

    for (text, want) in cases {
        let got = Distance::from_old_text(text).map(Value::Distance);
        assert_eq!(got, want, "{text}");
    }
}

#[test]
fn reach_round_trips_in_json_and_yaml() {
    for value in [metres(2.4), infinite()] {
        let json = serde_json::to_string(&value).unwrap();
        let yaml = serde_norway::to_string(&value).unwrap();

        assert_eq!(
            serde_json::from_str::<Value>(&json).unwrap(),
            value,
            "{json}"
        );
        assert_eq!(
            serde_norway::from_str::<Value>(&yaml).unwrap(),
            value,
            "{yaml}"
        );
    }
    let inf = serde_json::to_string(&infinite()).unwrap();
    assert!(inf.contains(r#""reach":"inf""#), "{inf}");
    assert!(serde_json::from_str::<Value>(
        r#"{"type":"distance","value":{"reach":-1,"unit":"m"}}"#
    )
    .is_err());
}

#[test]
fn read_up_converts_focus_text_and_keeps_its_mark() {
    let (mut rep, _, take) = base();
    old(&mut rep);
    typed(&mut rep, 30, take, START, "2,4 m");
    typed(&mut rep, 31, take, END, "Wand");

    let up = rep.sheet.clone().read_up().unwrap();

    assert_eq!(up.schema, SCHEMA);
    assert_eq!(value(&up, take, START), Some(metres(2.4)));
    assert_eq!(
        value(&up, take, END),
        Some(Value::Text("Wand".into())),
        "stays until a distance replaces it"
    );
    let field = up.template.field(&FieldId::new(START)).unwrap();
    assert_eq!(field.kind, Kind::Distance);
    assert!(field.suggestions.is_empty());
    assert_eq!(up.high(), rep.sheet.high(), "no new mark");
}

#[test]
fn read_up_agrees_with_the_merge() {
    let (mut a, _, take) = base();
    old(&mut a);
    let mut b = a.fork(2);
    typed(&mut a, 30, take, START, "Wand");
    typed(&mut b, 40, take, START, "Tür");
    typed(&mut a, 50, take, END, "2,4 m");
    typed(&mut b, 45, take, END, "3 m");

    let merged_then_up = join(&a.sheet, &b.sheet).read_up().unwrap();
    let up_then_merged = join(
        &a.sheet.clone().read_up().unwrap(),
        &b.sheet.clone().read_up().unwrap(),
    );

    assert_eq!(merged_then_up, up_then_merged);
    assert_eq!(
        value(&merged_then_up, take, START),
        Some(Value::Text("Tür".into()))
    );
    assert_eq!(value(&merged_then_up, take, END), Some(metres(2.4)));
}

#[test]
fn new_sheet_asks_focus_as_a_distance_pair_in_metres() {
    let sheet = new_sheet("Mythos");
    let start = sheet.template.field(&FieldId::new(START)).unwrap();
    let end = sheet.template.field(&FieldId::new(END)).unwrap();

    assert_eq!(start.kind, Kind::Distance);
    assert_eq!(sheet.template.pair_of(start).map(|f| &f.id), Some(&end.id));
    assert_eq!(sheet.settings.v.focus_unit, Unit::M);
}

#[test]
fn a_page_sets_a_distance_and_infinity() {
    let (mut rep, _, take) = base();

    rep.put(
        30,
        EntityKind::Take,
        take,
        START,
        json!({"reach": 2.4, "unit": "ft"}),
    );
    rep.put(
        31,
        EntityKind::Take,
        take,
        END,
        json!({"reach": "inf", "unit": "m"}),
    );

    let ft = Value::Distance(Distance {
        reach: Reach::Finite(2.4),
        unit: Unit::Ft,
    });
    assert_eq!(rep.take_value(take, START), Some(ft));
    assert_eq!(rep.take_value(take, END), Some(infinite()));
    let bad = rep.edit(32, |s, now| {
        s.set_value(
            EntityKind::Take,
            take,
            &FieldId::new(START),
            &json!({"reach": -2, "unit": "m"}),
            now,
        )
    });
    assert!(bad.is_err());
    let text = rep.edit(33, |s, now| {
        s.set_value(
            EntityKind::Take,
            take,
            &FieldId::new(START),
            &json!("Wand"),
            now,
        )
    });
    assert!(text.is_err(), "old text is read, never set");
}

#[test]
fn own_fields_cannot_be_distances_yet() {
    let (mut rep, _, _) = base();

    let added = rep.edit(30, |s, now| {
        s.add_field(Level::Take, "Weite", Kind::Distance, now)
    });
    let field = rep
        .edit(31, |s, now| {
            s.add_field(Level::Take, "Weite", Kind::Number { unit: None }, now)
        })
        .unwrap();
    let edit = FieldEdit {
        kind: Some(Kind::Distance),
        ..FieldEdit::default()
    };
    let retyped = rep.edit(32, |s, now| s.edit_field(&field, edit, now));

    assert!(matches!(added, Err(VfxError::KindNotOffered("distance"))));
    let offered: Vec<&str> = Kind::ALL
        .iter()
        .filter(|k| k.for_own_fields())
        .map(Kind::name)
        .collect();
    assert!(!offered.contains(&"distance"));
    assert!(matches!(retyped, Err(VfxError::KindNotOffered("distance"))));
}

#[test]
fn schema_6_settings_read_with_metres() {
    let json = r#"{"scan_gap_h": 2.0, "day_start": "06:00:00", "day_end": "20:00:00"}"#;

    let settings: Settings = serde_json::from_str(json).unwrap();

    assert_eq!(settings.focus_unit, Unit::M);
    assert_eq!(settings.first_day, "DT01");
}

#[test]
fn unreadable_focus_text_stays_through_merges_and_exports_as_text() {
    let (mut a, _, take) = base();
    old(&mut a);
    let mut b = a.fork(2);
    typed(&mut a, 30, take, START, "Wand");
    typed(&mut b, 31, take, END, "Tür");

    let merged = join(
        &a.sheet.clone().read_up().unwrap(),
        &b.sheet.clone().read_up().unwrap(),
    );

    assert_eq!(
        value(&merged, take, START),
        Some(Value::Text("Wand".into()))
    );
    assert_eq!(value(&merged, take, END), Some(Value::Text("Tür".into())));
    let yaml = take_yaml(&merged, take).unwrap();
    assert!(
        yaml.contains("start: Wand") || yaml.contains("start: \"Wand\""),
        "{yaml}"
    );
}

#[test]
fn old_focus_text_is_not_carried_into_a_new_take() {
    let (mut rep, _, take) = base();
    old(&mut rep);
    typed(&mut rep, 30, take, START, "Wand");
    rep.sheet = rep.sheet.clone().read_up().unwrap();
    rep.put(
        31,
        EntityKind::Take,
        take,
        END,
        json!({"reach": 1.1, "unit": "m"}),
    );

    let next = rep.edit(40, |s, now| s.next_take(take, now)).unwrap();

    assert_eq!(
        value(&rep.sheet, next, START),
        None,
        "only a distance is carried"
    );
    assert_eq!(value(&rep.sheet, next, END), Some(metres(1.1)));
}

#[test]
fn a_typed_reach_is_new_input_unless_held_in_the_project_unit() {
    let fx = fixture();
    let eight = |unit| Distance {
        reach: Reach::Finite(8.0),
        unit,
    };

    let typed = fx.sheet.typed_distance(Reach::Finite(8.0), None);
    let carried = fx
        .sheet
        .typed_distance(Reach::Finite(8.0), Some(&eight(Unit::Ft)));
    let same = fx
        .sheet
        .typed_distance(Reach::Finite(8.0), Some(&eight(Unit::M)));

    assert_eq!(typed, Some(eight(Unit::M)));
    assert_eq!(
        carried,
        Some(eight(Unit::M)),
        "8 typed beside a carried 8 ft is 8 m"
    );
    assert_eq!(same, None, "the same distance again writes nothing");
    let far = Distance {
        reach: Reach::Infinite,
        unit: Unit::Ft,
    };
    assert_eq!(
        fx.sheet.typed_distance(Reach::Infinite, Some(&far)),
        None,
        "∞ is ∞ in any unit"
    );
}
