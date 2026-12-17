#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{catalog, files, ids};
use klappe_material::{refresh, Catalog, Part};

fn first(list: &[&str]) -> Catalog {
    refresh(&catalog(), files(list), &mut ids())
}

#[test]
fn a_first_scan_makes_recordings() {
    let c = first(&["a/C1.NEV", "a/C1.LRF", "a/C2.NEV"]);

    assert_eq!(c.recordings.len(), 2);
    assert_eq!(c.recordings[0].id, "r1");
    assert_eq!(c.recordings[0].files.len(), 2);
    assert_eq!(c.files.len(), 3);
    assert!(c.missing.is_empty());
}

#[test]
fn existing_recordings_keep_what_the_user_set() {
    let mut c = first(&["a/C1.NEV"]);
    c.recordings[0].role = Some("main".into());
    c.recordings[0].assigned.take = Some(3);
    c.recordings[0].rejected.push("role:sound".into());

    let c = refresh(&c, files(&["a/C1.NEV", "a/C9.NEV"]), &mut || {
        "r9".to_string()
    });

    assert_eq!(c.recordings.len(), 2);
    assert_eq!(c.recordings[0].id, "r1");
    assert_eq!(c.recordings[0].role.as_deref(), Some("main"));
    assert_eq!(c.recordings[0].assigned.take, Some(3));
    assert_eq!(c.recordings[0].rejected, vec!["role:sound".to_string()]);
    assert_eq!(c.recordings[1].id, "r9");
}

#[test]
fn a_new_file_with_a_known_stem_joins() {
    let c = first(&["a/C1.NEV"]);
    let c = refresh(&c, files(&["a/C1.NEV", "a/C1.LRF"]), &mut ids());

    assert_eq!(c.recordings.len(), 1);
    assert_eq!(c.recordings[0].files.len(), 2);
}

#[test]
fn a_new_chapter_joins_even_when_the_first_is_gone() {
    let c = first(&["g/GX010042.MP4"]);
    let c = refresh(&c, files(&["g/GX020042.MP4"]), &mut ids());

    assert_eq!(c.recordings.len(), 1);
    assert_eq!(c.recordings[0].files.len(), 2);
    assert_eq!(c.recordings[0].files[1].part, Part::Piece(2));
    assert_eq!(c.missing, vec!["g/GX010042.MP4".to_string()]);
}

#[test]
fn the_next_image_joins_the_series_and_turns_the_first_into_a_frame() {
    let c = first(&["i/DSC_1.NEF"]);
    assert_eq!(c.recordings[0].files[0].part, Part::Original);

    let c = refresh(&c, files(&["i/DSC_1.NEF", "i/DSC_2.NEF"]), &mut ids());

    assert_eq!(c.recordings.len(), 1);
    assert!(c.recordings[0].files.iter().all(|v| v.part == Part::Frame));
}

#[test]
fn a_vanished_file_is_missing_and_stays() {
    let c = first(&["a/C1.NEV", "a/C2.NEV"]);
    let c = refresh(&c, files(&["a/C1.NEV"]), &mut ids());

    assert_eq!(c.missing, vec!["a/C2.NEV".to_string()]);
    assert_eq!(c.recordings.len(), 2);
    assert_eq!(c.recordings[1].files[0].path, "a/C2.NEV");
    assert!(c.files.iter().any(|f| f.path == "a/C2.NEV"));
}

#[test]
fn a_returning_file_is_no_longer_missing() {
    let c = first(&["a/C1.NEV"]);
    let c = refresh(&c, files(&[]), &mut ids());
    assert_eq!(c.missing.len(), 1);

    let c = refresh(&c, files(&["a/C1.NEV"]), &mut ids());
    assert!(c.missing.is_empty());
    assert_eq!(c.recordings.len(), 1);
}

#[test]
fn refreshing_twice_is_refreshing_once() {
    let scan = &[
        "a/C1.NEV",
        "a/C1.LRF",
        "g/GX010001.MP4",
        "g/GX020001.MP4",
        "i/D_1.NEF",
        "i/D_2.NEF",
    ];
    let old = first(&["a/C1.NEV", "a/C3.NEV", "i/D_1.NEF"]);

    let once = refresh(&old, files(scan), &mut ids());
    let twice = refresh(&once, files(scan), &mut ids());

    assert_eq!(once, twice);
}

