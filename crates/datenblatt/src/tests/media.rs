//! Photos and voice notes: the join, the schema and the backup (rules: further down).

use super::devices::{project, Dev};
use super::replicas::*;
use super::*;

/// A medium of `owner`, born on the replica's device `secs` after the start.
fn medium(rep: &Rep, secs: i64, owner: Uuid, kind: MediaKind) -> Media {
    Media {
        id: Uuid::new_v4(),
        born: rep.now(secs).mark,
        owner,
        kind,
        deleted: Reg::zero(None),
    }
}

fn delete(rep: &mut Rep, secs: i64, media: Uuid) {
    let gone = Reg::new(Some(rep.now(secs).mark), rep.now(secs).mark);
    let found = rep.sheet.media.iter_mut().find(|m| m.id == media).unwrap();
    found.deleted = gone;
}

#[test]
fn the_extension_follows_from_the_kind() {
    assert_eq!(MediaKind::Photo.ext(), "jpg");
    assert_eq!(MediaKind::Voice.ext(), "m4a");
}

#[test]
fn the_media_of_two_devices_are_united() {
    let (a0, _, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));
    let photo = medium(&a, 30, take, MediaKind::Photo);
    let voice = medium(&b, 31, take, MediaKind::Voice);
    a.sheet.media.push(photo.clone());
    b.sheet.media.push(voice.clone());

    let merged = join(&a.sheet, &b.sheet);

    assert_eq!(merged.media, [photo, voice]);
    // Again, and with itself: nothing changes.
    assert_eq!(join(&merged, &a.sheet), merged);
    assert_eq!(join(&merged, &merged), merged);
}

#[test]
fn a_deletion_beats_an_older_copy_and_a_restore_beats_the_deletion() {
    let (a0, _, take) = base();
    let mut a = a0.fork(1);
    let photo = medium(&a, 30, take, MediaKind::Photo);
    a.sheet.media.push(photo.clone());
    let mut b = a.fork(2);

    delete(&mut b, 40, photo.id);
    let merged = join(&a.sheet, &b.sheet);
    assert!(merged.media[0].is_deleted());
    // An older copy that still has it does not bring it back.
    assert!(join(&merged, &a.sheet).media[0].is_deleted());

    let mut c = b.fork(3);
    c.sheet.media[0].deleted = Reg::new(None, c.now(50).mark);
    let restored = join(&merged, &c.sheet);
    assert!(!restored.media[0].is_deleted());
    assert!(join(&restored, &b.sheet).media[0].deleted.v.is_none());
}

#[test]
fn a_deletion_of_the_later_mark_wins_either_way() {
    let (a0, _, take) = base();
    let mut a = a0.fork(1);
    let photo = medium(&a, 30, take, MediaKind::Photo);
    a.sheet.media.push(photo.clone());
    let (mut b, mut c) = (a.fork(2), a.fork(3));

    delete(&mut b, 40, photo.id);
    delete(&mut c, 45, photo.id);
    let merged = join(&b.sheet, &c.sheet);

    assert_eq!(merged.media[0].deleted, c.sheet.media[0].deleted);
}

#[test]
fn a_schema_7_file_reads_with_no_media() {
    let (a0, _, _) = base();
    let mut json: Json =
        serde_json::from_str(&backup_json(std::slice::from_ref(&a0.sheet)).unwrap()).unwrap();
    json["schema"] = json!(7);
    json["projects"][0]["schema"] = json!(7);
    json["projects"][0].as_object_mut().unwrap().remove("media");

    let back = restore(&json.to_string()).unwrap();

    assert!(back[0].media.is_empty());
    assert_eq!(back[0].schema, SCHEMA);
}

#[test]
fn a_backup_and_a_device_file_keep_the_media() {
    let (mut a, _, take) = base();
    let photo = medium(&a, 30, take, MediaKind::Photo);
    let voice = medium(&a, 31, take, MediaKind::Voice);
    let voice_id = voice.id;
    a.sheet.media = vec![photo, voice];
    delete(&mut a, 40, voice_id);
    let sheets = std::slice::from_ref(&a.sheet);

    assert_eq!(restore(&backup_json(sheets).unwrap()).unwrap(), sheets);
    assert_eq!(read_device(&device_yaml(sheets).unwrap()).unwrap(), sheets);
}

