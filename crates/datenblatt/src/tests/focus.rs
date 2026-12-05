//! Focus as a distance (LF-14, LF-18): the old text read up per register, unreadable text
//! moved to the note by an edit, the read-up agreeing with the merge.

use super::replicas::{base, join, Rep};
use super::*;

const START: &str = "focus_start";
const END: &str = "focus_end";
const NOTE: &str = "note";
/// The words before moved focus text, as the app's catalogue gives them (from, to).
const WORDS: [&str; 2] = ["Focus from: ", "Focus to: "];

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
        "stays for the note"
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
fn settle_moves_unreadable_focus_to_the_note_once() {
    let (mut rep, _, take) = base();
    old(&mut rep);
    typed(&mut rep, 30, take, START, "Wand");
    typed(&mut rep, 31, take, NOTE, "Gegenlicht");
    rep.sheet = rep.sheet.clone().read_up().unwrap();
    assert!(
        !rep.sheet
            .template
            .field(&FieldId::new(NOTE))
            .unwrap()
            .enabled
    );

    let moved = rep.edit(40, |s, now| s.settle_focus(now, WORDS)).unwrap();
    let again = rep.edit(41, |s, now| s.settle_focus(now, WORDS)).unwrap();

    assert!(moved);
    assert!(!again, "nothing left to move");
    assert_eq!(value(&rep.sheet, take, START), None);
    assert_eq!(
        value(&rep.sheet, take, NOTE),
        Some(Value::Text("Gegenlicht\nFocus from: Wand".into()))
    );
    assert!(
        rep.sheet
            .template
            .field(&FieldId::new(NOTE))
            .unwrap()
            .enabled
    );
}

#[test]
fn settle_reaches_deleted_takes_too() {
    let (mut rep, _, take) = base();
    old(&mut rep);
    typed(&mut rep, 30, take, END, "Wand");
    rep.edit(31, |s, now| s.remove(EntityKind::Take, take, now))
        .unwrap();
    rep.sheet = rep.sheet.clone().read_up().unwrap();

    rep.edit(40, |s, now| s.settle_focus(now, WORDS)).unwrap();

    assert_eq!(value(&rep.sheet, take, END), None);
    assert_eq!(
        value(&rep.sheet, take, NOTE),
        Some(Value::Text("Focus to: Wand".into()))
    );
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
}

#[test]
fn settle_changes_nothing_when_the_note_cannot_be_switched_on() {
    let (mut rep, _, take) = base();
    old(&mut rep);
    typed(&mut rep, 30, take, START, "Wand");
    rep.sheet = rep.sheet.clone().read_up().unwrap();
    // A field of one's own took the note's export key while the note was off.
    let own = rep
        .edit(31, |s, now| {
            s.add_field(Level::Take, "Notiz", Kind::Text, now)
        })
        .unwrap();
    let key = FieldEdit {
        export_key: Some("notizen".into()),
        ..FieldEdit::default()
    };
    rep.edit(32, |s, now| s.edit_field(&own, key, now)).unwrap();
    let before = rep.sheet.clone();

    let settled = rep.edit(40, |s, now| s.settle_focus(now, WORDS));

    assert!(settled.is_err());
    assert_eq!(rep.sheet, before, "nothing half done");
    assert_eq!(
        value(&rep.sheet, take, START),
        Some(Value::Text("Wand".into()))
    );
}
