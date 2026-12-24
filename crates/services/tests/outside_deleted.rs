//! A file deleted outside is never taken over silently: held until the user overwrites it
//! back or reloads.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    outside_held_text, Language, OnOutside, OutsideChange, ProjectEdit, Saved, Session,
};

const SCRIPT_FILE: &str = "drehbuch.fountain";
const PROJECT_FILE: &str = "projekt.toml";
const VERSIONS_FILE: &str = "drehbuch/fassungen.toml";
const SCENE_ID: &str = "m4djbtj6";
const SCENE_FILE: &str = "szenen/m4djbtj6.json";

/// A copy of the example to write to.
fn copy(name: &str) -> PathBuf {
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

    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example, &dir);
    dir
}

/// The example with a file of every kind a save writes.
fn full(name: &str) -> PathBuf {
    let dir = copy(name);
    let extra = [
        (
            "bibliothek.toml",
            "[[objekt]]\nkind = \"kiste\"\nlabel = \"Kiste\"\nwidth_m = 1.0\ndepth_m = 1.0\n\
             shape = \"rect\"\n",
        ),
        (
            "vorlagen.toml",
            "[[vorlage]]\nid = \"eine\"\nlabel = \"Eine\"\n[[vorlage.figures]]\nslot = \"A\"\n\
             [[vorlage.figures.marks]]\nat_s = 0.0\nat = { x_m = 0.0, y_m = 0.0 }\n",
        ),
        (
            "breakdown/elemente.toml",
            "[[element]]\nid = \"e1\"\ncategory = \"prop\"\nname = \"Tintenfass\"\n",
        ),
        (
            "breakdown/looks.toml",
            "[[look]]\nid = \"l1\"\ncharacter = \"burgvogt\"\nname = \"Amt\"\n",
        ),
        ("breakdown/szenen/m4djbtj6.toml", "note = \"Kerzen\"\n"),
        (
            "personen.toml",
            "[[person]]\nid = \"p1\"\nname = \"Ines\"\n",
        ),
        (
            "kontakte.toml",
            "[[kontakt]]\nperson = \"p1\"\nphone = \"1\"\n",
        ),
        ("drehplan/aa.toml", "id = \"aa\"\nname = \"A\"\n"),
    ];
    for (file, text) in extra {
        let path = dir.join(file);
        if path.exists() {
            continue;
        }
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    // Written the way the program writes it, so what is restored can be compared.
    let mut s = Session::open(&dir).unwrap();
    s.add_plan("Plan B").unwrap();
    s.save(OnOutside::Ask).unwrap();

    dir
}

/// Every file of the project by name.
fn tree(dir: &Path) -> klappe_store::Tree {
    klappe_store::read_tree(dir).unwrap()
}

fn delete(dir: &Path, name: &str) {
    std::fs::remove_file(dir.join(name)).unwrap();
}

/// Checks, asks and overwrites: everything of `before` is there again.
fn is_held_then_written_back(dir: &Path, s: &mut Session, before: &klappe_store::Tree) {
    let left = tree(dir);
    let found = s.check().unwrap();
    assert!(found.taken.is_empty(), "{found:?}");
    assert!(
        found
            .both
            .iter()
            .any(|f| f.change == OutsideChange::Deleted),
        "{found:?}"
    );
    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Conflict);
    assert_eq!(tree(dir), left, "asking writes nothing");

    assert_eq!(s.save(OnOutside::Overwrite).unwrap(), Saved::Done);
    let after = tree(dir);
    for (name, bytes) in before.iter().filter(|(n, _)| *n != VERSIONS_FILE) {
        assert_eq!(after.get(name), Some(bytes), "{name}");
    }
    assert_eq!(s.check().unwrap(), Default::default());
}

