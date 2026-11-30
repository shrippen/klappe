//! Making, copying and deleting shots (LH-70), on the example project: scene 12 with the
//! shots `s12-1` to `s12-5` (12.1 to 12.5), cameras `a` and `b`; marks at 0, 6, 9 and 14 s.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{Layer, LinkKind, Lock, PlanEdit, ServiceError, Session, ShotField, Source};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn open() -> Session {
    Session::open(&example()).unwrap()
}

/// A copy of the example to write to.
fn copy(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example(), &dir);
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        std::fs::copy(entry.path(), target).unwrap();
    }
}

fn numbers(s: &Session) -> Vec<String> {
    s.shots().into_iter().map(|r| r.number).collect()
}

fn ids(s: &Session) -> Vec<String> {
    s.shots().into_iter().map(|r| r.id).collect()
}

#[test]
fn a_new_shot_starts_at_the_playhead_and_ends_at_the_next_mark() {
    let mut s = open();
    s.set_time(6.0);

    let id = s.add_shot_named(Some("b"), "", "").unwrap();

    let row = s.shots().into_iter().find(|r| r.id == id).unwrap();
    assert_eq!((row.from_s, row.to_s), (6.0, 9.0));
    assert_eq!(row.camera, "b");
    assert_eq!(row.number, "12.6");
    assert_eq!(s.selected_shot(), Some(id.as_str()));
}

#[test]
fn a_new_shot_after_the_last_mark_gets_the_default_length() {
    let mut s = open();
    s.set_time(14.0);

    let id = s.add_shot_named(None, "", "").unwrap();

    let row = s.shots().into_iter().find(|r| r.id == id).unwrap();
    assert_eq!((row.from_s, row.to_s), (14.0, 19.0));
}

#[test]
fn a_mark_right_behind_the_playhead_does_not_end_the_shot() {
    let mut s = open();
    s.set_time(5.8);

    let id = s.add_shot_named(None, "", "").unwrap();

    let row = s.shots().into_iter().find(|r| r.id == id).unwrap();
    assert_eq!((row.from_s, row.to_s), (5.8, 9.0));
}

#[test]
fn the_camera_defaults_to_the_selected_shots_then_the_first() {
    let mut s = open();

    let first = s.add_shot_named(None, "", "").unwrap();
    let row = |s: &Session, id: &str| s.shots().into_iter().find(|r| r.id == id).unwrap();
    assert_eq!(row(&s, &first).camera, "a");

    s.select_shot("s12-3").unwrap();
    let second = s.add_shot_named(None, "", "").unwrap();
    assert_eq!(row(&s, &second).camera, "b");
}

#[test]
fn an_unknown_camera_is_refused() {
    let mut s = open();

    let result = s.add_shot_named(Some("z"), "", "");

    assert!(matches!(result, Err(ServiceError::BadValue { .. })));
    assert_eq!(s.shots().len(), 5);
    assert!(!s.can_undo());
}

#[test]
fn a_new_shot_goes_into_the_cut_by_its_start() {
    let mut s = open();
    s.set_time(7.0);

    let id = s.add_shot_named(None, "", "").unwrap();

    // 12.3 starts at 6 s, 12.4 at 9 s.
    assert_eq!(
        ids(&s),
        ["s12-1", "s12-2", "s12-3", id.as_str(), "s12-4", "s12-5"]
    );
}

#[test]
fn a_new_number_is_the_count_of_base_shots_and_skips_a_taken_one() {
    let mut s = open();
    s.delete_shot("s12-2").unwrap();

    let id = s.add_shot_named(None, "", "").unwrap();
    // Four base shots: the fifth would be 12.5, which the last shot has.
    assert_eq!(number_of(&s, &id), "12.6");

    s.edit_shot("s12-3", ShotField::Number, "12.7").unwrap();
    let id = s.add_shot_named(None, "", "").unwrap();
    assert_eq!(number_of(&s, &id), "12.8");
}

#[test]
fn a_version_is_not_counted_for_the_next_number() {
    let mut s = open();
    s.version_shot("s12-5").unwrap();

    let id = s.add_shot_named(None, "", "").unwrap();

    assert_eq!(number_of(&s, &id), "12.6");
}

