//! Moving a field up or down within its level (LF-40).

use super::devices::{project, Dev};
use super::replicas::{base, join};
use super::*;

fn ids(sheet: &Sheet, level: Level) -> Vec<String> {
    sheet
        .template
        .of_level(level)
        .iter()
        .map(|f| f.id.0.clone())
        .collect()
}

fn mv(sheet: &mut Sheet, name: &str, step: Step) {
    sheet.move_field(&id(name), step, at(STAMP_A)).unwrap();
}

/// Two user fields of the take level with the same order.
fn tied(sheet: &mut Sheet) -> (FieldId, FieldId) {
    let a = sheet
        .add_field(Level::Take, "A", Kind::Text, at(STAMP_A))
        .unwrap();
    let b = sheet
        .add_field(Level::Take, "B", Kind::Text, at(STAMP_A))
        .unwrap();
    let order = sheet.template.field(&a).unwrap().order;
    for f in &mut sheet.template.fields {
        if f.id == b {
            f.order = order;
        }
    }

    (a, b)
}

#[test]
fn a_field_moves_one_place_up_and_down() {
    let mut sheet = new_sheet("P");
    let before = ids(&sheet, Level::Take);

    mv(&mut sheet, &before[1], Step::Up);
    let mut want = before.clone();
    want.swap(0, 1);
    assert_eq!(ids(&sheet, Level::Take), want);

    mv(&mut sheet, &before[1], Step::Down);
    assert_eq!(ids(&sheet, Level::Take), before);
}

#[test]
fn a_move_marks_both_fields_and_leaves_other_levels_alone() {
    let mut sheet = new_sheet("P");
    let before = sheet.template.clone();
    let list = ids(&sheet, Level::Take);

    let now = at(STAMP_A);
    sheet.move_field(&id(&list[1]), Step::Up, now).unwrap();

    for f in &sheet.template.fields {
        let moved = f.id.0 == list[0] || f.id.0 == list[1];
        let old = before.field(&f.id).unwrap();
        assert_eq!(f.at == now.mark, moved, "{}", f.id.0);
        assert_eq!(!moved, f.order == old.order, "{}", f.id.0);
    }
}

#[test]
fn at_the_edge_nothing_changes() {
    let mut sheet = new_sheet("P");
    let list = ids(&sheet, Level::Take);
    let before = sheet.template.clone();

    mv(&mut sheet, &list[0], Step::Up);
    mv(&mut sheet, list.last().unwrap(), Step::Down);

    assert_eq!(sheet.template, before);
}

#[test]
fn a_switched_off_neighbour_counts() {
    let mut sheet = new_sheet("P");
    let list = ids(&sheet, Level::Take);
    let off = FieldEdit {
        enabled: Some(false),
        ..FieldEdit::default()
    };
    sheet.edit_field(&id(&list[0]), off, at(STAMP_A)).unwrap();

    mv(&mut sheet, &list[1], Step::Up);

    assert_eq!(
        ids(&sheet, Level::Take)[..2],
        [list[1].clone(), list[0].clone()]
    );
}

#[test]
fn a_deleted_neighbour_is_skipped() {
    let mut sheet = new_sheet("P");
    let a = sheet
        .add_field(Level::Take, "A", Kind::Text, at(STAMP_A))
        .unwrap();
    let b = sheet
        .add_field(Level::Take, "B", Kind::Text, at(STAMP_A))
        .unwrap();
    let c = sheet
        .add_field(Level::Take, "C", Kind::Text, at(STAMP_A))
        .unwrap();
    sheet.remove_field(&b, at(STAMP_A)).unwrap();

    sheet.move_field(&c, Step::Up, at(STAMP_A)).unwrap();
    let list = ids(&sheet, Level::Take);

    assert_eq!(list[list.len() - 2..], [c.0.clone(), a.0.clone()]);
}

