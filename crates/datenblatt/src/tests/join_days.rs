//! Joining two days of one name in a project (LF-05): the offer, reading as one, edits that
//! land in the older day, and the laws of the merge with the "belongs to" register.

use super::devices::Dev;
use super::replicas::{join, names};
use super::*;

/// Two devices made DT05 offline: day `d1` (earlier) on device 1 with take 12/4/1 and
/// day `d2` on device 2 with take 12/4/2. Not yet merged.
struct Split {
    a: Dev,
    b: Dev,
    /// A third device that has not made a day yet.
    c: Dev,
    project: Uuid,
    d1: Uuid,
    d2: Uuid,
    t1: Uuid,
    t2: Uuid,
}

fn split() -> Split {
    let mut base = new_sheet("Mythos");
    let now = at(STAMP_A);
    let wetter = base
        .add_field(Level::Day, "Wetter", Kind::Text, now)
        .unwrap();
    let project = base.id;
    let mut a = Dev::new(1, vec![base.clone()]);
    let mut b = Dev::new(2, vec![base.clone()]);
    let c = Dev::new(6, vec![base]);
    assert_eq!(wetter.0.len(), 36);

    let d1 = a.day(10, project, "DT05");
    let t1 = a.take(11, project, d1, slate("12", "4", 1));
    let d2 = b.day(20, project, "DT05");
    let t2 = b.take(21, project, d2, slate("12", "4", 2));

    Split {
        a,
        b,
        c,
        project,
        d1,
        d2,
        t1,
        t2,
    }
}

/// The merged device of a split, the days not yet joined.
fn merged() -> (Dev, Split) {
    let s = split();
    let dev = s.a.merged(&s.b, 3);

    (dev, s)
}

/// The text field "Wetter" of the day level.
fn day_field(dev: &Dev, project: Uuid) -> String {
    let sheet = dev.flat(project);
    let fields = sheet.template.of_level(Level::Day);
    let text = fields.iter().find(|f| f.kind == Kind::Text);

    text.unwrap().id.0.clone()
}

fn live_ids(sheet: &Sheet) -> Vec<Uuid> {
    sheet.live_days().iter().map(|d| d.id).collect()
}

#[test]
fn two_days_of_a_name_are_offered_for_joining() {
    let (dev, s) = merged();
    let flat = dev.flat(s.project);

    assert_eq!(live_ids(&flat), vec![s.d1, s.d2]);
    assert_eq!(flat.day_offers(), vec![(s.d1, s.d2)]);
}

#[test]
fn names_differing_in_case_and_edge_spaces_are_offered_too() {
    let mut s = split();
    s.b.edit(25, s.project, |sh, now| {
        sh.edit_day(s.d2, " dt05 ", date(2026, 12, 3), now).unwrap();
    });
    let dev = s.a.merged(&s.b, 3);

    assert_eq!(dev.flat(s.project).day_offers(), vec![(s.d1, s.d2)]);
}

#[test]
fn days_of_other_names_and_deleted_days_are_not_offered() {
    let mut s = split();
    let other = s.b.day(30, s.project, "DT06");
    s.b.edit(31, s.project, |sh, now| {
        sh.remove(EntityKind::Day, other, now).unwrap();
    });
    let dev = s.a.merged(&s.b, 3);
    let mut flat = dev.flat(s.project);
    flat.add_day("DT07", dev.now(40)).unwrap();

    assert_eq!(flat.day_offers(), vec![(s.d1, s.d2)]);
}

#[test]
fn joining_shows_one_day_with_all_takes_and_copies_nothing() {
    let (mut dev, s) = merged();

    // The younger first: which one is older does not depend on the order.
    dev.join_days(50, s.project, s.d2, s.d1);
    let flat = dev.flat(s.project);

    assert_eq!(live_ids(&flat), vec![s.d1]);
    let takes: Vec<_> = flat.takes_of(s.d1).map(|t| t.id).collect();
    assert_eq!(takes, vec![s.t1, s.t2]);
    assert!(flat.day_offers().is_empty());

    let stored = dev.stored(s.project);
    assert_eq!(stored.days.len(), 2);
    assert_eq!(stored.takes.len(), 2);
    let young = stored.days.iter().find(|d| d.id == s.d2).unwrap();
    let old = stored.days.iter().find(|d| d.id == s.d1).unwrap();
    assert_eq!(young.belongs.links(), vec![s.d1]);
    assert!(old.belongs.links().is_empty());
    assert_eq!(stored.take(s.t2).unwrap().day_id, s.d2);
}

