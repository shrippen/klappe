//! Joining two projects of one name (LF-05): the offer, reading as one, the united
//! template and lens list, edits that land in the older project.

use std::collections::BTreeSet;

use super::devices::{keyed, project, Dev};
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

/// Device 1 made project "Mythos" with day DT01 and a take, device 2 "mythos " (later) with
/// day DT02 and a take.
pub(super) fn two() -> Two {
    let (mut a, mut b) = (Dev::new(1, Vec::new()), Dev::new(2, Vec::new()));
    let p1 = project(&mut a, 5, "Mythos");
    let p2 = project(&mut b, 6, "mythos ");
    let d1 = a.day(10, p1, "DT01");
    let t1 = a.take(11, p1, d1, slate("12", "4", 1));
    let d2 = b.day(20, p2, "DT02");
    let t2 = b.take(21, p2, d2, slate("5", "1", 1));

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

fn merged() -> (Dev, Two) {
    let t = two();
    let dev = t.a.merged(&t.b, 3);

    (dev, t)
}

fn joined() -> (Dev, Two) {
    let (mut dev, t) = merged();
    dev.join_projects(50, t.p2, t.p1);

    (dev, t)
}

fn text(s: &str) -> Value {
    Value::Text(s.to_string())
}

pub(super) fn lens(
    dev: &mut Dev,
    secs: i64,
    project: Uuid,
    name: &str,
    focal: f64,
    optics: Optics,
) -> Uuid {
    let id = dev.edit(secs, project, |s, now| s.add_lens(name, now));
    let edit = LensEdit {
        focal_mm: Some(Some(focal)),
        optics: Some(optics),
        ..LensEdit::default()
    };
    dev.edit(secs + 1, project, |s, now| {
        s.edit_lens(id, edit, now).unwrap();
    });

    id
}

#[test]
fn a_single_project_reads_as_it_is_stored() {
    let t = two();

    assert_eq!(read_as_one(&t.a.sheets), t.a.sheets);
    assert_eq!(read_as_one(&t.b.sheets), t.b.sheets);
}

#[test]
fn two_projects_of_a_name_are_offered() {
    let (dev, t) = merged();

    let view = read_as_one(&dev.sheets);

    assert_eq!(view.len(), 2);
    assert_eq!(project_offers(&view), vec![(t.p1, t.p2)]);
}

#[test]
fn other_names_and_deleted_projects_are_not_offered() {
    let (mut dev, t) = merged();
    let other = project(&mut dev, 30, "Anderes");
    let gone = project(&mut dev, 31, "mythos");
    dev.edit(32, gone, |s, now| s.remove_project(now));
    assert_ne!(other, gone);

    assert_eq!(
        project_offers(&read_as_one(&dev.sheets)),
        vec![(t.p1, t.p2)]
    );
}

#[test]
fn joining_shows_one_project_with_the_days_of_both_and_copies_nothing() {
    let (dev, t) = joined();

    let view = read_as_one(&dev.sheets);

    assert_eq!(view.len(), 1);
    assert_eq!(view[0].id, t.p1);
    let days: Vec<_> = view[0].live_days().iter().map(|d| d.id).collect();
    assert_eq!(days, vec![t.d1, t.d2]);
    assert!(view[0].take(t.t1).is_ok() && view[0].take(t.t2).is_ok());
    assert!(project_offers(&view).is_empty());

    assert_eq!(dev.sheets.len(), 2);
    assert_eq!(dev.stored(t.p1).days.len(), 1);
    assert_eq!(dev.stored(t.p2).days.len(), 1);
    assert_eq!(dev.stored(t.p2).belongs.links(), vec![t.p1]);
    assert!(dev.stored(t.p1).belongs.links().is_empty());
}

#[test]
fn the_older_project_is_the_target_whatever_the_order_of_the_call() {
    let (mut dev, t) = merged();

    dev.join_projects(50, t.p1, t.p2);

    assert_eq!(dev.stored(t.p2).belongs.links(), vec![t.p1]);
}

#[test]
fn a_project_is_not_joined_into_itself_or_twice() {
    let (mut dev, t) = joined();
    let now = dev.now(60);

    assert!(join_projects(&mut dev.sheets, t.p1, t.p1, now).is_err());
    assert!(join_projects(&mut dev.sheets, t.p1, t.p2, now).is_err());
}

#[test]
fn name_and_settings_take_the_later_change() {
    let mut t = two();
    t.b.edit(60, t.p2, |s, now| {
        s.project = Reg::new("Mythos Wartburg".to_string(), now.mark);
    });
    let settings = Settings {
        scan_gap_h: 3.5,
        ..Settings::default()
    };
    t.a.edit(70, t.p1, |s, now| {
        s.settings = Reg::new(settings.clone(), now.mark);
    });
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    assert_eq!(flat.project.v, "Mythos Wartburg");
    assert_eq!(flat.settings.v, settings);
}

#[test]
fn fields_of_a_level_key_and_kind_become_one_field() {
    let mut t = two();
    let f1 = keyed(&mut t.a, 30, t.p1, Level::Take, Kind::Text, "notiz");
    let f2 = keyed(&mut t.b, 31, t.p2, Level::Take, Kind::Text, "notiz");
    t.a.put(40, t.p1, EntityKind::Take, t.t1, &f1.0, json!("alt"));
    t.b.put(41, t.p2, EntityKind::Take, t.t2, &f2.0, json!("neu"));
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);
    let flat = dev.flat(t.p1);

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
    let (dev, t) = joined();

    assert_eq!(
        dev.flat(t.p1).template.fields.len(),
        Template::standard().fields.len()
    );
}