fn number_of(s: &Session, id: &str) -> String {
    s.shots().into_iter().find(|r| r.id == id).unwrap().number
}

#[test]
fn ids_stay_unique_when_a_number_was_changed() {
    let mut s = open();
    // `s12-6` exists but is numbered 12.2 now: the next shot must not take its id.
    let moved = s.add_shot_named(None, "", "").unwrap();
    assert_eq!(moved, "s12-6");
    s.edit_shot(&moved, ShotField::Number, "12.2A").unwrap();
    s.edit_shot("s12-5", ShotField::Number, "99").unwrap();
    s.delete_shot("s12-4").unwrap();

    let id = s.add_shot_named(None, "", "").unwrap();

    assert_eq!(ids(&s).iter().filter(|i| **i == id).count(), 1);
    assert_ne!(id, moved);
}

#[test]
fn a_copy_has_the_fields_and_a_new_number_and_stands_behind_the_original() {
    let mut s = open();
    s.edit_shot("s12-3", ShotField::Description, "Blick zur Tür")
        .unwrap();
    s.edit_shot("s12-3", ShotField::Lens, "85").unwrap();

    let id = s.copy_shot("s12-3").unwrap();

    let rows = s.shots();
    let (original, copy) = (&rows[2], &rows[3]);
    assert_eq!(copy.id, id);
    assert_ne!(copy.id, original.id);
    assert_eq!(copy.number, "12.6");
    assert_eq!(
        (
            &copy.camera,
            &copy.description,
            copy.own_lens_mm,
            copy.from_s,
            copy.to_s
        ),
        (
            &original.camera,
            &original.description,
            original.own_lens_mm,
            original.from_s,
            original.to_s
        )
    );
    // Same camera, place and lens: one setup yields both shots.
    assert_eq!(copy.setup, original.setup);
    assert_eq!(s.selected_shot(), Some(id.as_str()));
}

#[test]
fn copying_an_unknown_shot_fails() {
    let mut s = open();

    assert!(matches!(s.copy_shot("nope"), Err(ServiceError::NoShot(_))));
    assert!(!s.can_undo());
}

#[test]
fn deleting_the_selected_shot_selects_the_next_one() {
    let mut s = open();
    s.select_shot("s12-2").unwrap();

    s.delete_shot("s12-2").unwrap();

    assert_eq!(ids(&s), ["s12-1", "s12-3", "s12-4", "s12-5"]);
    assert_eq!(s.selected_shot(), Some("s12-3"));
}

#[test]
fn deleting_the_last_shot_selects_the_one_before() {
    let mut s = open();
    s.select_shot("s12-5").unwrap();

    s.delete_shot("s12-5").unwrap();

    assert_eq!(s.selected_shot(), Some("s12-4"));
}

#[test]
fn deleting_the_only_shot_selects_none() {
    let mut s = open();
    for id in ["s12-1", "s12-2", "s12-3", "s12-4"] {
        s.delete_shot(id).unwrap();
    }
    s.select_shot("s12-5").unwrap();

    s.delete_shot("s12-5").unwrap();

    assert!(s.shots().is_empty());
    assert_eq!(s.selected_shot(), None);
}

#[test]
fn deleting_another_shot_keeps_the_selection() {
    let mut s = open();
    s.select_shot("s12-4").unwrap();

    s.delete_shot("s12-1").unwrap();

    assert_eq!(s.selected_shot(), Some("s12-4"));
}

#[test]
fn deleting_a_shot_removes_the_script_links_to_it() {
    let mut s = open();
    let chips = |s: &Session| {
        s.script_lines()
            .iter()
            .flat_map(|l| l.chips.iter())
            .filter(|c| c.kind == LinkKind::Shot)
            .count()
    };
    assert_eq!(chips(&s), 1);

    s.delete_shot("s12-2").unwrap();
    assert_eq!(chips(&s), 0);

    s.undo();
    assert_eq!(chips(&s), 1);
}

