//! The VFX checklist (LH-124, LH-125) on a copy of the example project: a shot's effect and
//! needs, the project's list, undo and redo of each step, saving.
#![allow(clippy::unwrap_used)]

mod session_common;

use klappe_services::ShotOrder;
use klappe_services::{
    error_text, Language, Layer, Lock, OnOutside, ServiceError, Session, ShotField, Ticked,
    VfxPoint,
};
use session_common::{copy, open};

fn first_shot(s: &Session) -> String {
    s.shots()[0].id.clone()
}

fn ids(s: &Session) -> Vec<String> {
    s.vfx_points().into_iter().map(|p| p.id).collect()
}

fn add(s: &mut Session, name: &str) {
    s.add_vfx_point(name).unwrap();
}

fn row(s: &Session, id: &str) -> (String, Vec<String>, Vec<String>) {
    let row = s.shots().into_iter().find(|r| r.id == id).unwrap();

    (row.vfx_effect, row.vfx_needs, row.vfx_done)
}

#[test]
fn a_project_without_changes_has_the_standard_list_and_writes_nothing() {
    let s = open();

    assert_eq!(s.project().vfx, None);
    assert_eq!(ids(&s).len(), 10);
    assert_eq!(ids(&s)[0], "clean-plate");
    assert_eq!(ids(&s)[9], "rig-removal");
    assert_eq!(row(&s, &first_shot(&s)), (String::new(), vec![], vec![]));
}

#[test]
fn the_standard_names_follow_the_language() {
    let s = open();
    let points = s.vfx_points();
    let name = |language, id: &str| {
        let point = points.iter().find(|p| p.id == id).unwrap();
        klappe_services::vfx_name(language, point)
    };

    assert_eq!(name(Language::German, "clean-plate"), "Clean Plate");
    assert_eq!(name(Language::German, "balls"), "Grau- und Chromkugel");
    assert_eq!(name(Language::English, "balls"), "Grey and chrome ball");
    for point in &points {
        for language in [Language::German, Language::English] {
            let text = klappe_services::vfx_name(language, point);
            assert!(!text.starts_with("vfx."), "{text}");
        }
    }
}

#[test]
fn the_effect_is_a_shot_field_and_one_undo_step() {
    let mut s = open();
    let shot = first_shot(&s);

    s.edit_shot(&shot, ShotField::VfxEffect, "Drache").unwrap();

    assert_eq!(row(&s, &shot).0, "Drache");
    assert_eq!(s.undo_step(), Some("EditShot"));

    s.undo();
    assert_eq!(row(&s, &shot).0, "");
    s.redo();
    assert_eq!(row(&s, &shot).0, "Drache");
}

#[test]
fn a_point_is_needed_and_done_and_both_undo() {
    let mut s = open();
    let shot = first_shot(&s);

    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "hdri", Ticked::On).unwrap();

    assert_eq!(
        row(&s, &shot),
        (String::new(), vec!["hdri".into()], vec!["hdri".into()])
    );
    assert_eq!(s.undo_step(), Some("SetVfxDone"));

    s.undo();
    assert_eq!(row(&s, &shot).2, Vec::<String>::new());
    assert_eq!(s.undo_step(), Some("SetVfxNeed"));
    s.undo();
    assert_eq!(row(&s, &shot).1, Vec::<String>::new());

    s.redo();
    s.redo();
    assert_eq!(row(&s, &shot).2, vec!["hdri".to_owned()]);
}

#[test]
fn only_a_needed_point_can_be_done() {
    let mut s = open();
    let shot = first_shot(&s);

    let err = s.set_vfx_done(&shot, "hdri", Ticked::On).unwrap_err();

    assert!(matches!(err, ServiceError::VfxNotNeeded(id) if id == "hdri"));
    assert_eq!(row(&s, &shot).2, Vec::<String>::new());
}

