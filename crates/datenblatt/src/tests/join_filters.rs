//! Joining projects (LF-05) with filters of one name (LF-48): they become one with the
//! strengths of both; values, edits and deletion follow the lens rules.

use super::devices::Dev;
use super::filters::filter_id;
use super::join_projects::{lens, two};
use super::*;

fn set_strengths(dev: &mut Dev, secs: i64, project: Uuid, filter: Uuid, strengths: &[&str]) {
    let edit = FilterEdit {
        strengths: Some(strengths.iter().map(|s| s.to_string()).collect()),
        ..FilterEdit::default()
    };
    dev.edit(secs, project, |s, now| {
        s.edit_filter(filter, edit, now).unwrap()
    });
}

fn nd_of(dev: &Dev, project: Uuid) -> Uuid {
    filter_id(dev.stored(project), "ND")
}

fn names_of(sheet: &Sheet) -> Vec<String> {
    sheet
        .live_filters()
        .iter()
        .map(|f| f.spec.v.name.clone())
        .collect()
}

#[test]
fn filters_of_a_name_become_one_with_the_strengths_of_both() {
    let mut t = two();
    let (n1, n2) = (nd_of(&t.a, t.p1), nd_of(&t.b, t.p2));
    set_strengths(&mut t.a, 30, t.p1, n1, &["0.3", "0.6"]);
    set_strengths(&mut t.b, 31, t.p2, n2, &["0.6", "3.0", "0.3"]);
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    assert_eq!(flat.live_filters().len(), 3);
    assert_eq!(
        flat.filter(n1).unwrap().spec.v.strengths,
        ["0.3", "0.6", "3.0"]
    );
    assert!(flat.filter(n2).is_err());
}

#[test]
fn a_take_of_the_younger_project_reads_the_united_filter() {
    let mut t = two();
    let (n1, n2) = (nd_of(&t.a, t.p1), nd_of(&t.b, t.p2));
    let value = json!([{"filter": n2.to_string(), "strength": "0.6"}]);
    t.b.put(40, t.p2, EntityKind::Take, t.t2, "filter", value);
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    let field = flat.template.field(&id("filter")).unwrap();
    let values = &flat.take(t.t2).unwrap().values;
    let used = FilterUse {
        filter: n1,
        strength: Some("0.6".to_string()),
    };
    assert_eq!(flat.read(field, values), Some(&Value::Filters(vec![used])));
}

#[test]
fn editing_a_united_filter_reaches_every_copy_and_keeps_it_one() {
    let t = two();
    let (n1, n2) = (nd_of(&t.a, t.p1), nd_of(&t.b, t.p2));
    let mut dev = t.a.merged(&t.b, 3);
    dev.join_projects(50, t.p1, t.p2);

    dev.edit(60, t.p1, |s, now| {
        let mut strengths = s.filter(n1).unwrap().spec.v.strengths.clone();
        strengths.push("2.1".to_string());
        let edit = FilterEdit {
            name: Some("ND Fix".to_string()),
            strengths: Some(strengths),
        };
        s.edit_filter(n1, edit, now).unwrap();
    });
    let flat = dev.flat(t.p1);

    assert_eq!(flat.live_filters().len(), 3);
    let united = &flat.filter(n1).unwrap().spec.v;
    assert_eq!(united.name, "ND Fix");
    assert_eq!(united.strengths.last().map(String::as_str), Some("2.1"));
    for (project, filter) in [(t.p1, n1), (t.p2, n2)] {
        let stored = &dev.stored(project).filter(filter).unwrap().spec.v;
        assert_eq!(stored, united);
    }
}

#[test]
fn filters_of_other_names_stay_apart() {
    let mut t = two();
    t.b.edit(30, t.p2, |s, now| s.add_filter("Tiffen", now).unwrap());
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, t.p1, t.p2);
    let names = names_of(&dev.flat(t.p1));

    assert_eq!(names.len(), 4);
    assert!(names.contains(&"Tiffen".to_string()));
}

#[test]
fn a_later_creation_beats_an_older_deletion_of_a_united_filter() {
    let mut t = two();
    let n1 = nd_of(&t.a, t.p1);
    t.a.edit(35, t.p1, |s, now| {
        s.remove(EntityKind::Filter, n1, now).unwrap()
    });
    t.b.edit(40, t.p2, |s, now| {
        let nd = filter_id(s, "ND");
        s.edit_filter(nd, FilterEdit::default(), now).unwrap();
    });
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);

    assert!(names_of(&dev.flat(t.p1)).contains(&"ND".to_string()));
}

