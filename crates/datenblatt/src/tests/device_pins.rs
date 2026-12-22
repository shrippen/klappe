//! What the device files do, to the byte and to the winner of a tie: `sucher/` shares the code,
//! with rules of its own where noted.

use super::*;
use crate::template::Template;

fn uuid(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn mark(secs: i64, device: u32) -> Mark {
    Mark::new(secs, 0, DeviceId::new(device))
}

fn moment(secs: i64, device: u32) -> Now {
    Now {
        stamp: stamp(STAMP_A),
        mark: mark(secs, device),
    }
}

fn lens(n: u128, name: &str, at: Mark) -> Lens {
    let spec = LensSpec {
        name: name.to_string(),
        focal_mm: None,
        optics: Optics::Spherical,
        squeeze: None,
    };

    Lens {
        id: uuid(n),
        born: at,
        spec: Reg::new(spec, at),
        deleted: Reg::zero(None),
    }
}

fn take(day: u128) -> Take {
    Take {
        id: uuid(7),
        born: mark(1, 1),
        day_id: uuid(day),
        slate: Reg::new(slate("1", "1", 1), mark(1, 1)),
        time: Reg::new(stamp(TAKE_TIME), mark(1, 1)),
        deleted: Reg::zero(None),
        values: Values::default(),
        splat: Reg::zero(None),
    }
}

/// A sheet with nothing in it, the same on every device.
fn bare() -> Sheet {
    Sheet {
        schema: SCHEMA,
        id: uuid(1),
        born: mark(1, 1),
        settings: Reg::zero(Settings::default()),
        template: Template { fields: Vec::new() },
        lenses: Vec::new(),
        filters: Vec::new(),
        days: Vec::new(),
        takes: Vec::new(),
        splats: Vec::new(),
        setups: Vec::new(),
        media: Vec::new(),
    }
}

fn with_lenses(lenses: &[Lens]) -> Sheet {
    Sheet {
        lenses: lenses.to_vec(),
        ..bare()
    }
}

/// Both orders, checked to agree.
fn both_ways(a: &Sheet, b: &Sheet) -> Sheet {
    let merged = merge(a, b);
    assert_eq!(merged, merge(b, a));

    merged
}

const BYTES: &str = "\
schema: 9
sheets:
- schema: 9
  id: 00000000-0000-0000-0000-000000000001
  born: 1-0-00000001
  settings:
    v:
      scan_gap_h: 2.0
      day_start: 06:00:00
      day_end: 20:00:00
      focus_unit: m
      first_day: DT01
    at: 0-0-00000000
  template:
    fields: []
  lenses:
  - id: 00000000-0000-0000-0000-000000000002
    born: 5-0-00000001
    spec:
      v:
        name: a
        focal_mm: null
        optics: spherical
        squeeze: null
      at: 5-0-00000001
    deleted:
      v: 6-0-0000000a
      at: 6-0-0000000a
  filters: []
  days: []
  takes: []
  splats: []
  setups: []
  media: []
";

#[test]
fn the_bytes_of_a_device_file() {
    let mut sheet = with_lenses(&[lens(2, "a", mark(5, 1))]);
    let gone = moment(6, 0xa);
    sheet.lenses[0].deleted = Reg::new(Some(gone.mark), gone.mark);

    assert_eq!(device_yaml(std::slice::from_ref(&sheet)).unwrap(), BYTES);
    assert_eq!(read_device(BYTES).unwrap(), [sheet]);
}

/// Equal marks: the greater JSON of the value wins, so a living entry beats a deletion
/// (`null` sorts after `"…"`).
#[test]
fn equal_marks_go_by_the_json_of_the_value() {
    let old = lens(2, "a", mark(5, 1));
    let mut gone = lens(2, "b", mark(5, 1));
    gone.deleted = Reg::new(Some(mark(0, 0)), mark(0, 0));

    let merged = both_ways(&with_lenses(&[old]), &with_lenses(&[gone]));

    assert_eq!(merged.lenses[0].spec.v.name, "b");
    assert_eq!(merged.lenses[0].deleted.v, None);
}

/// What never changes comes from the copy with the smaller JSON when both were born at once.
#[test]
fn copies_born_at_once_take_the_smaller_json() {
    let a = Sheet {
        takes: vec![take(10)],
        ..bare()
    };
    let b = Sheet {
        takes: vec![take(9)],
        ..bare()
    };

    assert_eq!(both_ways(&a, &b).takes[0].day_id, uuid(9));
}

/// An id twice in one list (a damaged file): on the first side the last copy replaces the
/// others, on the second all are joined. `sucher/` joins all of them.
#[test]
fn an_id_twice_in_one_list() {
    let twice = with_lenses(&[lens(2, "new", mark(9, 1)), lens(2, "old", mark(5, 1))]);

    let first = merge(&twice, &bare());
    let second = merge(&bare(), &twice);

    assert_eq!(first.lenses.len(), 1);
    assert_eq!(first.lenses[0].spec.v.name, "old");
    assert_eq!(second.lenses.len(), 1);
    assert_eq!(second.lenses[0].spec.v.name, "new");
}

#[test]
fn entries_come_in_the_order_of_birth_then_id() {
    let a = with_lenses(&[lens(2, "late", mark(9, 1)), lens(4, "b", mark(5, 1))]);
    let b = with_lenses(&[lens(3, "a", mark(5, 1))]);

    let ids: Vec<Uuid> = both_ways(&a, &b).lenses.iter().map(|l| l.id).collect();

    assert_eq!(ids, [uuid(3), uuid(4), uuid(2)]);
}

#[test]
fn a_deletion_on_one_device_and_a_change_on_the_other_both_hold() {
    let mut a = with_lenses(&[lens(2, "a", mark(5, 1))]);
    let mut b = a.clone();
    a.lenses[0].deleted = Reg::new(Some(mark(6, 1)), mark(6, 1));
    b.lenses[0].spec = Reg::new(lens(2, "b", mark(7, 2)).spec.v, mark(7, 2));

    let mut merged = both_ways(&a, &b);

    assert_eq!(
        merged.lenses[0].deleted,
        Reg::new(Some(mark(6, 1)), mark(6, 1))
    );
    assert_eq!(merged.lenses[0].spec.v.name, "b");

    let key = uuid(2).to_string();
    merged.restore(TrashKind::Lens, &key, moment(8, 2)).unwrap();
    assert_eq!(merged.lenses[0].deleted, Reg::new(None, mark(8, 2)));
    // Only a deleted entry can be restored; `sucher/` marks a living one anew.
    assert!(matches!(
        merged.restore(TrashKind::Lens, &key, moment(9, 2)),
        Err(VfxError::NotFound { kind: "lens", .. })
    ));
}

#[test]
fn files_give_the_same_result_in_any_order() {
    let files = [
        vec![with_lenses(&[lens(2, "a", mark(5, 1))])],
        vec![with_lenses(&[
            lens(2, "c", mark(5, 1)),
            lens(3, "x", mark(4, 2)),
        ])],
        vec![Sheet {
            id: uuid(9),
            born: mark(0, 3),
            ..with_lenses(&[lens(2, "b", mark(5, 1))])
        }],
    ];
    let join = |order: [usize; 3]| {
        order
            .iter()
            .fold(Vec::new(), |all, i| merge_sheets(&all, &files[*i]))
    };

    let first = join([0, 1, 2]);

    for order in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        assert_eq!(join(order), first, "{order:?}");
    }
    assert_eq!(
        first.iter().map(|s| s.id).collect::<Vec<_>>(),
        [uuid(9), uuid(1)]
    );
}

#[test]
fn unreadable_and_foreign_files() {
    for broken in ["sheets: [", "schema: 9\n", "schema: 9\nsheets: 3\n"] {
        assert!(
            matches!(read_device(broken), Err(VfxError::Yaml(_))),
            "{broken}"
        );
    }
    for empty in ["", "schema: neun\n", "- a\n"] {
        assert!(
            matches!(read_device(empty), Err(VfxError::NoSchema)),
            "{empty}"
        );
    }
    // A file of the viewfinder.
    assert!(matches!(
        read_device("schema: 1\nstills: []\n"),
        Err(VfxError::SchemaTooOld { found: 1, min: 4 })
    ));
}