#[test]
fn deleting_an_unknown_shot_fails() {
    let mut s = open();

    assert!(matches!(
        s.delete_shot("nope"),
        Err(ServiceError::NoShot(_))
    ));
    assert!(!s.can_undo());
}

#[test]
fn every_change_is_one_undo_step_and_marks_the_project_changed() {
    let mut s = open();
    assert!(!s.is_dirty());
    let before = s.shots();

    s.add_shot_named(None, "", "").unwrap();
    assert!(s.is_dirty());
    s.undo();
    assert_eq!(s.shots(), before);

    s.copy_shot("s12-1").unwrap();
    s.undo();
    assert_eq!(s.shots(), before);

    s.delete_shot("s12-1").unwrap();
    s.undo();
    assert_eq!(s.shots(), before);
    s.redo();
    assert_eq!(s.shots().len(), 4);
}

#[test]
fn undoing_the_new_shot_drops_the_selection_on_it() {
    let mut s = open();
    s.add_shot_named(None, "", "").unwrap();
    assert!(s.selected_shot().is_some());

    s.undo();

    assert_eq!(s.selected_shot(), None);
}

#[test]
fn a_locked_camera_layer_refuses_all_three() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);

    for result in [
        s.add_shot_named(None, "", "").map(drop),
        s.copy_shot("s12-1").map(drop),
        s.delete_shot("s12-1"),
    ] {
        assert!(matches!(result, Err(ServiceError::Locked(Layer::Cameras))));
    }
    assert_eq!(s.shots().len(), 5);
    assert!(!s.can_undo());

    s.set_lock(Layer::Cameras, Lock::Unlocked);
    s.add_shot_named(None, "", "").unwrap();
}

/// What the plan draws: the shot's camera, number, lens and setup (D-66).
#[test]
fn a_locked_camera_layer_refuses_the_plan_fields_of_a_shot() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);

    for (field, value) in [
        (ShotField::Camera, "b"),
        (ShotField::Number, "12.9"),
        (ShotField::Lens, "85"),
        (ShotField::Setup, "s12-3"),
    ] {
        let result = s.edit_shot("s12-1", field, value);

        assert!(
            matches!(result, Err(ServiceError::Locked(Layer::Cameras))),
            "{field:?}"
        );
    }
    assert!(!s.can_undo());
}

/// Shot-list data stays free while the camera layer is locked (D-66).
#[test]
fn a_locked_camera_layer_leaves_the_list_fields_of_a_shot_free() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);

    for (field, value) in [
        (ShotField::ShortName, "Tür"),
        (ShotField::Size, "close-up"),
        (ShotField::Angle, "high"),
        (ShotField::Movement, "pan"),
        (ShotField::Description, "Blick zur Tür"),
        (ShotField::Props, "Schlüssel"),
        (ShotField::Gear, "Slider"),
        (ShotField::Crew, "Ton"),
        (ShotField::Note, "Nachdreh"),
        (ShotField::VfxEffect, "Funken"),
    ] {
        s.edit_shot("s12-1", field, value).unwrap();
    }
}

#[test]
fn other_locks_do_not_stop_shots() {
    let mut s = open();
    s.set_lock(Layer::Set, Lock::Locked);
    s.set_lock(Layer::Figures, Lock::Locked);

    s.add_shot_named(None, "", "").unwrap();
}

#[test]
fn a_plan_without_cameras_cannot_have_a_shot_made() {
    let mut s = open();
    // Shots keep a camera in use, so clear them first.
    for id in ids(&s) {
        s.delete_shot(&id).unwrap();
    }
    for camera in ["a", "b"] {
        s.edit_plan(PlanEdit::Remove {
            source: Source::Camera(camera.into()),
        })
        .unwrap();
    }

    assert!(matches!(
        s.add_shot_named(None, "", ""),
        Err(ServiceError::NoCamera)
    ));
}