#[test]
fn equal_orders_are_renumbered_and_the_move_happens() {
    let mut sheet = new_sheet("P");
    let (a, b) = tied(&mut sheet);
    let list = ids(&sheet, Level::Take);
    let (ia, ib) = (
        list.iter().position(|i| *i == a.0).unwrap(),
        list.iter().position(|i| *i == b.0).unwrap(),
    );
    let (first, second) = if ia < ib { (&a, &b) } else { (&b, &a) };

    sheet.move_field(second, Step::Up, at(STAMP_A)).unwrap();
    let list = ids(&sheet, Level::Take);

    let (pf, ps) = (
        list.iter().position(|i| *i == first.0).unwrap(),
        list.iter().position(|i| *i == second.0).unwrap(),
    );
    assert_eq!(ps + 1, pf);

    let orders: Vec<u32> = sheet
        .template
        .of_level(Level::Take)
        .iter()
        .map(|f| f.order)
        .collect();
    assert!(orders.windows(2).all(|w| w[0] < w[1]), "{orders:?}");
}

#[test]
fn an_unknown_field_is_refused() {
    let mut sheet = new_sheet("P");

    let out = sheet.move_field(&id("nope"), Step::Up, at(STAMP_A));

    assert!(matches!(out, Err(VfxError::UnknownField(_))));
}

#[test]
fn two_devices_moving_converge() {
    let (rep, _, _) = base();
    let list = ids(&rep.sheet, Level::Take);
    let (mut a, mut b) = (rep.fork(1), rep.fork(2));

    a.edit(100, |s, now| {
        s.move_field(&id(&list[2]), Step::Up, now).unwrap()
    });
    b.edit(101, |s, now| {
        s.move_field(&id(&list[1]), Step::Down, now).unwrap()
    });
    b.edit(102, |s, now| {
        s.move_field(&id(&list[3]), Step::Up, now).unwrap()
    });

    let merged = join(&a.sheet, &b.sheet);
    let orders = ids(&merged, Level::Take);

    assert_eq!(orders.len(), list.len());
    assert_eq!(join(&merged, &a.sheet), merged);
}

#[test]
fn a_joined_project_moves_in_every_copy() {
    let (mut a, mut b) = (Dev::new(1, Vec::new()), Dev::new(2, Vec::new()));
    let p1 = project(&mut a, 5, "Mythos");
    let p2 = project(&mut b, 6, "mythos ");
    let mut dev = a.merged(&b, 3);
    dev.join_projects(50, p2, p1);
    let list = ids(&dev.flat(p1), Level::Take);

    dev.edit(60, p1, |s, now| {
        s.move_field(&id(&list[1]), Step::Up, now).unwrap();
    });

    let flat = ids(&dev.flat(p1), Level::Take);
    assert_eq!(flat[..2], [list[1].clone(), list[0].clone()]);
    for stored in [dev.stored(p1), dev.stored(p2)] {
        assert_eq!(ids(stored, Level::Take)[..2], flat[..2]);
    }
}

#[test]
fn a_tie_elsewhere_in_the_level_does_not_make_a_field_jump_two_places() {
    let mut sheet = new_sheet("P");
    let (a, b) = tied(&mut sheet);
    // Move a user field of a lower order right before the tied pair: [.., x, a, b] or [.., x, b, a].
    let x = sheet
        .add_field(Level::Take, "X", Kind::Text, at(STAMP_A))
        .unwrap();
    let low = sheet.template.field(&a).unwrap().order - 1;
    for f in &mut sheet.template.fields {
        if f.id == x {
            f.order = low;
        }
    }
    let before = ids(&sheet, Level::Take);
    let at_x = before.iter().position(|f| f == &x.0).unwrap();
    assert!(before[at_x + 1] == a.0 || before[at_x + 1] == b.0);

    mv(&mut sheet, &x.0, Step::Down);

    let mut want = before.clone();
    want.swap(at_x, at_x + 1);
    assert_eq!(ids(&sheet, Level::Take), want);
}

#[test]
fn a_field_missing_from_its_level_is_refused() {
    let mut sheet = new_sheet("P");
    let list = ids(&sheet, Level::Take);
    let deleted = id(&list[3]);
    for f in &mut sheet.template.fields {
        if f.id == deleted {
            f.deleted.v = Some(Mark::ZERO);
        }
    }

    let out = sheet.move_field(&deleted, Step::Down, at(STAMP_A));

    assert!(matches!(out, Err(VfxError::UnknownField(_))));
    assert_eq!(ids(&sheet, Level::Take)[..3], list[..3]);
}
