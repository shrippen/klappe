use super::*;
use uuid::Uuid;

const DEV_A: u32 = 0xa;
const DEV_B: u32 = 0xb;

fn now(secs: i64, device: u32) -> Now {
    Now {
        stamp: "2026-12-15T09:41:07+01:00".parse().unwrap(),
        mark: Mark::new(secs, 0, DeviceId::new(device)),
    }
}

fn new_still(focal_mm: f64) -> NewStill {
    NewStill {
        taken: "2026-12-15T09:41:07+01:00".parse().unwrap(),
        focal_mm,
        format: Format::standard(),
        frame: Some(Frame {
            width: 2.39,
            height: 1.0,
        }),
        lut: Some("Rec709".to_string()),
        position: Some(Position {
            lat: 50.966,
            lon: 10.307,
        }),
        place: None,
        name: String::new(),
        note: String::new(),
    }
}

fn sheet_with_still() -> (Sheet, Uuid) {
    let mut sheet = Sheet::default();
    let id = sheet.add_still(new_still(35.0), now(10, DEV_A)).unwrap();

    (sheet, id)
}

#[test]
fn a_device_file_reads_back_as_written() {
    let (mut sheet, id) = sheet_with_still();
    sheet
        .set_format(Format::standard(), now(11, DEV_A))
        .unwrap();
    sheet.set_name(id, "Burghof", now(12, DEV_A)).unwrap();
    sheet
        .set_place(id, Some("k3v9qa".to_string()), now(13, DEV_A))
        .unwrap();

    let yaml = device_yaml(&sheet).unwrap();

    assert!(yaml.starts_with("schema: 1\n"));
    assert_eq!(read_device(&yaml).unwrap(), sheet);
}

#[test]
fn absent_optionals_stay_out_of_the_file() {
    let mut sheet = Sheet::default();
    let mut new = new_still(24.0);
    (new.frame, new.lut, new.position) = (None, None, None);
    sheet.add_still(new, now(1, DEV_A)).unwrap();

    let yaml = device_yaml(&sheet).unwrap();

    for key in ["frame:", "lut:", "position:", "\nformat: {v"] {
        assert!(!yaml.contains(key), "{key} in {yaml}");
    }
    assert_eq!(read_device(&yaml).unwrap(), sheet);
}

#[test]
fn a_newer_schema_conflict_markers_and_no_schema_are_refused() {
    assert!(matches!(
        read_device("schema: 2\nstills: []\n"),
        Err(SucherError::SchemaTooNew { found: 2, max: 1 })
    ));
    assert!(matches!(
        read_device("schema: 1\n<<<<<<< HEAD\n"),
        Err(SucherError::Conflict { line: 2 })
    ));
    assert!(matches!(
        read_device("stills: []\n"),
        Err(SucherError::NoSchema)
    ));
}

#[test]
fn entries_out_of_bounds_are_skipped_and_the_rest_is_read() {
    let mut sheet = Sheet::default();
    let ok = sheet.add_still(new_still(35.0), now(1, DEV_A)).unwrap();
    let mut yaml = device_yaml(&sheet).unwrap();
    let bad = |from: &str, to: &str| yaml.replace(from, to);
    let zero_focal = bad("focal_mm: 35.0", "focal_mm: 0.0");
    let zero_format = bad("width_mm: 24.89", "width_mm: 0.0");
    let wide = bad("width: 2.39", "width: 11.0");
    let narrow = bad("width: 2.39", "width: 0.19");

    for text in [zero_focal, zero_format, wide, narrow] {
        assert!(read_device(&text).unwrap().stills.is_empty(), "{text}");
    }
    assert_eq!(read_device(&yaml).unwrap().stills[0].id, ok);

    // A project format of size 0 counts as missing, the still stays.
    sheet.set_format(Format::standard(), now(2, DEV_A)).unwrap();
    yaml = device_yaml(&sheet).unwrap();
    let read = read_device(&yaml.replacen("width_mm: 24.89", "width_mm: 0.0", 1)).unwrap();
    assert!(read.format.is_none());
    assert_eq!(read.project_format(), Format::standard());
    assert_eq!(read.stills.len(), 1);
}

#[test]
fn edges_of_the_frame_ratio_hold() {
    let frame = |width| Frame { width, height: 1.0 };

    assert!(frame(0.2).is_valid());
    assert!(frame(10.0).is_valid());
    assert!(!frame(10.1).is_valid());
    assert!(!frame(0.0).is_valid());
}

