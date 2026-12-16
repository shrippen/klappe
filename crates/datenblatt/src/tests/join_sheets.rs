//! Two sheets of one project (LF-05): reading as one, the united template and lens list, edits
//! that land in the older sheet.

use std::collections::BTreeSet;

use super::devices::{keyed, sheet, Dev};
use super::replicas::{join, names};
use super::*;

pub(super) struct Two {
    pub(super) a: Dev,
    pub(super) b: Dev,
    pub(super) p1: Uuid,
    pub(super) p2: Uuid,
    d1: Uuid,
    d2: Uuid,
    t1: Uuid,
    pub(super) t2: Uuid,
}

/// Device 1 made a sheet with day DT01 and a take, device 2 one of its own (later) with day DT02
/// and a take.
pub(super) fn two() -> Two {
    let (mut a, mut b) = (Dev::new(1, Vec::new()), Dev::new(2, Vec::new()));
    let p1 = sheet(&mut a, 5);
    let p2 = sheet(&mut b, 6);
    let d1 = a.day(10, "DT01");
    let t1 = a.take(11, d1, slate("12", "4", 1));
    let d2 = b.day(20, "DT02");
    let t2 = b.take(21, d2, slate("5", "1", 1));

    Two {
        a,
        b,
        p1,
        p2,
        d1,
        d2,
        t1,
        t2,
    }
}

fn joined() -> (Dev, Two) {
    let t = two();
    let dev = t.a.merged(&t.b, 3);

    (dev, t)
}

fn text(s: &str) -> Value {
    Value::Text(s.to_string())
}

pub(super) fn lens(dev: &mut Dev, secs: i64, name: &str, focal: f64, optics: Optics) -> Uuid {
    let id = dev.edit(secs, |s, now| s.add_lens(name, now));
    let edit = LensEdit {
        focal_mm: Some(Some(focal)),
        optics: Some(optics),
        ..LensEdit::default()
    };
    dev.edit(secs + 1, |s, now| {
        s.edit_lens(id, edit, now).unwrap();
    });

    id
}

#[test]
fn a_single_sheet_reads_as_it_is_stored() {
    let t = two();

    assert_eq!(read_as_one(&[]), None);
    assert_eq!(read_as_one(&t.a.sheets).as_ref(), t.a.sheets.first());
    assert_eq!(read_as_one(&t.b.sheets).as_ref(), t.b.sheets.first());
}

#[test]
fn two_sheets_read_as_one_with_the_days_of_both_and_copy_nothing() {
    let (dev, t) = joined();

    let view = dev.flat();

    assert_eq!(view.id, t.p1);
    let days: Vec<_> = view.live_days().iter().map(|d| d.id).collect();
    assert_eq!(days, vec![t.d1, t.d2]);
    assert!(view.take(t.t1).is_ok() && view.take(t.t2).is_ok());

    assert_eq!(dev.sheets.len(), 2);
    assert_eq!(dev.stored(t.p1).days.len(), 1);
    assert_eq!(dev.stored(t.p2).days.len(), 1);
}

#[test]
fn the_settings_take_the_later_change() {
    let mut t = two();
    let settings = Settings {
        scan_gap_h: 3.5,
        ..Settings::default()
    };
    t.a.edit(70, |s, now| {
        s.settings = Reg::new(settings.clone(), now.mark);
    });
    let dev = t.a.merged(&t.b, 3);

    let flat = dev.flat();

    assert_eq!(flat.settings.v, settings);
}

#[test]
fn fields_of_a_level_key_and_kind_become_one_field() {
    let mut t = two();
    let f1 = keyed(&mut t.a, 30, Level::Take, Kind::Text, "notiz");
    let f2 = keyed(&mut t.b, 31, Level::Take, Kind::Text, "notiz");
    t.a.put(40, EntityKind::Take, t.t1, &f1.0, json!("alt"));
    t.b.put(41, EntityKind::Take, t.t2, &f2.0, json!("neu"));
    let dev = t.a.merged(&t.b, 3);

    let flat = dev.flat();

    let notes: Vec<_> = flat
        .template
        .fields
        .iter()
        .filter(|f| f.export_key == "notiz")
        .collect();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].id, f1);
    assert!(flat.template.effective_off().is_empty());
    // The younger's value reads under the one field, and nothing is stored again.
    let read = |take| flat.take(take).unwrap().values.get(&f1).cloned();
    assert_eq!(read(t.t1), Some(text("alt")));
    assert_eq!(read(t.t2), Some(text("neu")));
    assert!(dev
        .stored(t.p2)
        .take(t.t2)
        .unwrap()
        .values
        .contains_key(&f2));
    assert!(!dev
        .stored(t.p2)
        .take(t.t2)
        .unwrap()
        .values
        .contains_key(&f1));
}