#[test]
fn a_day_is_not_joined_into_itself_or_twice() {
    let (mut dev, s) = merged();
    let now = dev.now(50);
    let mut flat = dev.flat(s.project);

    assert!(flat.join_days(s.d1, s.d1, now).is_err());
    dev.join_days(51, s.project, s.d1, s.d2);
    let mut flat = dev.flat(s.project);

    assert!(flat.join_days(s.d1, s.d2, now).is_err());
}

#[test]
fn the_later_change_wins_for_name_and_date_wherever_it_is_stored() {
    let mut s = split();
    s.b.edit(60, s.project, |sh, now| {
        sh.edit_day(s.d2, "DT05 neu", date(2026, 12, 4), now)
            .unwrap();
    });
    s.a.edit(70, s.project, |sh, now| {
        let kept = sh.day(s.d1).unwrap().date.v;
        sh.edit_day(s.d1, "DT05 alt", kept, now).unwrap();
    });
    let mut dev = s.a.merged(&s.b, 3);

    dev.join_days(80, s.project, s.d1, s.d2);
    let day = dev.flat(s.project).day(s.d1).unwrap().clone();

    // The name was changed last in the older, the date last in the younger.
    assert_eq!(day.name.v, "DT05 alt");
    assert_eq!(day.date.v, date(2026, 12, 4));
}

#[test]
fn the_younger_days_later_name_counts() {
    let mut s = split();
    s.b.edit(60, s.project, |sh, now| {
        sh.edit_day(s.d2, "DT05 neu", date(2026, 12, 4), now)
            .unwrap();
    });
    let mut dev = s.a.merged(&s.b, 3);

    dev.join_days(80, s.project, s.d1, s.d2);
    let day = dev.flat(s.project).day(s.d1).unwrap().clone();

    assert_eq!(day.name.v, "DT05 neu");
    assert_eq!(day.date.v, date(2026, 12, 4));
}

#[test]
fn day_fields_take_the_later_change_per_field() {
    let mut s = split();
    let wetter = day_field(&s.a, s.project);
    let note =
        s.a.edit(5, s.project, |sh, now| {
            sh.add_field(Level::Day, "Notiz", Kind::Text, now)
        })
        .unwrap();
    s.b.sheets = merge_projects(&s.b.sheets, &s.a.sheets);
    s.a.put(
        60,
        s.project,
        EntityKind::Day,
        s.d1,
        &wetter,
        json!("sonnig"),
    );
    s.b.put(
        70,
        s.project,
        EntityKind::Day,
        s.d2,
        &wetter,
        json!("Regen"),
    );
    s.a.put(90, s.project, EntityKind::Day, s.d1, &note.0, json!("alt"));
    s.b.put(80, s.project, EntityKind::Day, s.d2, &note.0, json!("jung"));
    s.b.put(85, s.project, EntityKind::Day, s.d2, &wetter, json!("Wind"));
    let mut dev = s.a.merged(&s.b, 3);

    dev.join_days(100, s.project, s.d1, s.d2);
    let day = dev.flat(s.project).day(s.d1).unwrap().clone();

    assert_eq!(
        day.values.get(&id(&wetter)),
        Some(&Value::Text("Wind".into()))
    );
    assert_eq!(day.values.get(&note), Some(&Value::Text("alt".into())));
}

#[test]
fn answers_of_the_same_setup_in_both_days_are_one_and_the_later_wins() {
    let mut s = split();
    let t2 = s.b.take(22, s.project, s.d2, slate("12", "4", 3));
    let set1 =
        s.a.flat(s.project)
            .answers_of(s.a.flat(s.project).take(s.t1).unwrap())
            .unwrap()
            .id;
    let set2 =
        s.b.flat(s.project)
            .answers_of(s.b.flat(s.project).take(t2).unwrap())
            .unwrap()
            .id;
    s.a.put(60, s.project, EntityKind::Setup, set1, "hdri", json!(true));
    s.b.put(70, s.project, EntityKind::Setup, set2, "hdri", json!(false));
    let mut dev = s.a.merged(&s.b, 3);

    dev.join_days(80, s.project, s.d1, s.d2);
    let flat = dev.flat(s.project);

    assert_eq!(flat.setups.len(), 1);
    for take in [s.t1, s.t2, t2] {
        let answers = flat.answers_of(flat.take(take).unwrap()).unwrap();
        assert_eq!(answers.values.get(&id("hdri")), Some(&Value::Bool(false)));
        assert_eq!(answers.day_id, s.d1);
    }
}

