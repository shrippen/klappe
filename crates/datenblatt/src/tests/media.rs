//! Photos and voice notes: the join, the schema and the backup (rules: further down).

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
        assert!(matches!(err, Err(VfxError::NotFound { .. })), "{kind:?}");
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
        assert!(matches!(err, Err(VfxError::NotFound { .. })), "{kind:?}");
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
