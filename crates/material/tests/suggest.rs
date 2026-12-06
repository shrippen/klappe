#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{catalog, clip, file, ids};
use klappe_material::{
    accept, refresh, reject, suggest, Catalog, ClockOffsets, FileInfo, MaterialError, Proposal,
    Reason, RoleList, Suggestion,
};

fn build(scan: Vec<FileInfo>) -> Catalog {
    refresh(&catalog(), scan, &mut ids())
}

fn all(c: &Catalog) -> Vec<Suggestion> {
    suggest(c, &RoleList::standard(), &ClockOffsets::new())
}

fn role_of(s: &Suggestion) -> Option<&str> {
    match &s.proposal {
        Proposal::Role(r) => Some(r),
        _ => None,
    }
}

#[test]
fn folder_names_give_roles() {
    let table = [
        ("Day1/Trash/C1.mp4", "reject"),
        ("Day1/False Take/C1.mp4", "reject"),
        ("Day1/Ausschuss/C1.mp4", "reject"),
        ("Day1/WITNESS/C1.mp4", "witness"),
        ("Day1/Ton/C1.mp4", "sound"),
        ("Day1/04_Drohne/C1.mp4", "drone"),
        ("Day1/DJI/C1.mp4", "drone"),
        ("Day1/Splats/C1.mp4", "scan"),
        ("Day1/HDRI/C1.mp4", "hdri"),
        ("Day1/LoRAs/C1.mp4", "training"),
        ("Day1/Referenz/C1.mp4", "reference"),
        ("Day1/A-Cam/C1.mp4", "main"),
        ("Day1/Hauptshot/C1.mp4", "main"),
    ];
    for (path, role) in table {
        let found = all(&build(vec![file(path)]));
        assert_eq!(found.len(), 1, "{path}");
        assert_eq!(role_of(&found[0]), Some(role), "{path}");
        assert_eq!(found[0].key, format!("role:{role}"));
    }
}

#[test]
fn the_folder_name_is_the_reason() {
    let found = all(&build(vec![file("Day1/Ton/C1.mp4")]));

    assert_eq!(found[0].reason, Reason::FolderName("Ton".into()));
}

#[test]
fn the_innermost_matching_folder_wins() {
    let found = all(&build(vec![file("Trash/Ton/C1.mp4")]));

    assert_eq!(role_of(&found[0]), Some("sound"));
}

#[test]
fn no_matching_folder_no_role() {
    assert!(all(&build(vec![file("Day1/Cam1/C1.mp4")])).is_empty());
}

#[test]
fn audio_only_is_sound() {
    let found = all(&build(vec![file("Day1/take.wav")]));

    assert_eq!(role_of(&found[0]), Some("sound"));
    assert_eq!(found[0].reason, Reason::SameKind);
}

#[test]
fn a_role_missing_from_the_list_is_not_suggested() {
    let c = build(vec![file("Day1/Drohne/C1.mp4")]);
    let mut roles = RoleList::standard();
    roles.roles.retain(|r| r.id != "drone");

    assert!(suggest(&c, &roles, &ClockOffsets::new()).is_empty());
}

#[test]
fn a_sound_name_gives_the_slate() {
    let found = all(&build(vec![file("Ton/04-004_001.WAV")]));
    let slate = found.iter().find(|s| s.key.starts_with("slate")).unwrap();

    assert_eq!(slate.key, "slate:4-4-1");
    assert_eq!(
        slate.proposal,
        Proposal::Slate {
            scene: "4".into(),
            shot: "4".into(),
            take: 1
        }
    );
    assert_eq!(slate.reason, Reason::SoundFileName);
}

#[test]
fn slate_letters_are_kept() {
    let found = all(&build(vec![file("Ton/4A-12_3.wav")]));
    let slate = found.iter().find(|s| s.key.starts_with("slate")).unwrap();

    assert_eq!(slate.key, "slate:4A-12-3");
}

#[test]
fn other_audio_names_give_no_slate() {
    for name in [
        "Ton/take.wav",
        "Ton/x-1_2.wav",
        "Ton/4_2.wav",
        "Ton/4-1_x.wav",
    ] {
        let found = all(&build(vec![file(name)]));

        assert!(found.iter().all(|s| !s.key.starts_with("slate")), "{name}");
    }
}

#[test]
fn a_full_assignment_hides_the_slate() {
    let mut c = build(vec![file("Ton/04-004_001.WAV")]);
    c.recordings[0].assigned.scene = Some("s".into());
    c.recordings[0].assigned.shot = Some("h".into());
    c.recordings[0].assigned.take = Some(1);

    assert!(all(&c).iter().all(|s| !s.key.starts_with("slate")));
}