#[test]
fn edits_after_joining_land_in_the_older_day() {
    let (mut dev, s) = merged();
    let wetter = day_field(&dev, s.project);
    dev.join_days(50, s.project, s.d1, s.d2);

    dev.edit(60, s.project, |sh, now| {
        sh.edit_day(s.d1, "DT05 final", date(2026, 12, 8), now)
            .unwrap();
    });
    dev.put(
        61,
        s.project,
        EntityKind::Day,
        s.d1,
        &wetter,
        json!("Nebel"),
    );
    let fresh = dev.take(62, s.project, s.d1, slate("13", "1", 1));
    dev.put(63, s.project, EntityKind::Take, s.t2, "iso", json!(800));
    let setup = dev
        .flat(s.project)
        .answers_of(dev.flat(s.project).take(s.t2).unwrap())
        .unwrap()
        .id;
    dev.put(64, s.project, EntityKind::Setup, setup, "hdri", json!(true));

    let stored = dev.stored(s.project);
    let old = stored.days.iter().find(|d| d.id == s.d1).unwrap();
    let young = stored.days.iter().find(|d| d.id == s.d2).unwrap();
    assert_eq!(old.name.v, "DT05 final");
    assert_eq!(old.date.v, date(2026, 12, 8));
    assert!(old.values.contains_key(&id(&wetter)));
    assert_eq!(young.name.v, "DT05");
    assert!(young.values.is_empty());
    // A new take belongs to the older; one of the younger day stays where it was.
    assert_eq!(stored.take(fresh).unwrap().day_id, s.d1);
    assert_eq!(stored.take(s.t2).unwrap().day_id, s.d2);
    assert!(stored.take(s.t2).unwrap().values.contains_key(&id("iso")));
    // The answers of the younger's setup went to the older day's record of it.
    let made = SetupAnswers::make_id(s.d1, "12", "4");
    let record = stored.setups.iter().find(|r| r.id == made).unwrap();
    assert_eq!(record.values.get(&id("hdri")), Some(&Value::Bool(true)));
    let theirs = SetupAnswers::make_id(s.d2, "12", "4");
    let record = stored.setups.iter().find(|r| r.id == theirs).unwrap();
    assert!(record.values.is_empty());
    assert_eq!(dev.flat(s.project).setups.len(), 2);
}

#[test]
fn deleting_the_joined_day_hides_both_with_their_takes() {
    let (mut dev, s) = merged();
    dev.join_days(50, s.project, s.d1, s.d2);

    dev.edit(60, s.project, |sh, now| {
        sh.remove(EntityKind::Day, s.d1, now).unwrap();
    });
    let flat = dev.flat(s.project);

    assert!(flat.live_days().is_empty());
    assert!(flat.take(s.t1).is_err());
    assert!(flat.take(s.t2).is_err());
}

#[test]
fn what_another_device_adds_to_the_younger_day_later_is_part_of_the_joined_day() {
    let (mut a, s) = merged();
    let mut b = a.fork(4);
    a.join_days(50, s.project, s.d1, s.d2);
    let late = b.take(60, s.project, s.d2, slate("12", "4", 9));

    let ab = a.merged(&b, 5);
    let flat = ab.flat(s.project);

    assert_eq!(live_ids(&flat), vec![s.d1]);
    assert!(flat.takes_of(s.d1).any(|t| t.id == late));
    assert_eq!(flat, b.merged(&a, 6).flat(s.project));
}

#[test]
fn a_joined_into_older_day_deleted_elsewhere_stays_for_what_was_joined_later() {
    let (mut a, s) = merged();
    let mut b = a.fork(4);
    a.edit(50, s.project, |sh, now| {
        sh.remove(EntityKind::Day, s.d1, now).unwrap();
    });
    b.join_days(60, s.project, s.d1, s.d2);

    let flat = a.merged(&b, 5).flat(s.project);

    assert_eq!(live_ids(&flat), vec![s.d1]);
    let takes: Vec<_> = flat.takes_of(s.d1).map(|t| t.id).collect();
    assert_eq!(takes, vec![s.t2]);
}