#[test]
fn a_new_still_out_of_bounds_is_refused_and_adds_nothing() {
    let mut sheet = Sheet::default();
    let mut bad_format = new_still(35.0);
    bad_format.format.height_mm = -1.0;

    assert!(sheet.add_still(new_still(0.0), now(1, DEV_A)).is_err());
    assert!(sheet.add_still(bad_format, now(1, DEV_A)).is_err());
    assert!(sheet
        .set_format(
            Format {
                name: "x".into(),
                width_mm: 0.0,
                height_mm: 5.0
            },
            now(1, DEV_A)
        )
        .is_err());
    assert!(sheet.stills.is_empty() && sheet.format.is_none());
}

#[test]
fn the_format_is_super_35_until_one_is_set_and_the_later_mark_wins() {
    let mut a = Sheet::default();
    let mut b = Sheet::default();
    assert_eq!(
        merge(&[a.clone(), b.clone()]).project_format().name,
        DEFAULT_FORMAT
    );
    assert_eq!(Format::standard().width_mm, 24.89);
    assert_eq!(Format::standard().height_mm, 18.66);

    let full = presets()
        .into_iter()
        .find(|f| f.name == "Full frame")
        .unwrap();
    a.set_format(full.clone(), now(5, DEV_A)).unwrap();
    b.set_format(Format::standard(), now(4, DEV_B)).unwrap();

    assert_eq!(merge(&[a.clone(), b.clone()]).project_format(), full);
    assert_eq!(merge(&[b, a]).project_format(), full);
}

#[test]
fn the_choice_holds_the_formats_of_the_brief() {
    let names: Vec<String> = presets().into_iter().map(|f| f.name).collect();

    assert_eq!(names[0], DEFAULT_FORMAT);
    for want in [
        "Full frame",
        "ARRI Alexa 35 Open Gate",
        "ARRI Alexa Mini LF Open Gate",
        "Super 16",
        "Micro Four Thirds",
    ] {
        assert!(names.iter().any(|n| n == want), "{want}");
    }
    assert!(presets().iter().all(Format::is_valid));
}

#[test]
fn merging_is_order_and_repetition_free() {
    let (mut a, id) = sheet_with_still();
    let mut b = a.clone();
    a.set_name(id, "A", now(20, DEV_A)).unwrap();
    b.set_name(id, "B", now(21, DEV_B)).unwrap();
    b.set_note(id, "note", now(22, DEV_B)).unwrap();
    a.set_place(id, Some("hof".to_string()), now(23, DEV_A))
        .unwrap();
    a.delete_still(id, now(24, DEV_A)).unwrap();
    let other = a.add_still(new_still(50.0), now(25, DEV_A)).unwrap();
    let mut c = Sheet::default();
    c.set_format(Format::standard(), now(26, DEV_B)).unwrap();

    let all = [a.clone(), b.clone(), c.clone()];
    let first = merge(&all);

    for order in [
        [&a, &b, &c],
        [&c, &b, &a],
        [&b, &c, &a],
        [&a, &b, &c],
        [&b, &a, &c],
    ] {
        let sheets: Vec<Sheet> = order.iter().map(|s| (*s).clone()).collect();

        assert_eq!(merge(&sheets), first);
    }
    // Repetition: a file twice.
    assert_eq!(merge(&[a.clone(), a.clone(), b.clone(), c.clone()]), first);
    assert_eq!(merge(&[first.clone(), first.clone()]), first);
    assert_eq!(
        merge(&[first.clone(), a.clone(), b.clone()]),
        merge(&[a, b, first.clone()])
    );

    let still = first.stills.iter().find(|s| s.id == id).unwrap();
    assert_eq!(still.name.v, "B");
    assert_eq!(still.note.v, "note");
    assert_eq!(still.place.v.as_deref(), Some("hof"));
    assert!(still.is_deleted());
    assert_eq!(first.stills.len(), 2);
    assert!(first.stills.iter().any(|s| s.id == other));
}

