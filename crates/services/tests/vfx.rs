//! The VFX checklist (LH-124, LH-125) on a copy of the example project: a shot's effect and
//! needs, the project's list, undo and redo of each step, saving.
#![allow(clippy::unwrap_used)]

mod session_common;

use klappe_services::{
    error_text, BreakdownEdit, Language, OnOutside, ProjectEdit, ServiceError, Session, ShotField,
    Ticked, VfxPoint,
};
use session_common::{copy, open};

fn vfx(edit: BreakdownEdit) -> ProjectEdit {
    ProjectEdit::Breakdown(edit)
}

fn first_shot(s: &Session) -> String {
    s.shots()[0].id.clone()
}

fn ids(s: &Session) -> Vec<String> {
    s.vfx_points().into_iter().map(|p| p.id).collect()
}

fn add(s: &mut Session, name: &str) {
    s.edit_project(vfx(BreakdownEdit::AddVfxPoint { name: name.into() }))
        .unwrap();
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

    let err = s
        .edit_project(vfx(BreakdownEdit::AddVfxPoint { name: "  ".into() }))
        .unwrap_err();

    assert!(matches!(err, ServiceError::BadValue { .. }));
    assert_eq!(s.project().vfx, None);
}

#[test]
fn renaming_keeps_the_id_and_the_shots() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();

    s.edit_project(vfx(BreakdownEdit::EditVfxPoint {
        id: "hdri".into(),
        name: "Himmelskugel".into(),
    }))
    .unwrap();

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

    let rename = s.edit_project(vfx(BreakdownEdit::EditVfxPoint {
        id: "x".into(),
        name: "Y".into(),
    }));
    let remove = s.edit_project(vfx(BreakdownEdit::RemoveVfxPoint { id: "x".into() }));

    assert!(matches!(rename.unwrap_err(), ServiceError::NoVfxPoint(_)));
    assert!(matches!(remove.unwrap_err(), ServiceError::NoVfxPoint(_)));
    assert_eq!(s.project().vfx, None);
}

#[test]
fn a_point_a_shot_needs_cannot_go() {
    let mut s = open();
    let shot = first_shot(&s);
    s.set_vfx_need(&shot, "hdri", Ticked::On).unwrap();

    let err = s
        .edit_project(vfx(BreakdownEdit::RemoveVfxPoint { id: "hdri".into() }))
        .unwrap_err();

    assert!(matches!(&err, ServiceError::VfxPointInUse { id, shots: 1 } if id == "hdri"));
    assert!(error_text(Language::English, &err).contains('1'));
    assert_eq!(s.project().vfx, None);
    assert_eq!(ids(&s).len(), 10);
}

#[test]
fn a_free_point_goes_and_comes_back_with_undo() {
    let mut s = open();

    s.edit_project(vfx(BreakdownEdit::RemoveVfxPoint { id: "hdri".into() }))
        .unwrap();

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

    s.edit_project(vfx(BreakdownEdit::RemoveVfxPoint { id: "hdri".into() }))
        .unwrap();

    assert_eq!(ids(&s).len(), 9);
}

#[test]
fn the_list_and_the_needs_survive_a_save() {
    let dir = copy("vfx-save");
    let mut s = Session::open(&dir).unwrap();
    let shot = first_shot(&s);
    add(&mut s, "Drohnenflug");
    s.edit_project(vfx(BreakdownEdit::RemoveVfxPoint { id: "balls".into() }))
        .unwrap();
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