#[test]
fn standard_fields_stay_one_each() {
    let (dev, _) = joined();

    assert_eq!(
        dev.flat().template.fields.len(),
        Template::standard().fields.len()
    );
}

#[test]
fn fields_of_another_level_stay_apart() {
    let mut t = two();
    let take = keyed(&mut t.a, 30, Level::Take, Kind::Text, "notiz");
    let splat = keyed(&mut t.b, 31, Level::Splat, Kind::Text, "notiz");
    let dev = t.a.merged(&t.b, 3);

    let flat = dev.flat();

    assert!(flat.template.field(&take).is_some() && flat.template.field(&splat).is_some());
}

#[test]
fn a_choice_united_offers_the_values_of_both() {
    let mut t = two();
    let kind = |values: &[&str]| Kind::Choice {
        options: values
            .iter()
            .map(|v| ChoiceOption {
                value: v.to_string(),
                label: Label::Text(v.to_string()),
            })
            .collect(),
    };
    let f1 = keyed(&mut t.a, 30, Level::Take, kind(&["rot", "blau"]), "farbe");
    keyed(&mut t.b, 31, Level::Take, kind(&["blau", "gruen"]), "farbe");
    let dev = t.a.merged(&t.b, 3);

    let flat = dev.flat();

    let Kind::Choice { options } = &flat.template.field(&f1).unwrap().kind else {
        panic!("not a choice");
    };
    let values: Vec<_> = options.iter().map(|o| o.value.as_str()).collect();
    assert_eq!(values.len(), 3);
    for want in ["rot", "blau", "gruen"] {
        assert!(values.contains(&want), "{want} missing in {values:?}");
    }
}

#[test]
fn a_field_of_another_kind_with_the_same_key_stays_its_own_and_is_off() {
    let mut t = two();
    let f1 = keyed(&mut t.a, 30, Level::Take, Kind::Text, "wert");
    let f2 = keyed(
        &mut t.b,
        31,
        Level::Take,
        Kind::Number { unit: None },
        "wert",
    );
    t.b.put(40, EntityKind::Take, t.t2, &f2.0, json!(7));
    let dev = t.a.merged(&t.b, 3);

    let flat = dev.flat();

    assert!(flat.template.field(&f1).is_some() && flat.template.field(&f2).is_some());
    assert_eq!(flat.template.effective_off(), BTreeSet::from([f2.clone()]));
    // Its values stay.
    assert_eq!(
        flat.take(t.t2).unwrap().values.get(&f2),
        Some(&Value::Number(7.0))
    );
}

#[test]
fn values_under_both_ids_of_a_united_field_take_the_later_change() {
    let mut t = two();
    let f1 = keyed(&mut t.a, 30, Level::Take, Kind::Text, "notiz");
    let f2 = keyed(&mut t.b, 31, Level::Take, Kind::Text, "notiz");
    let mut dev = t.a.merged(&t.b, 3);

    // One take with a value under each id, the younger id's the later.
    let (m1, m2) = (dev.now(60).mark, dev.now(70).mark);
    let sheet = dev.sheets.iter_mut().find(|s| s.id == t.p1).unwrap();
    let take = sheet.takes.iter_mut().find(|x| x.id == t.t1).unwrap();
    take.values.set(f1.clone(), Some(text("erste")), m1);
    take.values.set(f2.clone(), Some(text("zweite")), m2);

    assert_eq!(dev.text(t.t1, &f1.0), Some("zweite".to_string()));

    // And the older id's, when it is the later.
    let m3 = dev.now(90).mark;
    let sheet = dev.sheets.iter_mut().find(|s| s.id == t.p1).unwrap();
    let take = sheet.takes.iter_mut().find(|x| x.id == t.t1).unwrap();
    take.values.set(f1.clone(), Some(text("dritte")), m3);

    assert_eq!(dev.text(t.t1, &f1.0), Some("dritte".to_string()));
}