/// A sheet with one day, a take and a splat.
fn owners() -> (Sheet, Uuid, Uuid, Uuid) {
    let mut sheet = new_sheet("Mythos");
    let day = sheet.add_day("DT05", at(STAMP_A)).unwrap().id();
    let take = sheet
        .add_take(day, slate("12", "4", 1), at(STAMP_A))
        .unwrap();
    let splat = sheet.add_splat(day, at(STAMP_A)).unwrap();

    (sheet, day, take, splat)
}

#[test]
fn a_photo_goes_to_a_take_or_a_splat_a_voice_note_to_a_take_only() {
    let (mut sheet, _, take, splat) = owners();

    sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    sheet
        .add_media(take, MediaKind::Voice, at(STAMP_A))
        .unwrap();
    sheet
        .add_media(splat, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let voice_on_splat = sheet.add_media(splat, MediaKind::Voice, at(STAMP_A));

    assert!(matches!(voice_on_splat, Err(VfxError::VoiceOnSplat)));
    assert_eq!(sheet.media.len(), 3);
    assert_eq!(sheet.media_of(take).count(), 2);
    assert_eq!(sheet.media_of(splat).count(), 1);
}

#[test]
fn the_owner_must_exist_and_be_living() {
    let (mut sheet, _, take, splat) = owners();
    let unknown = Uuid::new_v4();

    for kind in [MediaKind::Photo, MediaKind::Voice] {
        let err = sheet.add_media(unknown, kind, at(STAMP_A));
        assert!(
            matches!(err, Err(VfxError::NotFound { kind: "owner", .. })),
            "{kind:?}: {err:?}"
        );
    }

    sheet.remove(EntityKind::Take, take, at(STAMP_A)).unwrap();
    sheet.remove(EntityKind::Splat, splat, at(STAMP_A)).unwrap();
    for (owner, kind) in [
        (take, MediaKind::Photo),
        (take, MediaKind::Voice),
        (splat, MediaKind::Photo),
        // A deleted splat is not found, so the refusal is the same as for an unknown id.
        (splat, MediaKind::Voice),
    ] {
        let err = sheet.add_media(owner, kind, at(STAMP_A));
        assert!(
            matches!(err, Err(VfxError::NotFound { kind: "owner", .. })),
            "{kind:?}: {err:?}"
        );
    }
    assert!(sheet.media.is_empty());
}

#[test]
fn media_are_listed_in_birth_order_and_a_deleted_one_is_hidden() {
    let (mut sheet, _, take, _) = owners();
    let first = sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let second = sheet
        .add_media(take, MediaKind::Voice, at(STAMP_A))
        .unwrap();
    let third = sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let ids = |s: &Sheet| s.media_of(take).map(|m| m.id).collect::<Vec<_>>();
    assert_eq!(ids(&sheet), [first, second, third]);

    sheet.remove_media(second, at(STAMP_A)).unwrap();

    assert_eq!(ids(&sheet), [first, third]);
    // Not removed: the entry is deleted, its id stays taken.
    assert_eq!(sheet.media.len(), 3);
    assert!(sheet.remove_media(second, at(STAMP_A)).is_err());
}

#[test]
fn a_deleted_medium_comes_back_with_a_restore() {
    let (mut sheet, _, take, _) = owners();
    let id = sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();

    assert!(sheet.restore_media(id, at(STAMP_A)).is_err());
    sheet.remove_media(id, at(STAMP_A)).unwrap();
    sheet.restore_media(id, at(STAMP_A)).unwrap();

    assert_eq!(sheet.media_of(take).count(), 1);
}

#[test]
fn the_media_of_a_deleted_take_or_splat_read_as_gone_and_are_back_with_it() {
    let (mut sheet, day, take, splat) = owners();
    sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    sheet
        .add_media(splat, MediaKind::Photo, at(STAMP_A))
        .unwrap();

    sheet.remove(EntityKind::Take, take, at(STAMP_A)).unwrap();
    sheet.remove(EntityKind::Day, day, at(STAMP_A)).unwrap();
    assert_eq!(sheet.media_of(take).count(), 0);
    assert_eq!(sheet.media_of(splat).count(), 0);
    assert!(sheet.media.iter().all(|m| !m.is_deleted()));

    sheet
        .restore(TrashKind::Take, &take.to_string(), at(STAMP_A))
        .unwrap();
    sheet
        .restore(TrashKind::Splat, &splat.to_string(), at(STAMP_A))
        .unwrap();
    assert_eq!(sheet.media_of(take).count(), 1);
    assert_eq!(sheet.media_of(splat).count(), 1);
}

#[test]
fn an_edit_marks_a_medium_above_the_sheets_high_mark() {
    let (mut sheet, _, take, _) = owners();
    let mut rep = Rep::new(3, sheet.clone());
    let id = rep.edit(10, |s, now| {
        s.add_media(take, MediaKind::Photo, now).unwrap()
    });
    sheet = rep.sheet;
    let born = sheet.media[0].born;

    assert_eq!(sheet.high(), born);
    let now = Rep::new(3, sheet.clone()).now(20);
    sheet.remove_media(id, now).unwrap();
    assert_eq!(sheet.high(), now.mark);
}
/// A medium made on the project as the app shows it, like the session adds one.
fn add_medium(dev: &mut Dev, secs: i64, project: Uuid, owner: Uuid, kind: MediaKind) -> Uuid {
    dev.edit(secs, project, |s, now| {
        let media = Media {
            id: Uuid::new_v4(),
            born: now.mark,
            owner,
            kind,
            deleted: Reg::zero(None),
        };
        let id = media.id;
        s.media.push(media);

        id
    })
}

#[test]
fn joined_projects_keep_the_media_of_both() {
    let (mut a, mut b) = (Dev::new(1, Vec::new()), Dev::new(2, Vec::new()));
    let p1 = project(&mut a, 5, "Mythos");
    let p2 = project(&mut b, 6, "mythos ");
    let d1 = a.day(10, p1, "DT01");
    let t1 = a.take(11, p1, d1, slate("12", "4", 1));
    let d2 = b.day(20, p2, "DT02");
    let t2 = b.take(21, p2, d2, slate("5", "1", 1));
    let m1 = add_medium(&mut a, 12, p1, t1, MediaKind::Photo);
    let m2 = add_medium(&mut b, 22, p2, t2, MediaKind::Voice);

    let mut dev = a.merged(&b, 3);
    dev.join_projects(50, p2, p1);
    let flat = dev.flat(p1);

    let ids: Vec<_> = flat.media.iter().map(|m| m.id).collect();
    assert_eq!(ids, vec![m1, m2]);
    assert_eq!(flat.media_of(t1).count(), 1);
    assert_eq!(flat.media_of(t2).count(), 1);

    // A medium made on the joined project is stored once; deleting it is written back.
    let m3 = add_medium(&mut dev, 60, p1, t2, MediaKind::Photo);
    assert_eq!(dev.flat(p1).media.len(), 3);
    let stored: usize = dev.sheets.iter().map(|s| s.media.len()).sum();
    assert_eq!(stored, 3);
    dev.edit(70, p1, |s, now| s.remove_media(m3, now).unwrap());
    assert_eq!(dev.flat(p1).media_of(t2).count(), 1);
}

#[test]
fn joined_days_keep_the_media_of_both_days_takes() {
    let mut base = new_sheet("Mythos");
    let project = base.id;
    base.add_day("DT05", at(STAMP_A)).unwrap();
    base.days.clear();
    let mut a = Dev::new(1, vec![base.clone()]);
    let mut b = Dev::new(2, vec![base]);
    let d1 = a.day(10, project, "DT05");
    let t1 = a.take(11, project, d1, slate("12", "4", 1));
    let d2 = b.day(20, project, "DT05");
    let t2 = b.take(21, project, d2, slate("12", "4", 2));
    let m1 = add_medium(&mut a, 12, project, t1, MediaKind::Photo);
    let m2 = add_medium(&mut b, 22, project, t2, MediaKind::Voice);

    let mut dev = a.merged(&b, 3);
    dev.join_days(50, project, d2, d1);
    let flat = dev.flat(project);

    assert_eq!(flat.takes_of(d1).count(), 2);
    assert_eq!(flat.media_of(t1).map(|m| m.id).collect::<Vec<_>>(), [m1]);
    assert_eq!(flat.media_of(t2).map(|m| m.id).collect::<Vec<_>>(), [m2]);
    assert_eq!(dev.stored(project).media.len(), 2);
}

fn gone_ids(sheet: &Sheet) -> Vec<Uuid> {
    sheet.gone_media().iter().map(|g| g.id).collect()
}

#[test]
fn a_living_owner_with_living_media_has_none_gone() {
    let (mut sheet, _, take, splat) = owners();
    sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    sheet
        .add_media(splat, MediaKind::Photo, at(STAMP_A))
        .unwrap();

    assert!(sheet.gone_media().is_empty());
}

#[test]
fn a_deleted_medium_is_gone_with_its_mark_and_back_when_restored() {
    let (mut sheet, _, take, _) = owners();
    let id = sheet
        .add_media(take, MediaKind::Voice, at(STAMP_A))
        .unwrap();
    let now = at(STAMP_A);
    sheet.remove_media(id, now).unwrap();

    let gone = sheet.gone_media();
    assert_eq!(gone.len(), 1);
    assert_eq!(
        (gone[0].id, gone[0].kind, gone[0].mark),
        (id, MediaKind::Voice, now.mark)
    );

    sheet.restore_media(id, at(STAMP_A)).unwrap();
    assert!(sheet.gone_media().is_empty());
}

#[test]
fn the_media_of_a_deleted_take_or_splat_are_gone_with_its_mark() {
    let (mut sheet, _, take, splat) = owners();
    let photo = sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let scan = sheet
        .add_media(splat, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let now = at(STAMP_A);
    sheet.remove(EntityKind::Take, take, now).unwrap();
    sheet.remove(EntityKind::Splat, splat, now).unwrap();

    let marks: Vec<_> = sheet.gone_media().iter().map(|g| (g.id, g.mark)).collect();
    assert_eq!(marks, [(photo, now.mark), (scan, now.mark)]);

    sheet
        .restore(TrashKind::Take, &take.to_string(), at(STAMP_A))
        .unwrap();
    assert_eq!(gone_ids(&sheet), [scan]);
}

#[test]
fn the_later_of_the_medium_and_its_owner_hides_it() {
    let (mut sheet, _, take, _) = owners();
    let id = sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let (first, second) = (at(STAMP_A), at(STAMP_A));
    sheet.remove_media(id, second).unwrap();
    sheet.remove(EntityKind::Take, take, first).unwrap();

    assert_eq!(sheet.gone_media()[0].mark, second.mark);
}

#[test]
fn the_media_of_a_deleted_day_are_gone_and_back_with_the_day() {
    let (mut sheet, day, take, splat) = owners();
    sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    sheet
        .add_media(splat, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let now = at(STAMP_A);
    sheet.remove(EntityKind::Day, day, now).unwrap();

    assert_eq!(sheet.gone_media().len(), 2);
    assert!(sheet.gone_media().iter().all(|g| g.mark == now.mark));

    sheet
        .restore(TrashKind::Day, &day.to_string(), at(STAMP_A))
        .unwrap();
    assert!(sheet.gone_media().is_empty());
}

#[test]
fn the_media_of_a_deleted_project_are_gone() {
    let (mut sheet, _, take, _) = owners();
    sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    let now = at(STAMP_A);
    sheet.remove_project(now);

    assert_eq!(sheet.gone_media().len(), 1);
    assert_eq!(sheet.gone_media()[0].mark, now.mark);
}

#[test]
fn a_medium_of_an_unknown_owner_is_not_gone() {
    let (mut sheet, _, take, _) = owners();
    let id = sheet
        .add_media(take, MediaKind::Photo, at(STAMP_A))
        .unwrap();
    sheet.media.iter_mut().find(|m| m.id == id).unwrap().owner = Uuid::new_v4();

    assert!(sheet.gone_media().is_empty());
}