#[test]
fn a_later_deletion_beats_an_older_creation_of_a_united_filter() {
    let mut t = two();
    let n1 = nd_of(&t.a, t.p1);
    t.a.edit(50, t.p1, |s, now| {
        s.remove(EntityKind::Filter, n1, now).unwrap()
    });
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(80, t.p1, t.p2);

    assert!(!names_of(&dev.flat(t.p1)).contains(&"ND".to_string()));
}

#[test]
fn deleting_a_united_filter_deletes_every_copy() {
    let t = two();
    let (n1, n2) = (nd_of(&t.a, t.p1), nd_of(&t.b, t.p2));
    let mut dev = t.a.merged(&t.b, 3);
    dev.join_projects(50, t.p1, t.p2);

    dev.edit(60, t.p1, |s, now| {
        s.remove(EntityKind::Filter, n1, now).unwrap()
    });

    assert!(!names_of(&dev.flat(t.p1)).contains(&"ND".to_string()));
    for (project, filter) in [(t.p1, n1), (t.p2, n2)] {
        let stored = dev.stored(project).filter_any(filter).unwrap();
        assert!(stored.deleted.v.is_some(), "{project}");
    }
}

#[test]
fn a_filter_joins_the_living_twin_not_a_deleted_one() {
    let mut t = two();
    let (n1, n2) = (nd_of(&t.a, t.p1), nd_of(&t.b, t.p2));
    t.a.edit(20, t.p1, |s, now| {
        s.remove(EntityKind::Filter, n1, now).unwrap()
    });
    let fresh =
        t.a.edit(21, t.p1, |s, now| s.add_filter("ND", now).unwrap());
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    let nds: Vec<_> = flat
        .live_filters()
        .into_iter()
        .filter(|f| f.spec.v.name == "ND")
        .collect();
    assert_eq!(nds.len(), 1);
    assert_eq!(nds[0].id, fresh);
    assert!(nds[0].spec.v.strengths.contains(&"0.6".to_string()), "{n2}");
}

#[test]
fn a_deleted_filter_of_the_younger_project_takes_no_twin() {
    let mut t = two();
    let n2 = nd_of(&t.b, t.p2);
    t.b.edit(20, t.p2, |s, now| {
        s.remove(EntityKind::Filter, n2, now).unwrap()
    });
    t.b.edit(21, t.p2, |s, now| s.add_filter("ND", now).unwrap());
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    let nds: Vec<_> = flat
        .live_filters()
        .into_iter()
        .filter(|f| f.spec.v.name == "ND")
        .collect();
    assert_eq!(nds.len(), 1);
    assert_eq!(nds[0].id, nd_of(&t.a, t.p1));
    assert!(nds[0].spec.v.strengths.contains(&"0.6".to_string()));
}

#[test]
fn a_deleted_filter_does_not_take_a_new_living_twin() {
    let mut t = two();
    let (n1, n2) = (nd_of(&t.a, t.p1), nd_of(&t.b, t.p2));
    t.a.edit(20, t.p1, |s, now| {
        s.remove(EntityKind::Filter, n1, now).unwrap()
    });
    let fresh =
        t.a.edit(21, t.p1, |s, now| s.add_filter("ND", now).unwrap());
    t.b.edit(22, t.p2, |s, now| {
        s.remove(EntityKind::Filter, n2, now).unwrap()
    });
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    let nds: Vec<_> = flat
        .live_filters()
        .into_iter()
        .filter(|f| f.spec.v.name == "ND")
        .collect();
    assert_eq!(nds.len(), 1);
    assert_eq!(nds[0].id, fresh);
}

#[test]
fn a_deleted_lens_does_not_take_a_new_living_twin() {
    let mut t = two();
    let old = lens(&mut t.a, 10, t.p1, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.a.edit(20, t.p1, |s, now| {
        s.remove(EntityKind::Lens, old, now).unwrap()
    });
    let fresh = lens(&mut t.a, 21, t.p1, "SIRUI 75", 75.0, Optics::Anamorphic133);
    let other = lens(&mut t.b, 11, t.p2, "SIRUI 75", 75.0, Optics::Anamorphic133);
    t.b.edit(24, t.p2, |s, now| {
        s.remove(EntityKind::Lens, other, now).unwrap()
    });
    let mut dev = t.a.merged(&t.b, 3);

    dev.join_projects(50, t.p1, t.p2);
    let flat = dev.flat(t.p1);

    let live: Vec<Uuid> = flat.live_lenses().iter().map(|l| l.id).collect();
    assert!(live.contains(&fresh), "{live:?}");
}