#[test]
fn an_emptied_folder_is_held_and_written_back() {
    let dir = full("deleted-all");
    let mut s = Session::open(&dir).unwrap();
    let before = tree(&dir);
    for name in before.keys().filter(|n| *n != PROJECT_FILE) {
        delete(&dir, name);
    }
    for folder in ["szenen", "drehorte", "breakdown", "drehplan"] {
        let _ = std::fs::remove_dir_all(dir.join(folder));
    }

    is_held_then_written_back(&dir, &mut s, &before);
}

#[test]
fn a_deleted_file_of_every_kind_is_held_and_written_back() {
    let names: Vec<String> = tree(&full("deleted-names")).into_keys().collect();
    assert_eq!(names.len(), 14, "{names:?}");

    // `projekt.toml` gone is no project (`check_format`); the list of versions stays as before.
    let kinds = names
        .iter()
        .filter(|n| *n != PROJECT_FILE && *n != VERSIONS_FILE);
    for (at, name) in kinds.enumerate() {
        let dir = full(&format!("deleted-kind-{at}"));
        let mut s = Session::open(&dir).unwrap();
        let before = tree(&dir);
        delete(&dir, name);

        is_held_then_written_back(&dir, &mut s, &before);
    }
}

#[test]
fn reload_takes_a_deletion() {
    let dir = full("deleted-reload");
    let mut s = Session::open(&dir).unwrap();
    delete(&dir, SCRIPT_FILE);
    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Conflict);

    s.reload().unwrap();

    assert_eq!(s.script_text(), "");
    assert!(s.outside().is_empty());
    assert!(!s.is_dirty());
    assert!(!dir.join(SCRIPT_FILE).exists());
}

/// The window's session stays open while the command line removes the scene.
fn scene_removed_by_another(name: &str) -> (PathBuf, Session, klappe_store::Tree) {
    let dir = full(name);
    let s = Session::open(&dir).unwrap();
    let before = tree(&dir);
    let mut other = Session::open(&dir).unwrap();
    other
        .edit_project(ProjectEdit::RemoveScene {
            id: SCENE_ID.into(),
        })
        .unwrap();
    other.save(OnOutside::Ask).unwrap();
    assert!(!dir.join(SCENE_FILE).exists());

    (dir, s, before)
}

#[test]
fn a_scene_removed_elsewhere_is_written_back_whole() {
    let (dir, mut s, before) = scene_removed_by_another("deleted-scene-overwrite");

    is_held_then_written_back(&dir, &mut s, &before);

    let again = Session::open(&dir).unwrap();
    assert_eq!(again.project(), s.project());
}

#[test]
fn a_scene_removed_elsewhere_is_gone_after_a_reload() {
    let (dir, mut s, _) = scene_removed_by_another("deleted-scene-reload");
    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Conflict);
    let outside = tree(&dir);

    s.reload().unwrap();

    assert!(s.project().scenes.iter().all(|c| c.id != SCENE_ID));
    assert_eq!(tree(&dir), outside);
    assert_eq!(s.check().unwrap(), Default::default());
}

#[test]
fn a_file_both_deleted_is_no_question() {
    let dir = full("deleted-both");
    let mut s = Session::open(&dir).unwrap();
    s.edit_project(ProjectEdit::RemoveScene {
        id: SCENE_ID.into(),
    })
    .unwrap();
    delete(&dir, SCENE_FILE);

    assert!(s.check().unwrap().both.is_empty());
    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Done);
}

#[test]
fn the_question_tells_a_deletion_from_a_change() {
    let dir = full("deleted-words");
    let mut s = Session::open(&dir).unwrap();
    delete(&dir, SCRIPT_FILE);
    s.check().unwrap();
    assert_eq!(
        outside_held_text(Language::German, s.outside()),
        "Außerhalb gelöscht: Drehbuch."
    );

    let header = std::fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
    std::fs::write(dir.join(PROJECT_FILE), format!("# neu\n{header}")).unwrap();
    s.check().unwrap();
    assert_eq!(
        outside_held_text(Language::English, s.outside()),
        "Deleted outside: Screenplay. Also changed outside: Project."
    );
}