/// Not needed any more: done goes with it, so a later need starts open.
#[test]
fn a_point_no_longer_needed_is_no_longer_done() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "hdri", Ticked::On).unwrap();

    s.set_vfx_need(&shot, "hdri", Ticked::Off).unwrap();

    assert_eq!(row(&s, &shot), (String::new(), vec![], vec![]));

    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    assert_eq!(row(&s, &shot).2, Vec::<String>::new());

    s.undo();
    s.undo();
    assert_eq!(row(&s, &shot).2, vec!["hdri".to_owned()]);
}

#[test]
fn done_can_be_ticked_off_again() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "screen", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "screen", Ticked::On).unwrap();

    s.set_vfx_done(&shot, "screen", Ticked::Off).unwrap();

    assert_eq!(row(&s, &shot).1, vec!["screen".to_owned()]);
    assert_eq!(row(&s, &shot).2, Vec::<String>::new());
}

#[test]
fn a_tick_that_changes_nothing_makes_no_step() {
    let mut s = open();
    let shot = first_shot(&s);

    s.set_vfx_need(&shot, "hdri", Ticked::Off).unwrap();

    assert_eq!(s.undo_step(), None);
}

#[test]
fn an_unknown_point_or_shot_is_refused() {
    let mut s = open();
    let shot = first_shot(&s);

    assert!(matches!(
        s.set_vfx_need(&shot, "nope", Ticked::On).unwrap_err(),
        ServiceError::NoVfxPoint(id) if id == "nope"
    ));
    assert!(matches!(
        s.set_vfx_need("nope", "hdri", Ticked::On).unwrap_err(),
        ServiceError::NoShot(_)
    ));
}

#[test]
fn adding_a_point_makes_the_standard_list_the_projects_own() {
    let mut s = open();

    add(&mut s, "Drohnenflug");

    let own = s.project().vfx.clone().unwrap();
    assert_eq!(own.len(), 11);
    assert_eq!(
        own[0],
        VfxPoint {
            id: "clean-plate".into(),
            name: None
        }
    );
    assert_eq!(
        own[10],
        VfxPoint {
            id: "drohnenflug".into(),
            name: Some("Drohnenflug".into())
        }
    );
    assert_eq!(s.undo_step(), Some("AddVfxPoint"));

    s.undo();
    assert_eq!(s.project().vfx, None);
    s.redo();
    assert_eq!(ids(&s).len(), 11);
}

#[test]
fn a_new_point_gets_an_id_no_point_has() {
    let mut s = open();

    add(&mut s, "HDRI");
    add(&mut s, "HDRI");

    let ids = ids(&s);
    assert_eq!(ids[10], "hdri-2");
    assert_eq!(ids[11], "hdri-3");
}

#[test]
fn a_point_needs_a_name() {
    let mut s = open();

    let err = s.add_vfx_point("  ").unwrap_err();

    assert!(matches!(err, ServiceError::BadValue { .. }));
    assert_eq!(s.project().vfx, None);
}

#[test]
fn renaming_keeps_the_id_and_the_shots() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();

    s.rename_vfx_point("hdri", "Himmelskugel").unwrap();

    let point = s.vfx_points().into_iter().find(|p| p.id == "hdri").unwrap();
    assert_eq!(point.name.as_deref(), Some("Himmelskugel"));
    assert_eq!(
        klappe_services::vfx_name(Language::German, &point),
        "Himmelskugel"
    );
    assert_eq!(row(&s, &shot).1, vec!["hdri".to_owned()]);
    assert_eq!(s.undo_step(), Some("EditVfxPoint"));

    s.undo();
    assert_eq!(s.project().vfx, None);
    s.redo();
    assert_eq!(s.project().vfx.as_ref().unwrap().len(), 10);
}

#[test]
fn an_unknown_point_cannot_be_renamed_or_removed() {
    let mut s = open();

    let rename = s.rename_vfx_point("x", "Y");
    let remove = s.remove_vfx_point("x");

    assert!(matches!(rename.unwrap_err(), ServiceError::NoVfxPoint(_)));
    assert!(matches!(remove.unwrap_err(), ServiceError::NoVfxPoint(_)));
    assert_eq!(s.project().vfx, None);
}

