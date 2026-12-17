#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{file, files, paths, shot};
use klappe_material::{group, GroupRules, MediaKind, Part};

fn run(list: &[&str]) -> Vec<Vec<(String, Part)>> {
    let fs = files(list);
    group(&fs, &GroupRules::default())
        .iter()
        .map(|g| g.iter().map(|v| (v.path.clone(), v.part)).collect())
        .collect()
}

#[test]
fn original_with_proxy_and_sidecars() {
    let groups = run(&["a/C0001.NEV", "a/C0001.LRF", "a/c0001.srt", "a/C0002.NEV"]);

    // A group's files are ordered by path.
    assert_eq!(
        groups,
        vec![
            vec![
                ("a/C0001.LRF".to_string(), Part::Proxy),
                ("a/C0001.NEV".to_string(), Part::Original),
                ("a/c0001.srt".to_string(), Part::Sidecar),
            ],
            vec![("a/C0002.NEV".to_string(), Part::Original)],
        ]
    );
}

#[test]
fn mp4_beside_an_original_is_a_proxy() {
    let groups = run(&["x/A001.BRAW", "x/A001.MP4"]);

    assert_eq!(groups.len(), 1);
    assert_eq!(
        groups[0],
        vec![
            ("x/A001.BRAW".to_string(), Part::Original),
            ("x/A001.MP4".to_string(), Part::Proxy)
        ]
    );
}

#[test]
fn mp4_alone_is_the_original() {
    let groups = run(&["x/clip.mov", "x/clip.xml"]);

    assert_eq!(
        groups,
        vec![vec![
            ("x/clip.mov".to_string(), Part::Original),
            ("x/clip.xml".to_string(), Part::Sidecar)
        ]]
    );
}

#[test]
fn dng_video_is_an_original() {
    let mut raw = file("d/take1.dng");
    raw.meta.kind = MediaKind::Video;
    let fs = vec![raw, file("d/take1.mp4")];
    let groups = group(&fs, &GroupRules::default());

    assert_eq!(
        paths(&groups[0]),
        vec![
            ("d/take1.dng", Part::Original),
            ("d/take1.mp4", Part::Proxy)
        ]
    );
}

#[test]
fn same_stem_in_other_folders_is_apart() {
    assert_eq!(run(&["a/C1.NEV", "b/C1.NEV"]).len(), 2);
}

#[test]
fn gopro_chapters_are_pieces_of_one_recording() {
    let groups = run(&[
        "g/GX020042.MP4",
        "g/GX010042.MP4",
        "g/GX010042.LRV",
        "g/GX010042.THM",
        "g/GX010043.MP4",
    ]);

    assert_eq!(groups.len(), 2);
    assert_eq!(
        groups[0],
        vec![
            ("g/GX010042.MP4".to_string(), Part::Piece(1)),
            ("g/GX010042.LRV".to_string(), Part::Proxy),
            ("g/GX010042.THM".to_string(), Part::Sidecar),
            ("g/GX020042.MP4".to_string(), Part::Piece(2)),
        ]
    );
    assert_eq!(
        groups[1],
        vec![("g/GX010043.MP4".to_string(), Part::Piece(1))]
    );
}

#[test]
fn gopro_prefixes_gh_and_gp() {
    let groups = run(&["g/GH010001.MP4", "g/GH020001.MP4", "g/GP010001.MP4"]);

    assert_eq!(groups.len(), 2);
}

#[test]
fn consecutive_images_form_a_series() {
    let groups = run(&["i/DSC_7839.NEF", "i/DSC_7840.NEF", "i/DSC_7841.NEF"]);

    assert_eq!(groups.len(), 1);
    assert!(groups[0].iter().all(|(_, part)| *part == Part::Frame));
    assert_eq!(groups[0].len(), 3);
}

#[test]
fn a_missing_number_splits_the_series() {
    let groups = run(&["i/DSC_1.NEF", "i/DSC_2.NEF", "i/DSC_4.NEF", "i/DSC_5.NEF"]);

    assert_eq!(groups.len(), 2);
}

#[test]
fn a_time_jump_splits_the_series() {
    let fs = vec![
        shot("i/DSC_1.NEF", "2026-05-01T10:00:00Z"),
        shot("i/DSC_2.NEF", "2026-05-01T10:00:05Z"),
        shot("i/DSC_3.NEF", "2026-05-01T10:05:00Z"),
    ];
    let groups = group(&fs, &GroupRules::default());

    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].len(), 2);
}

#[test]
fn the_gap_is_a_rule() {
    let fs = vec![
        shot("i/DSC_1.NEF", "2026-05-01T10:00:00Z"),
        shot("i/DSC_2.NEF", "2026-05-01T10:00:30Z"),
    ];
    let wide = GroupRules { series_gap_s: 60.0 };

    assert_eq!(group(&fs, &GroupRules::default()).len(), 2);
    assert_eq!(group(&fs, &wide).len(), 1);
}