#[test]
fn lenses_of_a_name_focal_length_and_optics_become_one_else_two() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let l2 = lens(&mut t.b, 31, "sirui 75", 75.0, Optics::Anamorphic133);
    let n1 = lens(&mut t.a, 32, "Nikkor", 35.0, Optics::Spherical);
    let n2 = lens(&mut t.b, 33, "Nikkor", 50.0, Optics::Spherical);
    let dev = t.a.merged(&t.b, 3);

    let flat = dev.flat();

    let ids: Vec<_> = flat.live_lenses().iter().map(|l| l.id).collect();
    assert_eq!(ids.len(), 3);
    assert!(ids.contains(&l1) && !ids.contains(&l2));
    assert!(ids.contains(&n1) && ids.contains(&n2));
    assert_eq!(flat.same_name_lenses(), vec!["Nikkor".to_string()]);
}

#[test]
fn a_take_of_the_younger_sheet_reads_the_united_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let l2 = lens(&mut t.b, 31, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.b.put(40, EntityKind::Take, t.t2, "lens", json!(l2.to_string()));
    let dev = t.a.merged(&t.b, 3);

    let flat = dev.flat();

    let field = flat.template.field(&id("lens")).unwrap();
    let values = &flat.take(t.t2).unwrap().values;
    assert_eq!(flat.read(field, values), Some(&Value::Lens(l1)));
    let yaml = take_yaml(&flat, t.t2).unwrap();
    assert!(yaml.contains("SIRUI 75"), "{yaml}");
}

#[test]
fn new_entries_land_in_the_older_sheet() {
    let (mut dev, t) = joined();

    let day = dev.day(60, "DT09");
    let field = keyed(&mut dev, 62, Level::Take, Kind::Text, "extra");
    let lens = lens(&mut dev, 64, "Neu 24", 24.0, Optics::Spherical);
    dev.put(66, EntityKind::Take, t.t2, "iso", json!(640));

    let (old, young) = (dev.stored(t.p1), dev.stored(t.p2));
    assert!(old.days.iter().any(|d| d.id == day));
    assert!(old.template.fields.iter().any(|f| f.id == field));
    assert!(young.template.fields.iter().all(|f| f.id != field));
    assert!(old.lenses.iter().any(|l| l.id == lens));
    assert!(young.lenses.is_empty());
    assert_eq!(young.days.len(), 1);
    // A take that lives in the younger sheet is changed where it lives.
    assert!(young.take(t.t2).unwrap().values.contains_key(&id("iso")));
    assert!(old.takes.iter().all(|x| x.id != t.t2));
}

#[test]
fn a_united_field_edited_in_the_joined_view_keeps_the_edit() {
    let mut t = two();
    let option = |v: &str| ChoiceOption {
        value: v.to_string(),
        label: Label::Text(v.to_string()),
    };
    let kind = |values: &[&str]| Kind::Choice {
        options: values.iter().map(|v| option(v)).collect(),
    };
    let f1 = keyed(&mut t.a, 30, Level::Take, kind(&["rot", "blau"]), "farbe");
    keyed(&mut t.b, 31, Level::Take, kind(&["rot", "gruen"]), "farbe");
    let mut dev = t.a.merged(&t.b, 3);

    dev.edit(60, |s, now| {
        let edit = FieldEdit {
            kind: Some(kind(&["rot"])),
            required: Some(true),
            ..FieldEdit::default()
        };
        s.edit_field(&f1, edit, now).unwrap();
    });
    let field = dev.flat().template.field(&f1).unwrap().clone();

    assert_eq!(field.kind, kind(&["rot"]));
    assert!(field.required);
}

#[test]
fn two_days_of_a_name_in_two_sheets_are_offered_and_can_be_joined() {
    let mut t = two();
    let d3 = t.b.day(30, "dt01");
    let t3 = t.b.take(31, d3, slate("9", "9", 1));
    let mut dev = t.a.merged(&t.b, 3);
    assert_eq!(dev.flat().day_offers(), vec![(t.d1, d3)]);

    dev.join_days(50, t.d1, d3);
    let flat = dev.flat();

    assert!(flat.day_offers().is_empty());
    assert!(flat.takes_of(t.d1).any(|x| x.id == t3));
    // The belongs register is on the younger day, in the sheet that holds it.
    let held = dev.stored(t.p2).days.iter().find(|d| d.id == d3).unwrap();
    assert_eq!(held.belongs.links(), vec![t.d1]);
}

#[test]
fn the_days_of_both_sheets_are_exported() {
    let (dev, t) = joined();
    let flat = dev.flat();

    for (day, take) in [(t.d1, t.t1), (t.d2, t.t2)] {
        let files = names(&flat, day);
        assert_eq!(files.iter().filter(|n| n.ends_with("take.yaml")).count(), 1);
        assert!(take_yaml(&flat, take).is_ok());
    }
}

