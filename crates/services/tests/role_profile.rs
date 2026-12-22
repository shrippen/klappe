//! The profile of a role (K-60): checked, one undo step, kept by a rename and by the answer
//! that gives the figure another name of the book.
#![allow(clippy::unwrap_used)]

use klappe_model::{Character, FigureColor, RoleProfile};
use klappe_services::{ProjectEdit, ServiceError, Session};

fn session(name: &str) -> Session {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut project = klappe_model::Project::new("Profil");
    project.characters = vec![Character {
        id: "anna".into(),
        name: "Anna".into(),
        short: "A".into(),
        color: FigureColor::Red,
        group: None,
        size_m: None,
        aliases: Vec::new(),
        profile: Default::default(),
    }];
    std::fs::create_dir_all(&dir).unwrap();
    klappe_store::save(&dir, &project, None).unwrap();

    Session::open(&dir).unwrap()
}

fn set(s: &mut Session, profile: RoleProfile) -> Result<(), ServiceError> {
    s.edit_project(ProjectEdit::SetRoleProfile {
        id: "anna".into(),
        profile,
    })
}

fn profile(s: &Session) -> RoleProfile {
    s.project().characters[0].profile.clone()
}

#[test]
fn a_profile_is_trimmed_and_undone_in_one_step() {
    let mut s = session("a-profile-is-trimmed-and-undone-in-one-step");

    set(
        &mut s,
        RoleProfile {
            age_from: Some(8),
            summary: " Ein Kind. ".into(),
            ..RoleProfile::default()
        },
    )
    .unwrap();

    assert_eq!(profile(&s).summary, "Ein Kind.");
    s.undo();
    assert_eq!(profile(&s), RoleProfile::default());
}

#[test]
fn ages_out_of_order_are_refused() {
    let mut s = session("ages-out-of-order-are-refused");
    let reversed = RoleProfile {
        age_from: Some(9),
        age_to: Some(8),
        ..RoleProfile::default()
    };

    assert!(set(&mut s, reversed).is_err());
    assert_eq!(profile(&s), RoleProfile::default());
}

/// A pasted sentence with line breaks must not hold the other fields back.
#[test]
fn a_sentence_becomes_one_line() {
    let mut s = session("a-sentence-becomes-one-line");

    set(
        &mut s,
        RoleProfile {
            summary: "Erste Zeile\r\n  zweite Zeile\n".into(),
            description: "Lang.\nUnd länger.".into(),
            ..RoleProfile::default()
        },
    )
    .unwrap();

    assert_eq!(profile(&s).summary, "Erste Zeile zweite Zeile");
    assert_eq!(profile(&s).description, "Lang.\nUnd länger.");
}

#[test]
fn a_rename_keeps_the_profile() {
    let mut s = session("a-rename-keeps-the-profile");
    let written = RoleProfile {
        description: "Lang.".into(),
        ..RoleProfile::default()
    };
    set(&mut s, written.clone()).unwrap();

    s.rename_figure("Anna", "Anne").unwrap();

    assert_eq!(profile(&s), written);
}

/// A JPEG frame header; enough for the store.
const JPEG: &[u8] = &[
    0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x08, 0x00, 0x08, 0x03, 0x01, 0x22, 0x00, 0x02,
    0x11, 0x01, 0x03, 0x11, 0x01, 0xFF, 0xD9,
];

#[test]
fn a_photo_is_one_step_and_a_changed_field_keeps_it() {
    let mut s = session("a-photo-is-one-step");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("a-photo-is-one-step");

    s.set_role_photo("anna", JPEG).unwrap();
    let file = profile(&s).photo.unwrap();
    set(
        &mut s,
        RoleProfile {
            summary: "Ein Kind.".into(),
            ..RoleProfile::default()
        },
    )
    .unwrap();

    assert_eq!(profile(&s).photo.as_ref(), Some(&file));
    s.undo();
    s.undo();
    assert_eq!(profile(&s).photo, None);
    assert!(dir.join(&file).exists(), "Klappe removes no photo");
}

#[test]
fn a_photo_outside_of_fotos_is_refused() {
    let mut s = session("a-photo-outside-is-refused");

    let refused = s.edit_project(ProjectEdit::SetRolePhoto {
        id: "anna".into(),
        file: Some("fotos/../../a.jpg".into()),
    });

    assert!(refused.is_err());
    assert_eq!(profile(&s).photo, None);
}