#[test]
fn a_point_a_shot_needs_cannot_go() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();

    let err = s.remove_vfx_point("hdri").unwrap_err();

    assert!(matches!(&err, ServiceError::VfxPointInUse { id, shots: 1 } if id == "hdri"));
    assert!(error_text(Language::English, &err).contains('1'));
    assert_eq!(s.project().vfx, None);
    assert_eq!(ids(&s).len(), 10);
}

#[test]
fn a_free_point_goes_and_comes_back_with_undo() {
    let mut s = open();

    s.remove_vfx_point("hdri").unwrap();

    assert_eq!(ids(&s).len(), 9);
    assert!(!ids(&s).contains(&"hdri".to_owned()));
    assert_eq!(s.undo_step(), Some("RemoveVfxPoint"));

    s.undo();
    assert_eq!(s.project().vfx, None);
    s.redo();
    assert_eq!(ids(&s).len(), 9);
}

/// Needed again after the need was taken back: the point may go once no shot needs it.
#[test]
fn a_point_goes_when_the_need_is_taken_back() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    s.set_vfx_need(&shot, "hdri", Ticked::Off).unwrap();

    s.remove_vfx_point("hdri").unwrap();

    assert_eq!(ids(&s).len(), 9);
}

#[test]
fn the_list_and_the_needs_survive_a_save() {
    let dir = copy("vfx-save");
    let mut s = Session::open(&dir).unwrap();
    let shot = first_shot(&s);
    add(&mut s, "Drohnenflug");
    s.remove_vfx_point("balls").unwrap();
    s.set_vfx_need(&shot, "drohnenflug", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "drohnenflug", Ticked::On).unwrap();
    s.edit_shot(&shot, ShotField::VfxEffect, "Drache").unwrap();
    s.save(OnOutside::Overwrite).unwrap();

    let again = Session::open(&dir).unwrap();

    assert_eq!(again.project().vfx, s.project().vfx);
    assert_eq!(
        row(&again, &shot),
        (
            "Drache".into(),
            vec!["drohnenflug".into()],
            vec!["drohnenflug".into()]
        )
    );
}

#[test]
fn a_session_that_never_touched_vfx_saves_no_vfx() {
    let dir = copy("vfx-untouched");
    let mut s = Session::open(&dir).unwrap();
    let shot = first_shot(&s);
    s.edit_shot(&shot, ShotField::Note, "x").unwrap();
    s.save(OnOutside::Overwrite).unwrap();

    let header = std::fs::read_to_string(dir.join("projekt.toml")).unwrap();

    assert!(!header.contains("vfx"), "{header}");
}

/// A git merge: one branch removed `hdri` from the list, the other made a shot need it.
fn merged_without_hdri(name: &str) -> (std::path::PathBuf, String) {
    let dir = copy(name);
    let mut s = Session::open(&dir).unwrap();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "screen", Ticked::On).unwrap();
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "hdri", Ticked::On).unwrap();
    s.save(OnOutside::Overwrite).unwrap();

    let header = dir.join("projekt.toml");
    let mut text = std::fs::read_to_string(&header).unwrap();
    text.push_str("\n[[vfx]]\nid = \"screen\"\n\n[[vfx]]\nid = \"clean-plate\"\n");
    std::fs::write(&header, text).unwrap();

    (dir, shot)
}

#[test]
fn a_need_the_list_lacks_loads_and_has_no_effect() {
    let (dir, shot) = merged_without_hdri("vfx-dangling");

    let s = Session::open(&dir).unwrap();

    assert_eq!(
        row(&s, &shot),
        (String::new(), vec!["screen".into()], vec![])
    );
}

/// A done point the shot does not need has no effect either.
#[test]
fn a_done_without_a_need_has_no_effect() {
    let dir = copy("vfx-done-alone");
    let mut s = Session::open(&dir).unwrap();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "screen", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "screen", Ticked::On).unwrap();
    s.save(OnOutside::Overwrite).unwrap();
    let scene = std::fs::read_dir(dir.join("szenen"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| std::fs::read_to_string(p).unwrap().contains("\"done\""))
        .unwrap();
    let text = std::fs::read_to_string(&scene).unwrap();
    std::fs::write(&scene, text.replace("\"needs\"", "\"gone\"")).unwrap();

    let again = Session::open(&dir);

    // `needs` is unknown to the reader now, so the done point stands alone.
    let again = again.unwrap();
    assert_eq!(row(&again, &shot).1, Vec::<String>::new());
    assert_eq!(row(&again, &shot).2, Vec::<String>::new());
}

