//! Which files a project has: a change from outside to any of them shows in `read_tree`; and
//! the texts a broken small file is refused with.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_store::{
    kind_of, load, load_places, read_move_logs, read_offload_runs, read_sort_settings,
    read_source_paths, read_tree, FileKind, StoreError,
};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/beispiel.klappe"
);

/// One file of every name a project reads, with its kind.
const FILES: [(&str, FileKind); 15] = [
    ("projekt.toml", FileKind::Project),
    ("figuren.toml", FileKind::Figures),
    ("bibliothek.toml", FileKind::Library),
    ("vorlagen.toml", FileKind::Templates),
    ("szenen.toml", FileKind::Register),
    ("drehbuch.fountain", FileKind::Script),
    ("breakdown/elemente.toml", FileKind::Breakdown),
    ("breakdown/looks.toml", FileKind::Breakdown),
    ("personen.toml", FileKind::Team),
    ("kontakte.toml", FileKind::Contacts),
    ("drehorte/saal.toml", FileKind::Location),
    ("szenen/abcd.json", FileKind::Scene),
    ("breakdown/szenen/abcd.toml", FileKind::Breakdown),
    ("drehplan/abcd.toml", FileKind::Schedule),
    ("drehbuch/fassungen.toml", FileKind::Versions),
];

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    dir
}

#[test]
fn a_change_from_outside_shows_in_every_file() {
    let dir = folder("files-changed");
    for (name, _) in FILES {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "before").unwrap();
    }
    let mut seen = read_tree(&dir).unwrap();
    assert_eq!(seen.len(), FILES.len());

    for (name, kind) in FILES {
        fs::write(dir.join(name), "after").unwrap();

        let now = read_tree(&dir).unwrap();

        assert_eq!(now.get(name), Some(&b"after".to_vec()), "{name}");
        assert_ne!(now, seen, "{name}");
        assert_eq!(kind_of(name), Some(kind), "{name}");
        seen = now;
    }
}

/// The example with one file more.
fn example_with(name: &str, file: &str, text: &str) -> Option<String> {
    let dir = folder(name);
    for part in ["drehorte", "szenen"] {
        fs::create_dir_all(dir.join(part)).unwrap();
        for entry in fs::read_dir(Path::new(EXAMPLE).join(part)).unwrap() {
            let entry = entry.unwrap();
            fs::copy(entry.path(), dir.join(part).join(entry.file_name())).unwrap();
        }
    }
    for entry in fs::read_dir(EXAMPLE).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            fs::copy(entry.path(), dir.join(entry.file_name())).unwrap();
        }
    }
    let path = dir.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();

    // The places are read apart from the project.
    match file {
        "orte.toml" => load_places(&dir).err().map(|e| e.to_string()),
        _ => load(&dir).err().map(|e| e.to_string()),
    }
}

#[test]
fn an_id_twice_or_missing_names_itself() {
    let element =
        |id: &str| format!("[[element]]\nid = \"{id}\"\ncategory = \"prop\"\nname = \"N\"\n");
    let look = |id: &str| format!("[[look]]\nid = \"{id}\"\ncharacter = \"c\"\nname = \"N\"\n");
    let person = |id: &str| format!("[[person]]\nid = \"{id}\"\nname = \"N\"\n");
    let cast = |id: &str| format!("[[besetzung]]\ncharacter = \"{id}\"\n");
    let place = |id: &str, name: &str| format!("[[ort]]\nid = \"{id}\"\nname = \"{name}\"\n");
    let cases = [
        (
            "breakdown/elemente.toml",
            element("x") + &element("x"),
            "x: the id is used twice",
        ),
        (
            "breakdown/elemente.toml",
            element(" "),
            "an element has no id",
        ),
        (
            "breakdown/looks.toml",
            look("x") + &look("x"),
            "x: the id is used twice",
        ),
        ("breakdown/looks.toml", look(" "), "a look has no id"),
        (
            "personen.toml",
            person("x") + &person("x"),
            "x: the id is used twice",
        ),
        ("personen.toml", person(" "), "an entry has no id"),
        (
            "personen.toml",
            cast("x") + &cast("x"),
            "x: the id is used twice",
        ),
        (
            "orte.toml",
            place("x", "A") + &place("x", "B"),
            "x: the id is used twice",
        ),
        ("orte.toml", place(" ", "A"), "a place has no id"),
    ];

    for (number, (file, text, reason)) in cases.into_iter().enumerate() {
        let error = example_with(&format!("files-ids-{number}"), file, &text);
        let error = error.unwrap_or_default();

        assert!(
            error.contains(file) && error.ends_with(reason),
            "{number} {file}: {error}"
        );
    }
}

/// A schema this program does not read yet.
const NEWER: u32 = 2;

fn put(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, text).unwrap();

    path
}

fn is_newer<T: std::fmt::Debug>(read: Result<T, StoreError>) -> bool {
    matches!(
        read,
        Err(StoreError::NewerFormat {
            found: NEWER,
            supported: 1,
            ..
        })
    )
}

#[test]
fn a_newer_material_file_is_refused() {
    let dir = folder("files-newer");
    let log = format!(
        "schema: {NEWER}\nsource: s\ndevice: d\nat: 2027-01-01T00:00:00Z\nstate: done\nmoves: []\n"
    );
    put(&dir, "material/einsortiert/s-1.yaml", &log);
    let settings = format!("schema: {NEWER}\ntemplate: x\nproxy_folder: false\n");
    put(&dir, "material/einsortiert/vorlage.yaml", &settings);
    let report = format!("schema: {NEWER}\nruns: []\n");
    put(&dir, "unterwegs/abzug/d.yaml", &report);
    put(&dir, "config/geraet", "d\n");

    assert!(is_newer(read_move_logs(&dir, "s")));
    assert!(is_newer(read_sort_settings(&dir)));
    assert!(is_newer(read_offload_runs(
        &dir,
        &dir.join("config/quellen.yaml")
    )));
}

#[test]
fn a_broken_material_file_names_itself() {
    let dir = folder("files-broken");
    let file = dir.join("quellen.yaml");
    assert!(read_source_paths(&file).unwrap().is_empty());

    put(&dir, "quellen.yaml", "[");
    let error = read_source_paths(&file).unwrap_err();

    assert!(
        matches!(&error, StoreError::Parse { path, .. } if *path == file),
        "{error}"
    );
}