#[test]
fn fields_of_another_level_stay_apart() {
    let mut t = two();
    let take = keyed(&mut t.a, 30, t.p1, Level::Take, Kind::Text, "notiz");
    let splat = keyed(&mut t.b, 31, t.p2, Level::Splat, Kind::Text, "notiz");
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);
    let flat = dev.flat(t.p1);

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
    let f1 = keyed(
        &mut t.a,
        30,
        t.p1,
        Level::Take,
        kind(&["rot", "blau"]),
        "farbe",
    );
    keyed(
        &mut t.b,
        31,
        t.p2,
        Level::Take,
        kind(&["blau", "gruen"]),
        "farbe",
    );
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);
    let flat = dev.flat(t.p1);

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
    let f1 = keyed(&mut t.a, 30, t.p1, Level::Take, Kind::Text, "wert");
    let f2 = keyed(
        &mut t.b,
        31,
        t.p2,
        Level::Take,
        Kind::Number { unit: None },
        "wert",
    );
    t.b.put(40, t.p2, EntityKind::Take, t.t2, &f2.0, json!(7));
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);
    let flat = dev.flat(t.p1);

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
    let f1 = keyed(&mut t.a, 30, t.p1, Level::Take, Kind::Text, "notiz");
    let f2 = keyed(&mut t.b, 31, t.p2, Level::Take, Kind::Text, "notiz");
    let mut dev = t.a.merged(&t.b, 3);
    dev.join_projects(40, t.p1, t.p2);

    // One take with a value under each id, the younger id's the later.
    let (m1, m2) = (dev.now(60).mark, dev.now(70).mark);
    let sheet = dev.sheets.iter_mut().find(|s| s.id == t.p1).unwrap();
    let take = sheet.takes.iter_mut().find(|x| x.id == t.t1).unwrap();
    take.values.set(f1.clone(), Some(text("erste")), m1);
    take.values.set(f2.clone(), Some(text("zweite")), m2);

    assert_eq!(dev.text(t.p1, t.t1, &f1.0), Some("zweite".to_string()));

    // And the older id's, when it is the later.
    let m3 = dev.now(90).mark;
    let sheet = dev.sheets.iter_mut().find(|s| s.id == t.p1).unwrap();
    let take = sheet.takes.iter_mut().find(|x| x.id == t.t1).unwrap();
    take.values.set(f1.clone(), Some(text("dritte")), m3);

    assert_eq!(dev.text(t.p1, t.t1, &f1.0), Some("dritte".to_string()));
}