/// Rule: what loads stays in the file until the shot's VFX is edited; then an edit of the
/// shot's needs keeps what it does not touch.
#[test]
fn a_need_the_list_lacks_stays_in_the_file_until_taken_back() {
    let (dir, shot) = merged_without_hdri("vfx-dangling-kept");
    let mut s = Session::open(&dir).unwrap();
    s.save(OnOutside::Overwrite).unwrap();

    assert!(s.project().scenes[0].plans[0].shots[0]
        .vfx
        .needs
        .contains(&"hdri".to_owned()));

    s.set_vfx_need(&shot, "hdri", Ticked::Off).unwrap();

    let vfx = &s.project().scenes[0].plans[0].shots[0].vfx;
    assert_eq!(vfx.needs, vec!["screen".to_owned()]);
    assert!(vfx.done.is_empty());
    assert_eq!(s.undo_step(), Some("SetVfxNeed"));
}

#[test]
fn a_need_the_list_lacks_cannot_be_set_again() {
    let (dir, shot) = merged_without_hdri("vfx-dangling-on");
    let mut s = Session::open(&dir).unwrap();

    let err = s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap_err();

    assert!(matches!(err, ServiceError::NoVfxPoint(id) if id == "hdri"));
}

/// The list may lose a point another shot's dangling id names: no block, no count.
#[test]
fn a_dangling_need_does_not_block_removing_other_points() {
    let (dir, _) = merged_without_hdri("vfx-dangling-remove");
    let mut s = Session::open(&dir).unwrap();

    s.remove_vfx_point("clean-plate").unwrap();

    assert_eq!(ids(&s), vec!["screen".to_owned()]);
}

#[test]
fn done_names_an_unknown_shot_or_point_not_a_missing_need() {
    let mut s = open();
    let shot = first_shot(&s);

    assert!(matches!(
        s.set_vfx_done("nope", "hdri", Ticked::On).unwrap_err(),
        ServiceError::NoShot(_)
    ));
    assert!(matches!(
        s.set_vfx_done(&shot, "nope", Ticked::On).unwrap_err(),
        ServiceError::NoVfxPoint(_)
    ));
}

#[test]
fn the_effect_field_has_its_own_name() {
    assert_eq!(
        ShotField::from_name("vfx_effect"),
        Some(ShotField::VfxEffect)
    );
    assert_eq!(klappe_services::Field::Effect.name(), "effect");
}

#[test]
fn adding_a_point_returns_its_id() {
    let mut s = open();

    assert_eq!(s.add_vfx_point("Drohnenflug").unwrap(), "drohnenflug");
}

/// A done the file holds without a need stays without effect when the point is needed again:
/// nobody ticked it.
#[test]
fn needing_a_point_again_does_not_bring_back_a_stale_done() {
    let dir = copy("vfx-stale-done");
    let mut s = Session::open(&dir).unwrap();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "screen", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "screen", Ticked::On).unwrap();
    s.save(OnOutside::Overwrite).unwrap();
    let scene = std::fs::read_dir(dir.join("szenen"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| std::fs::read_to_string(p).unwrap().contains("\"done\""))
        .unwrap();
    let text = std::fs::read_to_string(&scene).unwrap();
    std::fs::write(&scene, text.replace("\"needs\"", "\"gone\"")).unwrap();
    let mut again = Session::open(&dir).unwrap();

    again.set_vfx_need(&shot, "screen", Ticked::On).unwrap();

    assert_eq!(row(&again, &shot).1, ["screen".to_owned()]);
    assert_eq!(row(&again, &shot).2, Vec::<String>::new());
}