#[test]
fn chains_resolve_to_the_oldest_day() {
    let mut s = split();
    let d3 = s.c.day(30, s.project, "dt05 ");
    let t3 = s.c.take(31, s.project, d3, slate("1", "1", 1));
    let mut dev = s.a.merged(&s.b, 3).merged(&s.c, 4);

    dev.join_days(50, s.project, d3, s.d2);
    dev.join_days(51, s.project, s.d2, s.d1);
    let flat = dev.flat(s.project);

    assert_eq!(live_ids(&flat), vec![s.d1]);
    let takes: Vec<_> = flat.takes_of(s.d1).map(|t| t.id).collect();
    assert_eq!(takes, vec![s.t1, s.t2, t3]);
    let old = dev
        .stored(s.project)
        .days
        .iter()
        .find(|d| d.id == d3)
        .unwrap();
    assert_eq!(old.belongs.links(), vec![s.d2]);
}

#[test]
fn two_devices_joining_a_chain_in_parts_agree() {
    let mut s = split();
    let d3 = s.c.day(30, s.project, "dt05");
    let dev = s.a.merged(&s.b, 3).merged(&s.c, 4);
    let (mut x, mut y) = (dev.fork(7), dev.fork(8));

    x.join_days(50, s.project, d3, s.d2);
    y.join_days(60, s.project, s.d2, s.d1);
    let xy = x.merged(&y, 9).flat(s.project);

    assert_eq!(live_ids(&xy), vec![s.d1]);
}

#[test]
fn belongs_never_points_to_a_younger_entry_and_a_cycle_cannot_form() {
    let (mut dev, s) = merged();

    // Corrupt data: the older points at the younger, the younger at the older.
    for day in &mut dev.sheets[0].days {
        let target = if day.id == s.d1 { s.d2 } else { s.d1 };
        day.belongs.add(target, Mark::new(5, 0, DeviceId::new(1)));
    }
    let flat = dev.flat(s.project);

    assert_eq!(live_ids(&flat), vec![s.d1]);
    assert_eq!(flat.takes_of(s.d1).count(), 2);
}

#[test]
fn a_joined_day_points_at_the_older_whatever_the_order_of_the_call() {
    for swap in [false, true] {
        let (mut dev, s) = merged();
        let (a, b) = if swap { (s.d2, s.d1) } else { (s.d1, s.d2) };

        dev.join_days(50, s.project, a, b);

        let stored = dev.stored(s.project);
        let young = stored.days.iter().find(|d| d.id == s.d2).unwrap();
        assert_eq!(young.belongs.links(), vec![s.d1]);
    }
}

#[test]
fn the_same_slate_in_both_days_is_warned_after_joining() {
    let mut s = split();
    let twin = s.b.take(22, s.project, s.d2, slate("12", "4", 1));
    let mut dev = s.a.merged(&s.b, 3);

    dev.join_days(50, s.project, s.d1, s.d2);
    let flat = dev.flat(s.project);

    for take in [s.t1, twin] {
        let gaps = flat.gaps(Target::Take(take)).unwrap();
        assert!(gaps.iter().any(|g| g.kind == GapKind::DuplicateSlate));
    }
    // Nothing is renumbered.
    assert_eq!(flat.take(twin).unwrap().slate.v.take, 1);
}

#[test]
fn the_joined_day_is_exported_with_the_takes_of_both() {
    let (mut dev, s) = merged();
    dev.join_days(50, s.project, s.d1, s.d2);
    let flat = dev.flat(s.project);

    let files = names(&flat, s.d1);

    assert_eq!(files.iter().filter(|n| n.ends_with("take.yaml")).count(), 2);
    assert!(takes_csv(&flat, s.d1).unwrap().lines().count() >= 3);
    assert!(day_json(&flat, s.d1).unwrap().contains(&s.t2.to_string()));
}