#[test]
fn lenses_of_a_name_focal_length_and_optics_become_one_else_two() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, t.p1, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let l2 = lens(&mut t.b, 31, t.p2, "sirui 75", 75.0, Optics::Anamorphic133);
    let n1 = lens(&mut t.a, 32, t.p1, "Nikkor", 35.0, Optics::Spherical);
    let n2 = lens(&mut t.b, 33, t.p2, "Nikkor", 50.0, Optics::Spherical);
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    let ids: Vec<_> = flat.live_lenses().iter().map(|l| l.id).collect();
    assert_eq!(ids.len(), 3);
    assert!(ids.contains(&l1) && !ids.contains(&l2));
    assert!(ids.contains(&n1) && ids.contains(&n2));
    assert_eq!(flat.same_name_lenses(), vec!["Nikkor".to_string()]);
}

#[test]
fn a_take_of_the_younger_project_reads_the_united_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, t.p1, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let l2 = lens(&mut t.b, 31, t.p2, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.b.put(
        40,
        t.p2,
        EntityKind::Take,
        t.t2,
        "lens",
        json!(l2.to_string()),
    );
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    let field = flat.template.field(&id("lens")).unwrap();
    let values = &flat.take(t.t2).unwrap().values;
    assert_eq!(flat.read(field, values), Some(&Value::Lens(l1)));
    let yaml = take_yaml(&flat, t.t2).unwrap();
    assert!(yaml.contains("SIRUI 75"), "{yaml}");
}

#[test]
fn edits_after_joining_land_in_the_older_project() {
    let (mut dev, t) = joined();

    let day = dev.day(60, t.p1, "DT09");
    dev.edit(61, t.p1, |s, now| {
        s.project = Reg::new("Neu".to_string(), now.mark);
    });
    let field = keyed(&mut dev, 62, t.p1, Level::Take, Kind::Text, "extra");
    let lens = lens(&mut dev, 64, t.p1, "Neu 24", 24.0, Optics::Spherical);
    dev.put(66, t.p1, EntityKind::Take, t.t2, "iso", json!(640));

    let (old, young) = (dev.stored(t.p1), dev.stored(t.p2));
    assert!(old.days.iter().any(|d| d.id == day));
    assert_eq!(old.project.v, "Neu");
    assert_eq!(young.project.v, "mythos ");
    assert!(old.template.fields.iter().any(|f| f.id == field));
    assert!(young.template.fields.iter().all(|f| f.id != field));
    assert!(old.lenses.iter().any(|l| l.id == lens));
    assert!(young.lenses.is_empty());
    assert_eq!(young.days.len(), 1);
    // A take that lives in the younger project is changed where it lives.
    assert!(young.take(t.t2).unwrap().values.contains_key(&id("iso")));
    assert!(old.takes.iter().all(|x| x.id != t.t2));
    assert_eq!(dev.flat(t.p1).project.v, "Neu");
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
    let f1 = keyed(
        &mut t.a,
        30,
        t.p1,
        Level::Take,
        kind(&["rot", "blau"]),
        "farbe",
    );
    keyed(
        &mut t.b,
        31,
        t.p2,
        Level::Take,
        kind(&["rot", "gruen"]),
        "farbe",
    );
    let mut dev = t.a.merged(&t.b, 3);
    dev.join_projects(40, t.p1, t.p2);

    dev.edit(60, t.p1, |s, now| {
        let edit = FieldEdit {
            kind: Some(kind(&["rot"])),
            required: Some(true),
            ..FieldEdit::default()
        };
        s.edit_field(&f1, edit, now).unwrap();
    });
    let field = dev.flat(t.p1).template.field(&f1).unwrap().clone();

    assert_eq!(field.kind, kind(&["rot"]));
    assert!(field.required);
}

#[test]
fn deleting_the_joined_project_hides_it_with_all_days() {
    let (mut dev, t) = joined();

    dev.edit(60, t.p1, |s, now| s.remove_project(now));
    let flat = dev.flat(t.p1);

    assert!(!flat.shown());
    assert!(flat.live_days().is_empty());
    assert_eq!(dev.stored(t.p2).days.len(), 1);
    assert!(dev.stored(t.p2).days[0].deleted.v.is_some());
}