#[test]
fn three_sheets_are_one_whatever_their_order() {
    let mut t = two();
    let mut c = Dev::new(4, Vec::new());
    sheet(&mut c, 9);
    let d3 = c.day(30, "DT03");
    t.b = t.b.merged(&c, 2);
    let mut dev = t.a.merged(&t.b, 3);

    let view = dev.flat();
    dev.sheets.reverse();

    assert_eq!(view.id, t.p1);
    assert!(view.day(d3).is_ok());
    assert_eq!(dev.flat(), view);
}

#[test]
fn the_merge_laws_hold_with_two_sheets() {
    let (x, t) = joined();
    let (a, mut b, mut c) = (x.fork(4), x.fork(5), x.fork(6));
    b.put(60, EntityKind::Take, t.t2, "iso", json!(400));
    c.edit(70, |s, now| s.add_lens("24 mm", now));
    let join_lists = |l: &[Sheet], r: &[Sheet]| {
        let lr = merge_sheets(l, r);
        assert_eq!(lr, merge_sheets(r, l));

        lr
    };
    let (p, q, r) = (&a.sheets, &b.sheets, &c.sheets);

    assert_eq!(join_lists(p, p), *p);
    assert_eq!(join_lists(&join_lists(p, q), q), join_lists(p, q));
    assert_eq!(
        join_lists(&join_lists(p, q), r),
        join_lists(p, &join_lists(q, r))
    );
    let _ = join;
}

#[test]
fn setup_answers_of_one_id_in_two_sheets_are_one_record() {
    let (dev, t) = joined();
    let (mut a, mut b) = (dev.fork(4), dev.fork(5));

    // B adds 5/2 in its day and answers; A, not knowing, adds 5/2 in the joined view.
    let theirs = b.take(60, t.d2, slate("5", "2", 1));
    let setup = {
        let flat = b.flat();
        flat.answers_of(flat.take(theirs).unwrap()).unwrap().id
    };
    b.put(61, EntityKind::Setup, setup, "hdri", json!(true));
    a.take(70, t.d2, slate("5", "2", 2));

    for (x, y) in [(&a, &b), (&b, &a)] {
        let both = x.merged(y, 9);
        let flat = both.flat();

        let answers = flat.answers_of(flat.take(theirs).unwrap()).unwrap();
        assert_eq!(answers.values.get(&id("hdri")), Some(&Value::Bool(true)));
        assert_eq!(flat.setups.iter().filter(|s| s.id == setup).count(), 1);
    }
}

#[test]
fn editing_a_united_lens_keeps_it_one_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let l2 = lens(&mut t.b, 31, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.b.put(40, EntityKind::Take, t.t2, "lens", json!(l2.to_string()));
    let mut dev = t.a.merged(&t.b, 3);

    dev.edit(60, |s, now| {
        let edit = LensEdit {
            focal_mm: Some(Some(80.0)),
            ..LensEdit::default()
        };
        s.edit_lens(l1, edit, now).unwrap();
    });
    let flat = dev.flat();

    assert_eq!(flat.live_lenses().len(), 1);
    assert_eq!(flat.lens(l1).unwrap().spec.v.focal_mm, Some(80.0));
    let field = flat.template.field(&id("lens")).unwrap();
    let values = &flat.take(t.t2).unwrap().values;
    assert_eq!(flat.read(field, values), Some(&Value::Lens(l1)));
}

#[test]
fn a_later_creation_beats_an_older_deletion_of_a_united_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.a.edit(35, |s, now| s.remove(EntityKind::Lens, l1, now).unwrap());
    lens(&mut t.b, 40, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let dev = t.a.merged(&t.b, 3);

    assert_eq!(dev.flat().live_lenses().len(), 1);
}

#[test]
fn a_later_deletion_beats_an_older_creation_of_a_united_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, "SIRUI 75", 75.0, Optics::Anamorphic133);
    lens(&mut t.b, 31, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.a.edit(50, |s, now| s.remove(EntityKind::Lens, l1, now).unwrap());
    let dev = t.a.merged(&t.b, 3);

    assert!(dev.flat().live_lenses().is_empty());
}

#[test]
fn a_later_creation_beats_an_older_deletion_of_a_united_field() {
    let mut t = two();
    let f1 = keyed(&mut t.a, 20, Level::Take, Kind::Text, "wetter");
    t.a.edit(35, |s, now| s.remove_field(&f1, now).unwrap());
    keyed(&mut t.b, 40, Level::Take, Kind::Text, "wetter");
    let dev = t.a.merged(&t.b, 3);

    assert!(dev.flat().template.field(&f1).is_some());
}