#[test]
fn the_merge_laws_hold_with_the_belongs_register() {
    let (a0, s) = merged();
    let (mut a, mut b, mut c) = (a0.fork(4), a0.fork(5), a0.fork(6));
    a.join_days(50, s.project, s.d1, s.d2);
    b.put(60, s.project, EntityKind::Take, s.t2, "iso", json!(400));
    c.edit(70, s.project, |sh, now| {
        sh.remove(EntityKind::Day, s.d2, now).unwrap();
    });
    let (x, y, z) = (&a.sheets[0], &b.sheets[0], &c.sheets[0]);

    assert_eq!(join(x, x), *x);
    assert_eq!(join(&join(x, y), y), join(x, y));
    assert_eq!(join(&join(x, y), z), join(x, &join(y, z)));
    assert_eq!(
        read_as_one(&[join(&join(x, y), z)]),
        read_as_one(&[join(z, &join(y, x))])
    );
}

#[test]
fn data_stored_before_the_register_existed_still_reads() {
    let (dev, s) = merged();
    let mut doc: Json = serde_json::from_str(&backup_json(&dev.sheets).unwrap()).unwrap();
    let project = &mut doc["projects"][0];
    project.as_object_mut().unwrap().remove("belongs");
    for day in project["days"].as_array_mut().unwrap() {
        day.as_object_mut().unwrap().remove("belongs");
    }

    let back = restore(&doc.to_string()).unwrap();

    assert_eq!(back, dev.sheets);
    assert_eq!(back[0].days.len(), 2);
    assert_eq!(back[0].id, s.project);
}

#[test]
fn three_days_joined_in_parts_on_two_devices_are_one_day() {
    let mut s = split();
    let d3 = s.c.day(30, s.project, "dt05");
    let dev = s.a.merged(&s.b, 3).merged(&s.c, 4);
    let (mut x, mut y) = (dev.fork(7), dev.fork(8));

    x.join_days(50, s.project, d3, s.d1);
    y.join_days(55, s.project, d3, s.d2);

    for (l, r) in [(&x, &y), (&y, &x)] {
        let flat = l.merged(r, 9).flat(s.project);
        assert_eq!(live_ids(&flat), vec![s.d1]);
        assert_eq!(flat.takes_of(s.d1).count(), 2);
    }
}

#[test]
fn joined_days_keep_the_later_shot_of_one_setup() {
    let (mut dev, s) = merged();
    let shot = |text: &str| {
        Some(ShotRef {
            id: None,
            number: text.to_string(),
        })
    };
    dev.edit(40, s.project, |sheet, now| {
        sheet.set_shot(s.d1, &slate("12", "4", 1), shot("früh"), now)
    })
    .unwrap();
    dev.edit(41, s.project, |sheet, now| {
        sheet.set_shot(s.d2, &slate("12", "4", 1), shot("spät"), now)
    })
    .unwrap();

    dev.join_days(50, s.project, s.d1, s.d2);
    let flat = dev.flat(s.project);

    let id = SetupAnswers::make_id(s.d1, "12", "4");
    assert_eq!(flat.setup(id).unwrap().shot.v, shot("spät"));
}

#[test]
fn shot_chosen_after_joining_days_is_written_back_and_travels() {
    let (mut dev, s) = merged();
    dev.join_days(50, s.project, s.d1, s.d2);
    let chosen = Some(ShotRef {
        id: Some("s12-4".into()),
        number: "12.4".into(),
    });

    dev.edit(60, s.project, |sheet, now| {
        sheet.set_shot(s.d1, &slate("12", "4", 1), chosen.clone(), now)
    })
    .unwrap();
    let other = s.c.merged(&dev, 7);

    let id = SetupAnswers::make_id(s.d1, "12", "4");
    assert_eq!(dev.flat(s.project).setup(id).unwrap().shot.v, chosen);
    assert_eq!(other.flat(s.project).setup(id).unwrap().shot.v, chosen);
}

#[test]
fn splat_chosen_after_joining_days_is_written_back_and_travels() {
    let (mut dev, s) = merged();
    dev.join_days(50, s.project, s.d1, s.d2);
    let splat = dev.edit(55, s.project, |sheet, now| {
        sheet.add_splat(s.d1, now).unwrap()
    });

    dev.edit(60, s.project, |sheet, now| {
        sheet.set_take_splat(s.t2, Some(splat), now)
    })
    .unwrap();
    let other = s.c.merged(&dev, 7);

    let of = |sheet: &Sheet| sheet.take_splat(sheet.take(s.t2).unwrap()).map(|p| p.id);
    assert_eq!(of(&dev.flat(s.project)), Some(splat));
    assert_eq!(of(&other.flat(s.project)), Some(splat));
}