/// LH-126: the PDF has the VFX sheet after the shot list, with the project's own names for
/// the points and the standard names in the language of the texts.
#[test]
fn the_pdf_prints_the_sheet_with_the_projects_names() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    s.set_vfx_need(&shot, "clean-plate", Ticked::On).unwrap();
    s.rename_vfx_point("hdri", "Himmelskugel").unwrap();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-vfx.pdf");
    let print = |language: Language| {
        s.export_pdf(
            &path,
            klappe_services::Paper::A4,
            language.print_texts(),
            ShotOrder::Cut,
        )
        .unwrap();

        String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned()
    };

    let german = print(Language::German);
    let english = print(Language::English);

    assert!(german.contains("VFX-Checkliste"));
    assert!(german.contains("(Himmelskugel)"), "the project's own name");
    assert!(german.contains("(Clean Plate)"), "a standard name");
    assert!(english.contains("VFX checklist"));
    assert!(english.contains("(Himmelskugel)"));
    assert!(english.contains("(Clean plate)"));
}

/// A project folder whose first shot holds a done point it does not need, as a file edited
/// elsewhere can: `needs` is renamed in the file, so only `done` is read.
fn stale_done(name: &str) -> (Session, String) {
    let dir = copy(name);
    let mut s = Session::open(&dir).unwrap();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "screen", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "screen", Ticked::On).unwrap();
    s.save(OnOutside::Overwrite).unwrap();
    let scene = std::fs::read_dir(dir.join("szenen"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| std::fs::read_to_string(p).unwrap().contains("\"done\""))
        .unwrap();
    let text = std::fs::read_to_string(&scene).unwrap();
    std::fs::write(&scene, text.replace("\"needs\"", "\"gone\"")).unwrap();

    (Session::open(&dir).unwrap(), shot)
}

/// "Off" on a point the shot does not need still clears the stale done the file holds, and
/// that is the undo step `SetVfxNeed`, not "nothing happened".
#[test]
fn taking_back_a_point_not_needed_clears_a_stale_done() {
    let (mut s, shot) = stale_done("vfx-stale-off");

    s.set_vfx_need(&shot, "screen", Ticked::Off).unwrap();

    // `ShotRow` hides a done without a need; the stored shot is what must be clean.
    let stored = s
        .project()
        .scenes
        .iter()
        .flat_map(|sc| &sc.plans)
        .flat_map(|p| &p.shots)
        .find(|sh| sh.id == shot)
        .unwrap();
    assert!(stored.vfx.done.is_empty(), "{:?}", stored.vfx.done);
    assert_eq!(s.undo_step(), Some("SetVfxNeed"));
}

/// LH-82: the CSV has the VFX columns, with the project's own point names.
#[test]
fn the_csv_has_the_vfx_columns_with_the_projects_names() {
    let mut s = open();
    let shot = first_shot(&s);
    s.edit_shot(&shot, ShotField::VfxEffect, "Drache").unwrap();
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();
    s.set_vfx_need(&shot, "clean-plate", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "clean-plate", Ticked::On).unwrap();
    s.rename_vfx_point("hdri", "Himmelskugel").unwrap();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("session-vfx.csv");

    s.export_csv(&path, &Language::German.print_texts(), ShotOrder::Cut)
        .unwrap();

    let csv = std::fs::read_to_string(&path).unwrap();
    let head = csv.lines().next().unwrap();
    assert!(head.ends_with(",VFX,Clean Plate,Himmelskugel"), "{head}");
    assert!(csv
        .lines()
        .nth(1)
        .unwrap()
        .ends_with(",Drache,Erledigt,Offen"));
}

/// Needs and ticks are shot-list data: the locked camera layer does not stop them (D-66).
#[test]
fn a_locked_camera_layer_still_allows_vfx_needs_and_ticks() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_lock(Layer::Cameras, Lock::Locked);

    s.set_vfx_need(&shot, "clean-plate", Ticked::On).unwrap();
    s.set_vfx_done(&shot, "clean-plate", Ticked::On).unwrap();

    assert_eq!(
        row(&s, &shot),
        (
            String::new(),
            vec!["clean-plate".into()],
            vec!["clean-plate".into()]
        )
    );
}