#[test]
fn a_restore_with_a_later_mark_beats_the_delete_on_another_device() {
    let (mut a, id) = sheet_with_still();
    let mut b = a.clone();
    a.delete_still(id, now(20, DEV_A)).unwrap();
    b.delete_still(id, now(21, DEV_B)).unwrap();
    b.restore_still(id, now(22, DEV_B)).unwrap();

    let merged = merge(&[a, b]);

    assert!(!merged.stills[0].is_deleted());
}

#[test]
fn changes_set_and_clear_place_name_and_note() {
    let (mut sheet, id) = sheet_with_still();
    let place = "tor".to_string();

    sheet
        .set_place(id, Some(place.clone()), now(11, DEV_A))
        .unwrap();
    sheet.set_name(id, "Tor", now(12, DEV_A)).unwrap();
    sheet.set_note(id, "Gegenlicht", now(13, DEV_A)).unwrap();
    let s = &sheet.stills[0];
    assert_eq!(
        (s.place.v.clone(), s.name.v.as_str(), s.note.v.as_str()),
        (Some(place), "Tor", "Gegenlicht")
    );
    assert_eq!(s.place.at, now(11, DEV_A).mark);

    sheet.set_place(id, None, now(14, DEV_A)).unwrap();
    assert_eq!(sheet.stills[0].place.v, None);

    sheet.delete_still(id, now(15, DEV_A)).unwrap();
    assert_eq!(sheet.stills[0].deleted(), Some(now(15, DEV_A).mark));
    sheet.restore_still(id, now(16, DEV_A)).unwrap();
    assert!(!sheet.stills[0].is_deleted());

    let missing = Uuid::from_u128(99);
    assert!(matches!(
        sheet.set_name(missing, "x", now(17, DEV_A)),
        Err(SucherError::NotFound(m)) if m == missing
    ));
}

#[test]
fn stills_are_listed_by_place_living_and_newest_first() {
    let mut sheet = Sheet::default();
    let (here, gone) = ("hof".to_string(), "weg".to_string());
    let mut add = |taken: &str, place: Option<&String>, secs| {
        let mut new = new_still(35.0);
        new.taken = taken.parse().unwrap();
        new.place = place.cloned();
        sheet.add_still(new, now(secs, DEV_A)).unwrap()
    };
    let old = add("2026-12-15T08:00:00+01:00", Some(&here), 1);
    let new = add("2026-12-15T09:00:00+01:00", Some(&here), 2);
    let removed = add("2026-12-15T10:00:00+01:00", Some(&here), 3);
    let orphan = add("2026-12-15T11:00:00+01:00", Some(&gone), 4);
    let free = add("2026-12-15T12:00:00+01:00", None, 5);
    sheet.delete_still(removed, now(6, DEV_A)).unwrap();
    let ids = |list: Vec<&Still>| list.iter().map(|s| s.id).collect::<Vec<_>>();

    assert_eq!(
        ids(sheet.stills_at(Some(here.as_str()), std::slice::from_ref(&here))),
        vec![new, old]
    );
    assert_eq!(
        ids(sheet.stills_at(None, std::slice::from_ref(&here))),
        vec![free, orphan]
    );
}

// What the device files do, to the byte and to the winner of a tie: `datenblatt/` shares the
// code, with rules of its own where noted.

fn still(focal_mm: f64, name: &str, at: Mark) -> Still {
    Still {
        id: Uuid::from_u128(2),
        born: at,
        deleted: Reg::zero(None),
        taken: "2026-12-15T09:41:07+01:00".parse().unwrap(),
        focal_mm,
        format: Format::standard(),
        frame: None,
        lut: None,
        position: None,
        place: Reg::new(None, at),
        name: Reg::new(name.to_string(), at),
        note: Reg::new(String::new(), at),
    }
}

fn of(stills: &[Still]) -> Sheet {
    Sheet {
        stills: stills.to_vec(),
        ..Sheet::default()
    }
}

/// Both orders, checked to agree.
fn both_ways(a: &Sheet, b: &Sheet) -> Sheet {
    let merged = merge(&[a.clone(), b.clone()]);
    assert_eq!(merged, merge(&[b.clone(), a.clone()]));

    merged
}

const BYTES: &str = "\
schema: 1
stills:
- id: 00000000-0000-0000-0000-000000000002
  born: 5-0-0000000a
  deleted:
    v: 6-0-0000000a
    at: 6-0-0000000a
  taken: 2026-12-15T09:41:07+01:00
  focal_mm: 35.0
  format:
    name: Super 35
    width_mm: 24.89
    height_mm: 18.66
  place:
    v: null
    at: 5-0-0000000a
  name:
    v: a
    at: 5-0-0000000a
  note:
    v: ''
    at: 5-0-0000000a
