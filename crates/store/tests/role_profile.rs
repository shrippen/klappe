//! The profile of a role in `figuren.toml` (K-60).
#![allow(clippy::unwrap_used)]

use std::fs;

use klappe_model::{Gender, Project, RoleProfile, RoleSize};
use klappe_store::{load_figures, save_characters};

const PLAIN: &str = "[[figur]]\nid = \"anna\"\nname = \"Anna\"\nshort = \"A\"\ncolor = \"red\"\n";

fn dir(name: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("figuren.toml"), PLAIN).unwrap();

    dir
}

/// A project with the figures of `dir`.
fn project(dir: &std::path::Path) -> Project {
    let mut project = Project::new("");
    project.characters = load_figures(dir).unwrap().0;

    project
}

#[test]
fn a_file_without_profiles_is_written_as_it_was() {
    let dir = dir("profile-none");

    save_characters(&dir, &project(&dir)).unwrap();

    assert_eq!(fs::read_to_string(dir.join("figuren.toml")).unwrap(), PLAIN);
}

#[test]
fn a_profile_is_read_back_and_empty_fields_are_left_out() {
    let dir = dir("profile-some");
    let mut saved = project(&dir);
    saved.characters[0].profile = RoleProfile {
        role_size: Some(RoleSize::Lead),
        age_from: Some(30),
        gender: Some(Gender::Female),
        description: "Zeile 1\nZeile 2".into(),
        photo: Some("fotos/0123.jpg".into()),
        ..RoleProfile::default()
    };

    save_characters(&dir, &saved).unwrap();

    let text = fs::read_to_string(dir.join("figuren.toml")).unwrap();
    assert!(text.contains("[figur.profile]"), "{text}");
    assert!(
        !text.contains("age_to") && !text.contains("summary"),
        "{text}"
    );
    assert_eq!(project(&dir).characters, saved.characters);
}

#[test]
fn ages_that_do_not_fit_are_not_loaded() {
    for ages in ["age_from = 41\nage_to = 40", "age_to = 121"] {
        let dir = dir("profile-bad");
        let text = format!("{PLAIN}\n[figur.profile]\n{ages}\n");
        fs::write(dir.join("figuren.toml"), text).unwrap();

        assert!(load_figures(&dir).is_err(), "{ages}");
    }
}

/// A photo is a file of `fotos/`; the load says which one is not.
#[test]
fn a_photo_outside_of_fotos_is_not_loaded() {
    for photo in [
        "../anna.jpg",
        "fotos/../anna.jpg",
        "/etc/anna.jpg",
        "bilder/a.jpg",
    ] {
        let dir = dir("profile-bad-photo");
        let text = format!("{PLAIN}\n[figur.profile]\nphoto = \"{photo}\"\n");
        fs::write(dir.join("figuren.toml"), text).unwrap();

        let error = load_figures(&dir).unwrap_err().to_string();

        assert!(error.contains(photo), "{error}");
    }
}