#[test]
fn nef_and_jpg_are_two_versions_of_one_frame() {
    let groups = run(&["i/DSC_1.NEF", "i/DSC_1.JPG", "i/DSC_2.NEF", "i/DSC_2.JPG"]);

    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].len(), 4);
    assert!(groups[0].iter().all(|(_, part)| *part == Part::Frame));
}

#[test]
fn nef_and_jpg_of_a_lone_frame_stay_together() {
    let groups = run(&["i/DSC_9.NEF", "i/DSC_9.JPG"]);

    assert_eq!(groups.len(), 1);
    assert!(groups[0].iter().all(|(_, part)| *part == Part::Frame));
}

#[test]
fn a_single_image_is_a_recording_of_its_own() {
    let groups = run(&["i/IMG_0001.JPG", "i/IMG_0001.xmp", "i/SNAP.PNG"]);

    assert_eq!(groups.len(), 2);
    assert_eq!(
        groups[0],
        vec![
            ("i/IMG_0001.JPG".to_string(), Part::Original),
            ("i/IMG_0001.xmp".to_string(), Part::Sidecar),
        ]
    );
}

#[test]
fn different_prefixes_are_different_series() {
    assert_eq!(run(&["i/DSC_1.NEF", "i/IMG_2.NEF"]).len(), 2);
}

#[test]
fn everything_else_is_one_file_one_recording() {
    let groups = run(&["n/notes.txt", "n/take.wav", "n/take2.wav"]);

    assert_eq!(groups.len(), 3);
}

#[test]
fn clips_with_consecutive_numbers_stay_apart() {
    assert_eq!(run(&["v/C0001.MP4", "v/C0002.MP4"]).len(), 2);
}

/// A still beside a video of the same name is its thumbnail, not a frame of a series:
/// two takes must not become one recording.
#[test]
fn a_thumbnail_beside_a_clip_is_a_sidecar() {
    let groups = run(&["v/C0001.MP4", "v/C0001.JPG", "v/C0002.MP4", "v/C0002.JPG"]);
    assert_eq!(groups.len(), 2);
    let jpg = groups[0].iter().find(|(p, _)| p.ends_with(".JPG")).unwrap();
    assert_eq!(jpg.1, Part::Sidecar);
}

/// A GoPro writes its proxy as GL010042.LRV beside GX010042.MP4: one recording.
#[test]
fn a_gopro_proxy_with_gl_joins_its_clip() {
    let groups = run(&["g/GX010042.MP4", "g/GL010042.LRV"]);
    assert_eq!(groups.len(), 1);
    assert!(groups[0].contains(&("g/GL010042.LRV".to_string(), Part::Proxy)));
}

/// The folder DaVinci Resolve links proxies from, as `klappe-abzug` and Blackmagic's Proxy
/// Generator fill it.
#[test]
fn a_video_in_the_proxy_folder_joins_its_clip() {
    assert_eq!(
        run(&["a/C1.NEV", "a/Proxy/C1.MP4", "a/C2.MP4", "a/Proxy/C2.mov"]),
        vec![
            vec![
                ("a/C1.NEV".to_string(), Part::Original),
                ("a/Proxy/C1.MP4".to_string(), Part::Proxy)
            ],
            vec![
                ("a/C2.MP4".to_string(), Part::Original),
                ("a/Proxy/C2.mov".to_string(), Part::Proxy)
            ],
        ]
    );
    assert_eq!(run(&["C1.NEV", "Proxy/C1.MP4"]).len(), 1);
}

#[test]
fn a_video_in_the_proxy_folder_without_a_clip_stays_alone() {
    let groups = run(&["a/C1.NEV", "a/Proxy/C2.MP4", "a/Other/C1.MP4"]);

    assert_eq!(groups.len(), 3);
    assert!(groups.iter().all(|g| g[0].1 == Part::Original));
}

#[test]
fn a_gopro_chapter_keeps_its_proxy_from_the_proxy_folder() {
    let groups = run(&["g/GX010042.MP4", "g/GX020042.MP4", "g/Proxy/GX020042.mov"]);

    assert_eq!(groups.len(), 1);
    assert!(groups[0].contains(&("g/Proxy/GX020042.mov".to_string(), Part::Proxy)));
}

/// A still or sidecar beside the proxy goes with it; a lone one stays a unit of its own.
#[test]
fn what_lies_beside_a_proxy_goes_with_it() {
    assert_eq!(
        run(&[
            "a/C1.NEV",
            "a/Proxy/C1.JPG",
            "a/Proxy/C1.MP4",
            "a/Proxy/C1.XML"
        ]),
        vec![vec![
            ("a/C1.NEV".to_string(), Part::Original),
            ("a/Proxy/C1.JPG".to_string(), Part::Sidecar),
            ("a/Proxy/C1.MP4".to_string(), Part::Proxy),
            ("a/Proxy/C1.XML".to_string(), Part::Sidecar),
        ]]
    );
    assert_eq!(run(&["a/C1.NEV", "a/Proxy/C1.JPG"]).len(), 2);
}