";

#[test]
fn the_bytes_of_a_device_file() {
    let mut sheet = of(&[still(35.0, "a", now(5, DEV_A).mark)]);
    sheet
        .delete_still(Uuid::from_u128(2), now(6, DEV_A))
        .unwrap();

    assert_eq!(device_yaml(&sheet).unwrap(), BYTES);
    assert_eq!(read_device(BYTES).unwrap(), sheet);
}

/// Equal marks: the greater JSON of the value wins, so a living entry beats a deletion
/// (`null` sorts after `"…"`).
#[test]
fn equal_marks_go_by_the_json_of_the_value() {
    let at = now(5, DEV_A).mark;
    let old = still(35.0, "a", at);
    let mut gone = still(35.0, "b", at);
    gone.deleted = Reg::new(Some(Mark::ZERO), Mark::ZERO);

    let merged = both_ways(&of(&[old]), &of(&[gone]));

    assert_eq!(merged.stills[0].name.v, "b");
    assert_eq!(merged.stills[0].deleted.v, None);
}

/// What never changes comes from the copy with the smaller YAML when both were born at once
/// (`datenblatt/` compares JSON).
#[test]
fn copies_born_at_once_take_the_smaller_yaml() {
    let at = now(5, DEV_A).mark;

    let merged = both_ways(&of(&[still(9.0, "a", at)]), &of(&[still(10.0, "a", at)]));

    assert_eq!(merged.stills[0].focal_mm, 10.0);
}

#[test]
fn an_id_twice_in_one_file_is_joined() {
    let new = still(35.0, "new", now(9, DEV_A).mark);
    let old = still(35.0, "old", now(5, DEV_A).mark);

    let merged = merge(&[of(&[new, old])]);

    assert_eq!(merged.stills.len(), 1);
    assert_eq!(merged.stills[0].name.v, "new");
}

#[test]
fn stills_come_in_the_order_of_their_ids() {
    let late = Still {
        id: Uuid::from_u128(1),
        ..still(35.0, "late", now(9, DEV_A).mark)
    };
    let early = still(35.0, "early", now(5, DEV_A).mark);

    let merged = both_ways(&of(&[early]), &of(&[late]));

    let names: Vec<&str> = merged.stills.iter().map(|s| s.name.v.as_str()).collect();
    assert_eq!(names, ["late", "early"]);
}

#[test]
fn a_deletion_on_one_device_and_a_change_on_the_other_both_hold() {
    let id = Uuid::from_u128(2);
    let mut a = of(&[still(35.0, "a", now(5, DEV_A).mark)]);
    let mut b = a.clone();
    a.delete_still(id, now(6, DEV_A)).unwrap();
    b.set_name(id, "b", now(7, DEV_B)).unwrap();

    let mut merged = both_ways(&a, &b);

    assert_eq!(merged.stills[0].deleted(), Some(now(6, DEV_A).mark));
    assert_eq!(merged.stills[0].name.v, "b");

    // A living still is marked anew; `datenblatt/` refuses to restore one.
    merged.restore_still(id, now(8, DEV_B)).unwrap();
    merged.restore_still(id, now(9, DEV_B)).unwrap();
    assert_eq!(merged.stills[0].deleted, Reg::new(None, now(9, DEV_B).mark));
}

#[test]
fn unreadable_and_foreign_files() {
    for broken in ["stills: [", "schema: 1\nstills: 3\n"] {
        assert!(
            matches!(read_device(broken), Err(SucherError::Yaml(_))),
            "{broken}"
        );
    }
    for empty in ["", "schema: eins\n", "- a\n"] {
        assert!(
            matches!(read_device(empty), Err(SucherError::NoSchema)),
            "{empty}"
        );
    }
    // A file of the data sheet.
    assert!(matches!(
        read_device("schema: 9\nsheets: []\n"),
        Err(SucherError::SchemaTooNew { found: 9, max: 1 })
    ));
    // No lowest schema, and unknown keys are skipped (`datenblatt/` has a lowest).
    assert_eq!(read_device("schema: 0\nsheets: []\n").unwrap().stills, []);
}