#[test]
fn new_shots_survive_saving_and_loading() {
    let dir = copy("shots-save");
    let mut s = Session::open(&dir).unwrap();
    s.set_time(7.0);
    let added = s.add_shot_named(Some("b"), "", "").unwrap();
    let copied = s.copy_shot("s12-1").unwrap();
    s.delete_shot("s12-5").unwrap();
    s.save(klappe_services::OnOutside::Overwrite).unwrap();
    let saved = s.shots();

    let back = Session::open(&dir).unwrap();

    assert_eq!(back.shots(), saved);
    assert!(ids(&back).contains(&added));
    assert!(ids(&back).contains(&copied));
    assert!(!ids(&back).contains(&"s12-5".to_owned()));
    assert_eq!(numbers(&back).len(), 6);
}

/// D-05: a tile takes the frame of its shot's camera.
#[test]
fn shot_rows_carry_the_aspect_of_their_camera() {
    let mut s = open();
    let id = s.shots()[0].id.clone();
    let camera = s.shots()[0].camera.clone();
    s.edit_plan(PlanEdit::SetAspect {
        camera,
        aspect: 2.39,
    })
    .unwrap();

    let rows = s.shots();

    assert_eq!(rows.iter().find(|r| r.id == id).unwrap().aspect, 2.39);
}

/// A shot whose camera is gone (a hand-edited file) gets the fallback frame.
#[test]
fn a_shot_without_its_camera_gets_the_fallback_aspect() {
    let dir = copy("shots-fallback");
    let file = dir.join("szenen/m4djbtj6.json");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        text.replacen("\"camera\": \"a\"", "\"camera\": \"gone\"", 1),
    )
    .unwrap();

    let rows = Session::open(&dir).unwrap().shots();

    assert_eq!(rows[0].camera, "gone");
    assert_eq!(rows[0].aspect, 16.0 / 9.0);
}

fn setups(s: &Session) -> Vec<usize> {
    s.shots().iter().map(|r| r.setup).collect()
}

/// The example's computed setups are 1, 2, 3, 3, 2; camera B (shots 3 and 4) is setup 3
/// (LH-77).
#[test]
fn a_shot_follows_the_setup_of_another_shot_and_back() {
    let mut s = open();
    assert_eq!(setups(&s), [1, 2, 3, 3, 2]);

    // Shot 1 alone in its setup: the numbers must not shift under the choice.
    s.edit_shot("s12-1", ShotField::Setup, "s12-3").unwrap();

    let rows = s.shots();
    assert_eq!(setups(&s), [2, 1, 2, 2, 1]);
    assert_eq!(rows[0].setup_of, "s12-3");
    assert!(!rows[0].setup_lost);
    let order: Vec<String> = s
        .shots_in(klappe_services::ShotOrder::Shooting)
        .iter()
        .map(|r| r.number.clone())
        .collect();
    assert_eq!(order, ["12.2", "12.5", "12.1", "12.3", "12.4"]);

    s.edit_shot("s12-1", ShotField::Setup, "").unwrap();

    assert_eq!(setups(&s), [1, 2, 3, 3, 2]);
    assert_eq!(s.shots()[0].setup_of, "");
}

#[test]
fn a_shot_leaving_a_first_shot_still_lands_with_its_target() {
    let mut s = open();

    s.edit_shot("s12-2", ShotField::Setup, "s12-3").unwrap();

    let rows = s.shots();
    assert_eq!(rows[1].setup, rows[2].setup);
    assert_eq!(rows[1].setup, rows[3].setup);
}

#[test]
fn the_choices_describe_the_setups_without_the_selected_shot() {
    let s = open();

    let choices = s.setup_options("s12-1");
    let firsts: Vec<(usize, &str)> = choices
        .iter()
        .map(|c| (c.setup, c.first_id.as_str()))
        .collect();

    // Without shot 1 the setups are: 2 (A, 40 mm), 3 and 4 (B).
    assert_eq!(firsts, [(1, "s12-2"), (2, "s12-3")]);
}

#[test]
fn assigning_a_setup_is_one_undo_step() {
    let mut s = open();

    s.edit_shot("s12-1", ShotField::Setup, "s12-3").unwrap();
    s.undo();

    assert_eq!(setups(&s), [1, 2, 3, 3, 2]);
}

