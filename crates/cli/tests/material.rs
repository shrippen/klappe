//! `klappe-cli material` (D-68): the listing a program like Klecks reads.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use klappe_services::{Assignment, ProjectEdit, Session, TeamEdit};

/// The example's scene 12 and its shot 12.3.
const SCENE_ID: &str = "m4djbtj6";
const SHOT_ID: &str = "s12-3";
const FIGURE_ID: &str = "elisabeth";
const ACTOR: &str = "Clara Voss";

/// A folder of its own in Cargo's test folder (under the target folder, never `/tmp`).
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("klappe-cli-tests")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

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

/// The example project with Elisabeth cast and one source of invented files, its one
/// recording a main of shot 12.3, take 2: (project, card, source id, recording id).
fn prepared(root: &Path) -> (PathBuf, PathBuf, String, String) {
    let project = root.join("beispiel.klappe");
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe"),
        &project,
    );
    // The machine file lands in the scratch folder; the CLI process inherits it.
    std::env::set_var("XDG_CONFIG_HOME", root.join("config"));

    // Elisabeth is played by a person of the team.
    let mut session = Session::open(&project).unwrap();
    let person = session.add_person("Clara Voss", None).unwrap();
    session
        .edit_project(ProjectEdit::Team(TeamEdit::FixCast {
            character: FIGURE_ID.to_string(),
            person: Some(person),
        }))
        .unwrap();
    session.save(klappe_services::OnOutside::Ask).unwrap();

    // One source folder of invented files.
    let card = root.join("Karte A");
    std::fs::create_dir_all(card.join("DT1")).unwrap();
    std::fs::write(card.join("DT1/C0001.NEV"), b"raw").unwrap();
    std::fs::write(card.join("DT1/C0001.MP4"), b"proxy").unwrap();
    let materials = session.materials().unwrap();
    let source = materials.add_source("Karte A", &card).unwrap();
    materials.rescan(&source).unwrap();
    let found = materials.recordings(&source).unwrap();
    assert_eq!(found.len(), 1);
    let recording = &found[0].id;
    materials
        .set_role(&source, recording, Some("main"))
        .unwrap();
    materials
        .set_assignment(
            &source,
            recording,
            Assignment {
                scene: Some(SCENE_ID.to_string()),
                shot: Some(SHOT_ID.to_string()),
                take: Some(2),
                ..Assignment::default()
            },
        )
        .unwrap();

    (project, card, source, recording.clone())
}

/// `klappe-cli material` on `project`, its output read as YAML.
fn listing(project: &Path) -> serde_norway::Value {
    let output = Command::new(env!("CARGO_BIN_EXE_klappe-cli"))
        .args(["material", "--language", "en", "--project"])
        .arg(&project)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    println!("{text}");
    serde_norway::from_str(&text).unwrap()
}

#[test]
fn the_listing_has_sources_recordings_and_figures() {
    let root = scratch("material");
    let (project, card, source, recording) = prepared(&root);

    let yaml = listing(&project);

    assert_eq!(yaml["schema"], 1);
    assert!(yaml["generated"].as_str().unwrap().ends_with('Z'));
    assert_eq!(yaml["sources"][0]["id"], source.as_str());
    assert_eq!(yaml["sources"][0]["name"], "Karte A");
    assert_eq!(yaml["sources"][0]["path"], card.to_str().unwrap());

    let rec = &yaml["recordings"][0];
    assert_eq!(rec["id"], recording.as_str());
    assert_eq!(rec["source"], source.as_str());
    assert_eq!(rec["role"], "main");
    assert_eq!(rec["scene"]["id"], SCENE_ID);
    assert_eq!(rec["scene"]["number"], "12");
    assert_eq!(rec["shot"]["id"], SHOT_ID);
    assert_eq!(rec["shot"]["number"], "12.3");
    assert_eq!(rec["take"], 2);
    assert_eq!(rec["tasks"][0], "edit");
    assert_eq!(rec["tasks"][1], "grade");
    assert!(rec.get("witness_of").is_none());

    let files = rec["files"].as_sequence().unwrap();
    let original = files
        .iter()
        .find(|f| f["part"] == "original")
        .expect("an original");
    assert_eq!(
        original["path"],
        card.join("DT1/C0001.NEV").to_str().unwrap()
    );
    assert!(files.iter().any(|f| f["part"] == "proxy"));

    let figure = yaml["figures"]
        .as_sequence()
        .unwrap()
        .iter()
        .find(|f| f["id"] == FIGURE_ID)
        .expect("the figure");
    assert_eq!(figure["name"], "Elisabeth");
    assert_eq!(figure["actor"], ACTOR);

    let _ = std::fs::remove_dir_all(&root);
}