fn two_cams() -> Catalog {
    let mut c = build(vec![
        clip("A/C1.mp4", "2026-05-01T10:00:00Z", 60.0, "1"),
        clip("B/D1.mp4", "2026-05-01T10:00:20Z", 30.0, "2"),
        clip("B/D2.mp4", "2026-05-01T12:00:00Z", 30.0, "2"),
    ]);
    c.recordings[0].role = Some("main".into());
    c
}

fn witnesses(c: &Catalog, offsets: &ClockOffsets) -> Vec<Suggestion> {
    suggest(c, &RoleList::standard(), offsets)
        .into_iter()
        .filter(|s| matches!(s.proposal, Proposal::WitnessOf(_)))
        .collect()
}

#[test]
fn overlap_with_main_gives_a_witness() {
    let found = witnesses(&two_cams(), &ClockOffsets::new());

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].recording, "r2");
    assert_eq!(found[0].key, "witness:r1");
    assert_eq!(found[0].proposal, Proposal::WitnessOf("r1".into()));
    assert_eq!(found[0].reason, Reason::TimeOverlap);
}

#[test]
fn an_offset_can_bring_a_clip_into_the_main() {
    let mut offsets = ClockOffsets::new();
    offsets.insert("Acme C1 2".into(), -7200.0);
    let mut c = build(vec![
        clip("A/C1.mp4", "2026-05-01T10:00:00Z", 60.0, "1"),
        clip("B/D2.mp4", "2026-05-01T12:00:10Z", 30.0, "2"),
    ]);
    c.recordings[0].role = Some("main".into());

    assert!(witnesses(&c, &ClockOffsets::new()).is_empty());
    assert_eq!(witnesses(&c, &offsets).len(), 1);
}

#[test]
fn only_an_assigned_main_counts() {
    let mut c = two_cams();
    c.recordings[0].role = None;

    assert!(witnesses(&c, &ClockOffsets::new()).is_empty());
}

#[test]
fn a_main_is_no_witness_of_itself() {
    let mut c = two_cams();
    c.recordings[1].role = Some("main".into());

    assert!(witnesses(&c, &ClockOffsets::new()).is_empty());
}

#[test]
fn accepting_a_role_sets_it_and_hides_it() {
    let mut c = build(vec![file("Day1/Ton/C1.mp4")]);
    let s = all(&c).remove(0);

    accept(&mut c, &s).unwrap();

    assert_eq!(c.recordings[0].role.as_deref(), Some("sound"));
    assert!(all(&c).is_empty());
}

#[test]
fn slate_and_witness_need_the_caller() {
    let mut c = two_cams();
    let s = witnesses(&c, &ClockOffsets::new()).remove(0);

    assert!(matches!(
        accept(&mut c, &s),
        Err(MaterialError::NeedsResolve)
    ));
}

#[test]
fn accepting_for_an_unknown_recording_fails() {
    let mut c = build(vec![file("Day1/Ton/C1.mp4")]);
    let mut s = all(&c).remove(0);
    s.recording = "nope".into();

    assert!(matches!(
        accept(&mut c, &s),
        Err(MaterialError::NoRecording(_))
    ));
}

#[test]
fn a_rejected_suggestion_does_not_come_back() {
    let mut c = build(vec![file("Day1/Ton/C1.mp4")]);
    let s = all(&c).remove(0);

    reject(&mut c, &s.recording, &s.key).unwrap();
    reject(&mut c, &s.recording, &s.key).unwrap();

    assert_eq!(c.recordings[0].rejected, vec!["role:sound".to_string()]);
    assert!(all(&c).is_empty());
}

/// Without a creation time the modification time is the clip's end (the camera closes the
/// file then), so a clip that ended just before the main does not overlap it.
#[test]
fn a_modification_time_is_the_end_of_the_clip() {
    let mut early = clip("B/D1.mp4", "2026-05-01T09:59:59Z", 120.0, "2");
    early.modified = early.meta.created.take();
    let mut c = build(vec![
        clip("A/C1.mp4", "2026-05-01T10:00:00Z", 60.0, "1"),
        early,
    ]);
    c.recordings[0].role = Some("main".into());

    assert!(witnesses(&c, &ClockOffsets::new()).is_empty());
}

/// A role the user set is the answer: no folder suggests another one.
#[test]
fn a_set_role_hides_every_role_suggestion() {
    let mut c = build(vec![file("DT1/Main/C1.mp4")]);
    c.recordings[0].role = Some("sound".into());

    assert!(all(&c).iter().all(|s| !s.key.starts_with("role:")));
}