#[test]
fn a_project_deleted_elsewhere_stays_for_what_was_joined_into_it_later() {
    let (mut a, t) = merged();
    let mut b = a.fork(4);
    a.edit(50, t.p1, |s, now| s.remove_project(now));
    b.join_projects(60, t.p1, t.p2);

    let flat = a.merged(&b, 5).flat(t.p1);

    assert!(flat.is_deleted());
    assert!(flat.shown());
    let days: Vec<_> = flat.live_days().iter().map(|d| d.id).collect();
    assert_eq!(days, vec![t.d2]);
}

#[test]
fn two_days_of_a_name_in_the_joined_projects_are_offered_and_can_be_joined() {
    let mut t = two();
    let d3 = t.b.day(30, t.p2, "dt01");
    let t3 = t.b.take(31, t.p2, d3, slate("9", "9", 1));
    let mut dev = t.a.merged(&t.b, 3);
    dev.join_projects(40, t.p1, t.p2);
    assert_eq!(dev.flat(t.p1).day_offers(), vec![(t.d1, d3)]);

    dev.join_days(50, t.p1, t.d1, d3);
    let flat = dev.flat(t.p1);

    assert!(flat.day_offers().is_empty());
    assert!(flat.takes_of(t.d1).any(|x| x.id == t3));
    // The belongs register is on the younger day, in the sheet that holds it.
    let held = dev.stored(t.p2).days.iter().find(|d| d.id == d3).unwrap();
    assert_eq!(held.belongs.links(), vec![t.d1]);
}

#[test]
fn the_joined_project_exports_its_days() {
    let (dev, t) = joined();
    let flat = dev.flat(t.p1);

    for (day, take) in [(t.d1, t.t1), (t.d2, t.t2)] {
        let files = names(&flat, day);
        assert_eq!(files.iter().filter(|n| n.ends_with("take.yaml")).count(), 1);
        assert!(take_yaml(&flat, take).is_ok());
    }
}

#[test]
fn chains_of_projects_resolve_to_the_oldest() {
    let mut t = two();
    let p3 = project(&mut t.b, 9, "MYTHOS");
    let d3 = t.b.day(30, p3, "DT03");
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, p3, t.p2);
    dev.join_projects(51, t.p2, t.p1);
    let view = read_as_one(&dev.sheets);

    assert_eq!(view.len(), 1);
    assert_eq!(view[0].id, t.p1);
    assert!(view[0].day(d3).is_ok());
}

#[test]
fn a_cycle_of_projects_cannot_form() {
    let (mut dev, t) = merged();

    // Corrupt data: each points at the other.
    let mark = Mark::new(5, 0, DeviceId::new(1));
    for sheet in &mut dev.sheets {
        let target = if sheet.id == t.p1 { t.p2 } else { t.p1 };
        sheet.belongs.add(target, mark);
    }
    let view = read_as_one(&dev.sheets);

    assert_eq!(view.len(), 1);
    assert_eq!(view[0].id, t.p1);
}

