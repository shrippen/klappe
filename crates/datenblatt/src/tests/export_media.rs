//! The media in the day's ZIP and in `datenblatt.json`.

use std::collections::HashMap;

use super::export::unzip;
use super::*;

/// Bytes of a medium: its id, so each file is told from the others.
fn bytes_of(media: &Media) -> Vec<u8> {
    media.id.to_string().into_bytes()
}

fn everything(media: &Media) -> Option<Vec<u8>> {
    Some(bytes_of(media))
}

/// A day with a take that has two photos and two voice notes (made in this order: photo,
/// voice, photo, voice) and a splat with a photo.
struct Day {
    fx: Fx,
    take: Uuid,
    splat: Uuid,
    take_media: Vec<Uuid>,
    splat_photo: Uuid,
}

fn day_with_media() -> Day {
    let mut fx = fixture();
    let take = fx
        .sheet
        .add_take(fx.day, slate("12", "4", 3), at(STAMP_A))
        .unwrap();
    let splat = fx.sheet.add_splat(fx.day, at(STAMP_A)).unwrap();
    let kinds = [
        MediaKind::Photo,
        MediaKind::Voice,
        MediaKind::Photo,
        MediaKind::Voice,
    ];
    let take_media = kinds
        .into_iter()
        .map(|k| fx.sheet.add_media(take, k, at(STAMP_A)).unwrap())
        .collect();
    let splat_photo = fx
        .sheet
        .add_media(splat, MediaKind::Photo, at(STAMP_A))
        .unwrap();

    Day {
        fx,
        take,
        splat,
        take_media,
        splat_photo,
    }
}

fn files(zip: &[u8]) -> HashMap<String, Vec<u8>> {
    unzip(zip).into_iter().collect()
}

fn json_of(day: &Day) -> Json {
    serde_json::from_str(&day_json(PROJECT, &day.fx.sheet, day.fx.day).unwrap()).unwrap()
}

#[test]
fn the_files_lie_next_to_their_yaml_numbered_per_kind() {
    let d = day_with_media();

    let zip = day_zip(PROJECT, &d.fx.sheet, d.fx.day, &everything, None).unwrap();

    assert!(zip.missing.is_empty());
    let got = files(&zip.bytes);
    let folder = "DT05/Takes/12_4_T3";
    let m = &d.take_media;
    let want = [
        (format!("{folder}/foto_1.jpg"), m[0]),
        (format!("{folder}/sprachnotiz_1.m4a"), m[1]),
        (format!("{folder}/foto_2.jpg"), m[2]),
        (format!("{folder}/sprachnotiz_2.m4a"), m[3]),
        ("DT05/Splats/S1/foto_1.jpg".to_string(), d.splat_photo),
    ];
    for (path, id) in want {
        assert_eq!(got.get(&path), Some(&id.to_string().into_bytes()), "{path}");
    }
    assert!(got.contains_key(&format!("{folder}/take.yaml")));
    assert!(got.contains_key("DT05/Splats/S1/splat.yaml"));
}

#[test]
fn a_deleted_medium_is_not_exported_and_the_numbers_close_up() {
    let mut d = day_with_media();
    d.fx.sheet
        .remove_media(d.take_media[0], at(STAMP_A))
        .unwrap();

    let zip = day_zip(PROJECT, &d.fx.sheet, d.fx.day, &everything, None).unwrap();

    let got = files(&zip.bytes);
    let folder = "DT05/Takes/12_4_T3";
    assert_eq!(
        got.get(&format!("{folder}/foto_1.jpg")),
        Some(&d.take_media[2].to_string().into_bytes())
    );
    assert!(!got.contains_key(&format!("{folder}/foto_2.jpg")));
    assert!(!String::from_utf8_lossy(&got["DT05/datenblatt.json"])
        .contains(&d.take_media[0].to_string()));
}

#[test]
fn the_media_of_a_deleted_take_are_not_exported() {
    let mut d = day_with_media();
    d.fx.sheet
        .remove(EntityKind::Take, d.take, at(STAMP_A))
        .unwrap();

    let zip = day_zip(PROJECT, &d.fx.sheet, d.fx.day, &everything, None).unwrap();

    let names: Vec<_> = files(&zip.bytes).into_keys().collect();
    assert!(names.iter().all(|n| !n.ends_with(".m4a")), "{names:?}");
    assert!(names.contains(&"DT05/Splats/S1/foto_1.jpg".to_string()));
}

#[test]
fn a_medium_without_bytes_is_named_and_the_export_runs() {
    let d = day_with_media();
    let lost = d.take_media[1];
    let source = |m: &Media| (m.id != lost).then(|| bytes_of(m));

    let zip = day_zip(PROJECT, &d.fx.sheet, d.fx.day, &source, None).unwrap();

    assert_eq!(zip.missing, [lost]);
    let got = files(&zip.bytes);
    assert!(!got.contains_key("DT05/Takes/12_4_T3/sprachnotiz_1.m4a"));
    assert!(got.contains_key("DT05/Takes/12_4_T3/foto_1.jpg"));
    let json: Json = serde_json::from_slice(&got["DT05/datenblatt.json"]).unwrap();
    let entry = json["media"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == json!(lost.to_string()))
        .unwrap();
    assert!(entry["file"].is_null());
    assert_eq!(GapKind::MEDIA_MISSING, "vfx.warn.media_missing");
    assert!(all_keys().contains(&GapKind::MEDIA_MISSING.to_string()));
}

#[test]
fn datenblatt_json_lists_the_media_with_their_files() {
    let d = day_with_media();

    let zip = day_zip(PROJECT, &d.fx.sheet, d.fx.day, &everything, None).unwrap();

    let json: Json = serde_json::from_slice(&files(&zip.bytes)["DT05/datenblatt.json"]).unwrap();
    let list = json["media"].as_array().unwrap();
    assert_eq!(list.len(), 5);
    let first = &list[0];
    assert_eq!(first["id"], json!(d.take_media[0].to_string()));
    assert_eq!(first["owner"], json!(d.take.to_string()));
    assert_eq!(first["kind"], json!("photo"));
    assert_eq!(first["file"], json!("DT05/Takes/12_4_T3/foto_1.jpg"));
    assert!(first["time"].as_str().unwrap().ends_with('Z'));
    assert_eq!(list[1]["kind"], json!("voice"));
    assert_eq!(list[4]["owner"], json!(d.splat.to_string()));
    assert_eq!(list[4]["file"], json!("DT05/Splats/S1/foto_1.jpg"));
}

#[test]
fn datenblatt_json_alone_has_no_files() {
    let d = day_with_media();

    let json = json_of(&d);

    assert_eq!(json["schema"], json!(3));
    assert_eq!(json["media"].as_array().unwrap().len(), 5);
    assert!(json["media"]
        .as_array()
        .unwrap()
        .iter()
        .all(|m| m["file"].is_null()));
}

#[test]
fn take_and_splat_yaml_keep_their_schema_and_name_no_media() {
    let d = day_with_media();

    let got = files(
        &day_zip(PROJECT, &d.fx.sheet, d.fx.day, &everything, None)
            .unwrap()
            .bytes,
    );

    let text = |name: &str| String::from_utf8(got[name].clone()).unwrap();
    assert!(text("DT05/Takes/12_4_T3/take.yaml").starts_with("schema: 3"));
    assert!(text("DT05/Splats/S1/splat.yaml").starts_with("schema: 2"));
    assert!(!text("DT05/Takes/12_4_T3/take.yaml").contains("foto"));
}