#[test]
fn a_target_must_be_another_shot_that_is_not_assigned_itself() {
    let mut s = open();
    s.edit_shot("s12-2", ShotField::Setup, "s12-3").unwrap();

    for target in ["s12-1", "nope", "s12-2"] {
        let result = s.edit_shot("s12-1", ShotField::Setup, target);
        let refused = matches!(result, Err(ServiceError::BadValue { .. }));

        // Shot 1 itself and an unknown shot are refused; shot 2 is assigned by hand: a chain.
        assert!(refused, "{target}");
    }
}

#[test]
fn a_target_that_is_gone_is_computed_and_flagged() {
    let mut s = open();
    s.edit_shot("s12-1", ShotField::Setup, "s12-3").unwrap();

    s.delete_shot("s12-3").unwrap();

    let row = &s.shots()[0];
    assert!(row.setup_lost);
    assert_eq!(row.setup_of, "s12-3");
}

#[test]
fn an_assigned_setup_survives_saving_and_loading() {
    let dir = copy("shots-setup");
    let mut s = Session::open(&dir).unwrap();
    s.edit_shot("s12-1", ShotField::Setup, "s12-3").unwrap();
    s.save(klappe_services::OnOutside::Overwrite).unwrap();

    let s = Session::open(&dir).unwrap();

    assert_eq!(setups(&s), [2, 1, 2, 2, 1]);
}

#[test]
fn versions_take_the_next_letter_and_stand_behind_the_last_version() {
    let mut s = open();

    let a = s.version_shot("s12-3").unwrap();
    let b = s.version_shot("s12-3").unwrap();

    assert_eq!(
        numbers(&s),
        ["12.1", "12.2", "12.3", "12.3A", "12.3B", "12.4", "12.5"]
    );
    assert_eq!(ids(&s)[3..5], [a.as_str(), b.as_str()]);
    assert_eq!(s.selected_shot(), Some(b.as_str()));
}

#[test]
fn a_version_of_a_version_is_a_version_of_the_base() {
    let mut s = open();
    let a = s.version_shot("s12-3").unwrap();

    s.version_shot(&a).unwrap();

    assert_eq!(numbers(&s)[2..5], ["12.3", "12.3A", "12.3B"]);
}

#[test]
fn a_version_has_the_fields_of_the_original_and_its_own_id() {
    let mut s = open();
    s.edit_shot("s12-3", ShotField::Description, "Blick zur Tür")
        .unwrap();

    let id = s.version_shot("s12-3").unwrap();

    let rows = s.shots();
    assert_ne!(id, rows[2].id);
    assert_eq!(rows[3].description, "Blick zur Tür");
    assert_eq!(rows[3].setup, rows[2].setup);
}

#[test]
fn letters_go_on_after_z() {
    let mut s = open();

    for _ in 0..27 {
        s.version_shot("s12-3").unwrap();
    }

    assert_eq!(numbers(&s)[2..4], ["12.3", "12.3A"]);
    assert_eq!(numbers(&s)[28..31], ["12.3Z", "12.3AA", "12.4"]);
}

#[test]
fn a_version_of_an_unknown_shot_fails() {
    let mut s = open();

    assert!(matches!(
        s.version_shot("nope"),
        Err(ServiceError::NoShot(_))
    ));
}

#[test]
fn renumbering_closes_gaps_and_keeps_versions_with_their_base() {
    let mut s = open();
    s.version_shot("s12-2").unwrap();
    s.version_shot("s12-4").unwrap();
    for (id, number) in [
        ("s12-2", "12.3"),
        ("s12-4", "12.7"),
        ("s12-1", "12.1"),
        ("s12-5", "12.9"),
    ] {
        s.edit_shot(id, ShotField::Number, number).unwrap();
    }
    let before_ids = ids(&s);

    s.renumber_shots().unwrap();

    assert_eq!(
        numbers(&s),
        ["12.1", "12.2", "12.2A", "12.3", "12.4", "12.4A", "12.5"]
    );
    assert_eq!(ids(&s), before_ids);
}

