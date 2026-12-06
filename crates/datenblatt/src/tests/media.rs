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