#[test]
fn forgetting_a_missing_file_drops_it_and_an_empty_recording() {
    let c = first(&["a/C1.NEV", "a/C1.LRF", "a/C2.NEV"]);
    let mut c = refresh(&c, files(&["a/C1.LRF"]), &mut ids());
    assert_eq!(c.missing.len(), 2);

    c.forget("a/C2.NEV");
    c.forget("a/C1.NEV");

    assert!(c.missing.is_empty());
    assert_eq!(c.recordings.len(), 1);
    assert_eq!(c.recordings[0].files.len(), 1);
    assert_eq!(c.files.len(), 1);
}

/// A file that closes the gap of a series joins both halves into one recording, as long
/// as the user set nothing on the second half.
#[test]
fn a_filled_gap_joins_the_series() {
    let first = refresh(
        &catalog(),
        files(&["i/DSC_1.NEF", "i/DSC_3.NEF"]),
        &mut ids(),
    );
    assert_eq!(first.recordings.len(), 2);

    let all = files(&["i/DSC_1.NEF", "i/DSC_2.NEF", "i/DSC_3.NEF"]);
    let joined = refresh(&first, all.clone(), &mut ids());
    assert_eq!(joined.recordings.len(), 1);
    assert_eq!(joined.recordings[0].files.len(), 3);
    assert!(joined.recordings[0]
        .files
        .iter()
        .all(|v| v.part == Part::Frame));

    let mut kept = first.clone();
    kept.recordings[1].role = Some("scan".into());
    assert_eq!(refresh(&kept, all, &mut ids()).recordings.len(), 2);
}

/// A catalog from before the proxy folder was known holds the proxy as a recording of its own:
/// the original's recording takes it in, unless the user set something on it.
#[test]
fn a_proxy_recorded_alone_joins_its_original() {
    let mut old = first(&["a/Z1.NEV"]);
    old.recordings[0].role = Some("main".into());
    let mut proxy = first(&["a/Proxy/Z1.MP4"]);
    proxy.recordings[0].id = "p1".into();
    old.recordings.insert(0, proxy.recordings.remove(0));
    old.files.append(&mut proxy.files);
    let scan = files(&["a/Proxy/Z1.MP4", "a/Z1.NEV"]);

    let joined = refresh(&old, scan.clone(), &mut ids());
    assert_eq!(joined.recordings.len(), 1);
    assert_eq!(joined.recordings[0].id, "r1");
    assert_eq!(joined.recordings[0].role.as_deref(), Some("main"));
    assert_eq!(joined.recordings[0].files.len(), 2);

    old.recordings[0].role = Some("sound".into());
    assert_eq!(refresh(&old, scan, &mut ids()).recordings.len(), 2);
}

/// What lies beside the proxy joins too and never makes the proxy's recording the home, though
/// its path sorts before the original's.
#[test]
fn a_proxy_with_a_sidecar_joins_its_original() {
    let mut old = first(&["a/Z1.NEV"]);
    old.recordings[0].role = Some("main".into());
    let mut proxy = first(&["a/Proxy/Z1.JPG", "a/Proxy/Z1.MP4"]);
    proxy.recordings[0].id = "p1".into();
    old.recordings.append(&mut proxy.recordings);
    old.files.append(&mut proxy.files);

    let scan = files(&["a/Proxy/Z1.JPG", "a/Proxy/Z1.MP4", "a/Z1.NEV"]);
    let joined = refresh(&old, scan, &mut ids());

    assert_eq!(joined.recordings.len(), 1);
    assert_eq!(joined.recordings[0].id, "r1");
    assert_eq!(joined.recordings[0].files.len(), 3);
}

/// A witness of a recording that another takes in is then a witness of that one.
#[test]
fn a_witness_follows_the_recording_taken_in() {
    let mut old = first(&["a/W1.NEV", "a/Z1.NEV"]);
    let mut proxy = first(&["a/Proxy/Z1.MP4"]);
    proxy.recordings[0].id = "p1".into();
    old.recordings.append(&mut proxy.recordings);
    old.files.append(&mut proxy.files);
    old.recordings[0].witness_of = Some("p1".into());

    let scan = files(&["a/Proxy/Z1.MP4", "a/W1.NEV", "a/Z1.NEV"]);
    let joined = refresh(&old, scan, &mut ids());

    assert_eq!(joined.recordings.len(), 2);
    assert_eq!(joined.recordings[0].witness_of.as_deref(), Some("r2"));
}