#[test]
fn renumbering_follows_the_cut_order() {
    let mut s = open();
    s.edit_shot("s12-1", ShotField::Number, "12.9").unwrap();

    s.renumber_shots().unwrap();

    assert_eq!(numbers(&s), ["12.1", "12.2", "12.3", "12.4", "12.5"]);
}

#[test]
fn versions_and_renumbering_are_one_undo_step_each() {
    let mut s = open();
    s.edit_shot("s12-5", ShotField::Number, "12.9").unwrap();
    let before = s.shots();

    s.version_shot("s12-1").unwrap();
    let versioned = s.shots();
    s.renumber_shots().unwrap();
    assert_eq!(
        numbers(&s),
        ["12.1", "12.1A", "12.2", "12.3", "12.4", "12.5"]
    );

    s.undo();
    assert_eq!(s.shots(), versioned);
    s.undo();
    assert_eq!(s.shots(), before);
}

#[test]
fn renumbering_nothing_new_adds_no_undo_step() {
    let mut s = open();

    s.renumber_shots().unwrap();

    assert!(!s.can_undo());
    assert!(!s.is_dirty());
}

#[test]
fn a_locked_camera_layer_refuses_versions_and_renumbering() {
    let mut s = open();
    s.set_lock(Layer::Cameras, Lock::Locked);

    for result in [s.version_shot("s12-1").map(drop), s.renumber_shots()] {
        assert!(matches!(result, Err(ServiceError::Locked(Layer::Cameras))));
    }
    assert!(!s.can_undo());
}

/// A number is free text and never read back: any base can have versions, and renumbering
/// replaces what was typed.
#[test]
fn a_typed_number_has_versions_and_is_replaced_by_renumbering() {
    let mut s = open();
    s.edit_shot("s12-3", ShotField::Number, "INSERT").unwrap();
    s.edit_shot("s12-5", ShotField::Number, "12.5ZZZ").unwrap();

    s.version_shot("s12-3").unwrap();
    s.version_shot("s12-5").unwrap();
    assert_eq!(
        numbers(&s),
        ["12.1", "12.2", "INSERT", "INSERTA", "12.4", "12.5ZZZ", "12.5ZZZA"]
    );

    s.renumber_shots().unwrap();
    assert_eq!(
        numbers(&s),
        ["12.1", "12.2", "12.3", "12.3A", "12.4", "12.5", "12.5A"]
    );
}

/// A chip's link (DB-63): a mark is named for selecting and the time goes to its arrival.
#[test]
fn showing_a_mark_link_goes_to_its_arrival() {
    let mut s = open();

    let shown = s.show_link(LinkKind::Mark, "burgvogt", 1).unwrap();

    assert_eq!(
        shown,
        Some(Source::Mark {
            character: "burgvogt".into(),
            index: 1
        })
    );
    assert_eq!(s.time_s(), 9.0);
}

/// A shot link selects the shot as the shot list does, and no mark beside it.
#[test]
fn showing_a_shot_link_selects_the_shot() {
    let mut s = open();

    let shown = s.show_link(LinkKind::Shot, "s12-2", 0).unwrap();

    assert_eq!(shown, None);
    assert_eq!(s.selected_shot(), Some("s12-2"));
}

#[test]
fn showing_a_missing_link_fails() {
    let mut s = open();

    assert!(s.show_link(LinkKind::Mark, "elisabeth", 99).is_err());
    assert!(s.show_link(LinkKind::Shot, "nope", 0).is_err());
}

#[test]
fn a_link_kind_is_parsed_from_its_word() {
    assert_eq!(LinkKind::parse("mark"), Some(LinkKind::Mark));
    assert_eq!(LinkKind::parse("shot"), Some(LinkKind::Shot));
    assert_eq!(LinkKind::parse("nonsense"), None);

    // The word a chip carries out reads back to its kind.
    for kind in [LinkKind::Mark, LinkKind::Shot] {
        let word = serde_json::to_value(kind).unwrap();
        assert_eq!(LinkKind::parse(word.as_str().unwrap()), Some(kind));
    }
}