#[test]
fn the_merge_laws_hold_with_joined_projects() {
    let (x, t) = merged();
    let (mut a, mut b, mut c) = (x.fork(4), x.fork(5), x.fork(6));
    a.join_projects(50, t.p1, t.p2);
    b.put(60, t.p2, EntityKind::Take, t.t2, "iso", json!(400));
    c.edit(70, t.p1, |s, now| s.remove_project(now));
    let join_lists = |l: &[Sheet], r: &[Sheet]| {
        let lr = merge_projects(l, r);
        assert_eq!(lr, merge_projects(r, l));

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
fn setup_answers_of_one_id_in_two_joined_projects_are_one_record() {
    let (dev, t) = merged();
    let (mut a, mut b) = (dev.fork(4), dev.fork(5));
    a.join_projects(50, t.p1, t.p2);

    // B adds 5/2 in its day and answers; A, not knowing, adds 5/2 in the joined view.
    let theirs = b.take(60, t.p2, t.d2, slate("5", "2", 1));
    let setup = {
        let flat = b.flat(t.p2);
        flat.answers_of(flat.take(theirs).unwrap()).unwrap().id
    };
    b.put(61, t.p2, EntityKind::Setup, setup, "hdri", json!(true));
    a.take(70, t.p1, t.d2, slate("5", "2", 2));

    for (x, y) in [(&a, &b), (&b, &a)] {
        let both = x.merged(y, 9);
        let flat = both.flat(t.p1);

        let answers = flat.answers_of(flat.take(theirs).unwrap()).unwrap();
        assert_eq!(answers.values.get(&id("hdri")), Some(&Value::Bool(true)));
        assert_eq!(flat.setups.iter().filter(|s| s.id == setup).count(), 1);
    }
}

#[test]
fn editing_a_united_lens_keeps_it_one_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, t.p1, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let l2 = lens(&mut t.b, 31, t.p2, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.b.put(
        40,
        t.p2,
        EntityKind::Take,
        t.t2,
        "lens",
        json!(l2.to_string()),
    );
    let mut dev = t.a.merged(&t.b, 3);
    dev.join_projects(50, t.p1, t.p2);

    dev.edit(60, t.p1, |s, now| {
        let edit = LensEdit {
            focal_mm: Some(Some(80.0)),
            ..LensEdit::default()
        };
        s.edit_lens(l1, edit, now).unwrap();
    });
    let flat = dev.flat(t.p1);

    assert_eq!(flat.live_lenses().len(), 1);
    assert_eq!(flat.lens(l1).unwrap().spec.v.focal_mm, Some(80.0));
    let field = flat.template.field(&id("lens")).unwrap();
    let values = &flat.take(t.t2).unwrap().values;
    assert_eq!(flat.read(field, values), Some(&Value::Lens(l1)));
}

#[test]
fn a_later_creation_beats_an_older_deletion_of_a_united_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, t.p1, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.a.edit(35, t.p1, |s, now| {
        s.remove(EntityKind::Lens, l1, now).unwrap()
    });
    lens(&mut t.b, 40, t.p2, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);

    assert_eq!(dev.flat(t.p1).live_lenses().len(), 1);
}

#[test]
fn a_later_deletion_beats_an_older_creation_of_a_united_lens() {
    let mut t = two();
    let l1 = lens(&mut t.a, 30, t.p1, "SIRUI 75", 75.0, Optics::Anamorphic133);
    lens(&mut t.b, 31, t.p2, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.a.edit(50, t.p1, |s, now| {
        s.remove(EntityKind::Lens, l1, now).unwrap()
    });
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);

    assert!(dev.flat(t.p1).live_lenses().is_empty());
}

#[test]
fn a_later_creation_beats_an_older_deletion_of_a_united_field() {
    let mut t = two();
    let f1 = keyed(&mut t.a, 20, t.p1, Level::Take, Kind::Text, "wetter");
    t.a.edit(35, t.p1, |s, now| s.remove_field(&f1, now).unwrap());
    keyed(&mut t.b, 40, t.p2, Level::Take, Kind::Text, "wetter");
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);

    assert!(dev.flat(t.p1).template.field(&f1).is_some());
}

#[test]
fn three_projects_joined_in_parts_on_two_devices_are_one_project() {
    let t = two();
    let mut c = Dev::new(3, Vec::new());
    let p3 = project(&mut c, 7, "MYTHOS");
    let d3 = c.day(30, p3, "DT03");
    let dev = t.a.merged(&t.b, 8).merged(&c, 9);
    let (mut x, mut y) = (dev.fork(11), dev.fork(12));
    x.join_projects(50, p3, t.p1);
    let take = x.take(60, t.p1, d3, slate("9", "9", 1));
    y.join_projects(55, p3, t.p2);

    for (l, r) in [(&x, &y), (&y, &x)] {
        let both = l.merged(r, 13);
        let view = read_as_one(&both.sheets);

        assert_eq!(view.len(), 1);
        assert_eq!(view[0].id, t.p1);
        assert!(view[0].take(take).is_ok());
        assert_eq!(view[0].live_days().len(), 3);
    }
    let lists = |l: &[Sheet], r: &[Sheet]| {
        let lr = merge_projects(l, r);
        assert_eq!(lr, merge_projects(r, l));

        lr
    };
    let (p, q) = (&x.sheets, &y.sheets);
    assert_eq!(lists(p, p), *p);
    assert_eq!(lists(&lists(p, q), q), lists(p, q));
}
