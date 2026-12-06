//! The material management (D-68, stage 1b): sources, rescan, suggestions, on invented files
//! beside a copy of the example project (scene 12 with the shots 12.1 to 12.5).
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use klappe_services::{
    missing_tool_text, reason_text, role_name, task_name, Assignment, CatalogueFault, Language,
    MaterialProblem, MaterialView, Materials, ProbeTool, Proposal, RecordingRow, ServiceError,
    Session,
};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
            continue;
        }
        fs::copy(entry.path(), target).unwrap();
    }
}

/// A project copy, an empty source folder and a machine file, all in Cargo's test folder.
struct Fixture {
    root: PathBuf,
    session: Session,
}

impl Fixture {
    fn new(name: &str) -> Self {
        // Cargo's folder for test files: under the target folder, never /tmp, on every system.
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("klappe-material-tests")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        copy_dir(&example(), &root.join("project.klappe"));
        fs::create_dir_all(root.join("card")).unwrap();
        let session = Session::open(&root.join("project.klappe")).unwrap();

        Fixture { root, session }
    }

    fn card(&self) -> PathBuf {
        self.root.join("card")
    }

    fn put(&self, path: &str) {
        let file = self.card().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, b"invented").unwrap();
    }

    /// The same mtime for a file, so two clips count as shot at the same time.
    fn stamp(&self, path: &str, seconds: u64) {
        let at = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
        let file = fs::File::options()
            .write(true)
            .open(self.card().join(path))
            .unwrap();
        file.set_modified(at).unwrap();
    }

    /// The material of the project, with the machine file `quellen<n>.yaml`.
    fn materials(&self, machine: u32) -> Materials {
        let file = self.root.join(format!("quellen{machine}.yaml"));

        Materials::new(self.session.dir(), &file, self.session.project())
    }

    /// A source of the card, scanned.
    fn scanned(&self) -> (Materials, String) {
        let materials = self.materials(1);
        let id = materials.add_source("Karte A", &self.card()).unwrap();
        materials.rescan(&id).unwrap();

        (materials, id)
    }
}

fn find<'a>(rows: &'a [RecordingRow], path: &str) -> &'a RecordingRow {
    rows.iter()
        .find(|r| r.files.iter().any(|f| f.path == path))
        .unwrap()
}

fn key_starting<'a>(row: &'a RecordingRow, start: &str) -> &'a str {
    row.suggestions
        .iter()
        .find(|s| s.key.starts_with(start))
        .map(|s| s.key.as_str())
        .unwrap()
}

#[test]
fn a_new_source_lists_with_its_folder_and_no_recordings() {
    let f = Fixture::new("add");
    let materials = f.materials(1);

    let id = materials.add_source("Karte A", &f.card()).unwrap();

    let rows = materials.sources().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, id);
    assert_eq!(rows[0].name, "Karte A");
    assert_eq!(rows[0].path.as_deref(), Some(f.card().as_path()));
    assert_eq!(rows[0].recordings, 0);
    assert!(f.session.dir().join(format!("material/{id}.yaml")).exists());
}

#[test]
fn a_rescan_groups_original_and_sidecar_and_suggests_by_folder() {
    let f = Fixture::new("group");
    f.put("DT1/Main/C0001.MP4");
    f.put("DT1/Main/C0001.NEV");
    f.put("DT1/Main/C0002.MP4");
    f.put(".hidden/C0009.MP4");
    let (materials, id) = f.scanned();

    let rows = materials.recordings(&id).unwrap();

    assert_eq!(rows.len(), 2);
    assert_eq!(find(&rows, "DT1/Main/C0001.MP4").files.len(), 2);
    let source = &materials.sources().unwrap()[0];
    assert_eq!((source.recordings, source.missing), (2, 0));
    assert_eq!(source.suggestions, 2);
    assert_eq!(key_starting(&rows[0], "role"), "role:main");
}

#[test]
fn an_accepted_role_sticks_and_a_rejected_suggestion_does_not_come_back() {
    let f = Fixture::new("accept");
    f.put("DT1/Main/C0001.MP4");
    f.put("DT2/Drohne/D0001.MP4");
    let (materials, id) = f.scanned();
    let rows = materials.recordings(&id).unwrap();
    let main = find(&rows, "DT1/Main/C0001.MP4");
    let drone = find(&rows, "DT2/Drohne/D0001.MP4");

    materials.accept(&id, &main.id, "role:main").unwrap();
    materials.reject(&id, &drone.id, "role:drone").unwrap();
    materials.rescan(&id).unwrap();

    let rows = materials.recordings(&id).unwrap();
    let main = find(&rows, "DT1/Main/C0001.MP4");
    let drone = find(&rows, "DT2/Drohne/D0001.MP4");
    assert_eq!(main.role.as_deref(), Some("main"));
    assert!(main.suggestions.is_empty());
    assert_eq!(drone.role, None);
    // The clips were written at about the same time, so a witness suggestion may remain.
    assert!(drone.suggestions.iter().all(|s| s.key != "role:drone"));
}

#[test]
fn a_deleted_file_is_missing_until_the_user_forgets_it() {
    let f = Fixture::new("missing");
    f.put("DT1/Main/C0001.MP4");
    f.put("DT1/Main/C0001.NEV");
    let (materials, id) = f.scanned();

    fs::remove_file(f.card().join("DT1/Main/C0001.NEV")).unwrap();
    materials.rescan(&id).unwrap();

    let rows = materials.recordings(&id).unwrap();
    let files = &rows[0].files;
    assert_eq!(files.iter().filter(|f| f.missing).count(), 1);
    assert_eq!(materials.sources().unwrap()[0].missing, 1);
    assert!(matches!(
        materials.forget_file(&id, "DT1/Main/C0001.MP4"),
        Err(ServiceError::Material(MaterialProblem::NotMissing(_)))
    ));

    materials.forget_file(&id, "DT1/Main/C0001.NEV").unwrap();

    let rows = materials.recordings(&id).unwrap();
    assert_eq!(rows[0].files.len(), 1);
    assert_eq!(materials.sources().unwrap()[0].missing, 0);
}

#[test]
fn a_slate_is_resolved_to_the_scene_and_shot_ids() {
    let f = Fixture::new("slate");
    f.put("Ton/012-003_001.WAV");
    let (materials, id) = f.scanned();
    let rows = materials.recordings(&id).unwrap();
    let sound = &rows[0];
    let key = key_starting(sound, "slate").to_string();
    assert_eq!(key, "slate:12-3-1");

    materials.accept(&id, &sound.id, &key).unwrap();

    let scene = f.session.scene_by_number("12").unwrap();
    let rows = materials.recordings(&id).unwrap();
    let assigned = &rows[0].assigned;
    assert_eq!(assigned.scene.as_deref(), Some(scene.id.as_str()));
    assert_eq!(assigned.shot.as_deref(), Some("s12-3"));
    assert_eq!(assigned.take, Some(1));
    assert!(rows[0]
        .suggestions
        .iter()
        .all(|s| !s.key.starts_with("slate")));
}

#[test]
fn a_slate_the_project_lacks_stays_a_suggestion() {
    let f = Fixture::new("slate-gone");
    f.put("Ton/099-001_001.WAV");
    let (materials, id) = f.scanned();
    let rows = materials.recordings(&id).unwrap();
    let key = key_starting(&rows[0], "slate").to_string();

    let result = materials.accept(&id, &rows[0].id, &key);

    assert!(matches!(
        result,
        Err(ServiceError::Material(MaterialProblem::SlateNotFound { ref scene, ref shot })) if scene == "99" && shot == "1"
    ));
    let rows = materials.recordings(&id).unwrap();
    assert_eq!(rows[0].assigned, Assignment::default());
    assert_eq!(key_starting(&rows[0], "slate"), key);
}

#[test]
fn a_clip_at_the_time_of_a_main_clip_can_witness_it() {
    let f = Fixture::new("witness");
    f.put("DT1/Main/C0001.MP4");
    f.put("DT2/Cam2/W0001.MP4");
    f.stamp("DT1/Main/C0001.MP4", 1_800_000_000);
    f.stamp("DT2/Cam2/W0001.MP4", 1_800_000_000);
    let (materials, id) = f.scanned();
    let rows = materials.recordings(&id).unwrap();
    let main = find(&rows, "DT1/Main/C0001.MP4").id.clone();
    materials.accept(&id, &main, "role:main").unwrap();

    let rows = materials.recordings(&id).unwrap();
    let other = find(&rows, "DT2/Cam2/W0001.MP4");
    let key = key_starting(other, "witness").to_string();
    assert_eq!(key, format!("witness:{main}"));
    assert!(matches!(
        other.suggestions[0].proposal,
        Proposal::WitnessOf(_)
    ));
    materials.accept(&id, &other.id, &key).unwrap();

    let rows = materials.recordings(&id).unwrap();
    let other = find(&rows, "DT2/Cam2/W0001.MP4");
    assert_eq!(other.witness_of.as_deref(), Some(main.as_str()));
}

#[test]
fn role_and_assignment_are_checked() {
    let f = Fixture::new("checks");
    f.put("DT1/Main/C0001.MP4");
    let (materials, id) = f.scanned();
    let recording = materials.recordings(&id).unwrap()[0].id.clone();

    assert!(matches!(
        materials.set_role(&id, &recording, Some("nonsense")),
        Err(ServiceError::Material(MaterialProblem::NoRole(_)))
    ));
    materials.set_role(&id, &recording, Some("sound")).unwrap();
    let bad = Assignment {
        scene: Some("nope".into()),
        ..Assignment::default()
    };
    assert!(matches!(
        materials.set_assignment(&id, &recording, bad),
        Err(ServiceError::NoScene(_))
    ));
    let scene = f.session.scene_by_number("12").unwrap().id.clone();
    let good = Assignment {
        scene: Some(scene),
        shot: Some("s12-2".into()),
        take: Some(4),
        ..Assignment::default()
    };
    materials
        .set_assignment(&id, &recording, good.clone())
        .unwrap();

    let row = &materials.recordings(&id).unwrap()[0];
    assert_eq!(row.role.as_deref(), Some("sound"));
    assert_eq!(row.assigned, good);
    assert!(matches!(
        materials.rescan("nope"),
        Err(ServiceError::Material(MaterialProblem::NoSource(_)))
    ));
}

#[test]
fn a_source_of_another_machine_is_listed_without_a_path() {
    let f = Fixture::new("other-machine");
    f.put("DT1/Main/C0001.MP4");
    let (_, id) = f.scanned();

    let elsewhere = f.materials(2);

    let rows = elsewhere.sources().unwrap();
    assert_eq!(rows[0].path, None);
    assert_eq!(rows[0].id, id);
    assert!(matches!(
        elsewhere.rescan(&id),
        Err(ServiceError::Material(MaterialProblem::SourceNotHere(_)))
    ));
}

#[test]
fn every_role_task_and_reason_has_words_in_both_languages() {
    let f = Fixture::new("texts");
    let roles = f.materials(1).roles();

    for language in [Language::German, Language::English] {
        for role in &roles.roles {
            assert!(!role_name(language, role).starts_with("material."));
        }
        for task in &roles.tasks {
            assert!(!task_name(language, task).starts_with("material."));
        }
        let reason = klappe_services::Reason::FolderName("Main".into());
        assert!(reason_text(language, &reason).contains("Main"));
        for tool in [ProbeTool::Exiftool, ProbeTool::Ffprobe] {
            let text = missing_tool_text(language, tool);
            assert!(text.contains(tool.program()), "{text}");
            assert!(
                !text.contains('{') && !text.starts_with("material."),
                "{text}"
            );
        }
    }
    assert_eq!(
        role_name(Language::German, &roles.roles[0]),
        "Hauptshot".to_string()
    );
}

/// A shot names its scene: a shot without the scene it belongs to is refused.
#[test]
fn a_shot_needs_its_scene() {
    let f = Fixture::new("shot-scene");
    f.put("DT1/Main/C0001.MP4");
    let (materials, id) = f.scanned();
    let recording = materials.recordings(&id).unwrap()[0].id.clone();

    let lone = Assignment {
        shot: Some("s12-2".into()),
        ..Assignment::default()
    };
    assert!(matches!(
        materials.set_assignment(&id, &recording, lone),
        Err(ServiceError::NoShot(_))
    ));
}

/// The ids of a filter of the view by its key.
fn ids_of<'a>(view: &'a MaterialView, key: &str) -> &'a [String] {
    &view.filters.iter().find(|f| f.key == key).unwrap().ids
}

#[test]
fn the_view_of_no_source_is_empty() {
    let f = Fixture::new("view-empty");

    let view = f.materials(1).view(Language::English, "").unwrap();

    assert_eq!(view.current, "");
    assert!(view.sources.is_empty() && view.recordings.is_empty());
    assert_eq!(view.filters[0].key, "all");
    assert_eq!(view.filters[0].count, 0);
    assert!(view.roles.iter().any(|r| r.id == "reject"));
    assert!(view
        .scenes
        .iter()
        .any(|s| s.number == "12" && s.shots.len() == 5));
}

#[test]
fn the_view_words_rows_and_sorts_them_into_filters() {
    let f = Fixture::new("view-rows");
    f.put("DT1/Main/C0001.MP4");
    f.put("DT1/Main/C0001.NEV");
    f.put("DT2/Drohne/D0001.MP4");
    f.put("Ton/012-003_001.WAV");
    let (materials, id) = f.scanned();
    let rows = materials.recordings(&id).unwrap();
    let main = find(&rows, "DT1/Main/C0001.MP4").id.clone();
    let drone = find(&rows, "DT2/Drohne/D0001.MP4").id.clone();
    let sound = find(&rows, "Ton/012-003_001.WAV");
    let slate = key_starting(sound, "slate").to_string();
    let sound = sound.id.clone();
    materials.accept(&id, &main, "role:main").unwrap();
    materials.accept(&id, &sound, &slate).unwrap();
    materials.set_role(&id, &drone, Some("reject")).unwrap();

    let view = materials.view(Language::English, &id).unwrap();

    assert_eq!(view.current, id);
    let by_id = |recording: &str| view.recordings.iter().find(|r| r.id == recording).unwrap();
    let card = by_id(&main);
    assert_eq!(card.role_name, "Main shot");
    // An N-RAW file is the original, the MP4 beside it its proxy.
    assert_eq!((card.name.as_str(), card.file_count), ("C0001.NEV", 2));
    let proxy = card.files.iter().find(|f| f.name == "C0001.MP4").unwrap();
    assert_eq!(proxy.part, "Proxy");
    assert!(!card.missing && card.suggestions.is_empty());
    let card = by_id(&sound);
    assert_eq!(
        (
            card.scene_number.as_str(),
            card.shot_number.as_str(),
            card.take
        ),
        ("12", "12.3", Some(1))
    );
    assert_eq!(ids_of(&view, "reject"), [drone]);
    assert_eq!(ids_of(&view, "unassigned"), [main]);
    let scene = f.session.scene_by_number("12").unwrap();
    assert_eq!(ids_of(&view, &format!("scene:{}", scene.id)), [sound]);
    let scenes = view.filters.iter().filter(|f| f.key.starts_with("scene:"));
    assert_eq!(scenes.count(), 1);
}

#[test]
fn a_suggestion_is_worded_with_its_reason_in_both_languages() {
    let f = Fixture::new("view-suggestion");
    f.put("DT1/Main/C0001.MP4");
    let (materials, id) = f.scanned();

    let english = materials.view(Language::English, &id).unwrap();
    let german = materials.view(Language::German, &id).unwrap();

    let card = &english.recordings[0];
    assert_eq!(card.suggestions[0].key, "role:main");
    assert_eq!(card.suggestions[0].text, "Role: Main shot");
    assert!(card.suggestions[0].reason.contains("Main"));
    assert_eq!(german.recordings[0].suggestions[0].text, "Rolle: Hauptshot");
    assert_eq!(
        ids_of(&english, "suggestions"),
        std::slice::from_ref(&card.id)
    );
    assert_eq!(english.filters.last().unwrap().label, "Suggestions");
    assert_eq!(german.filters.last().unwrap().label, "Vorschläge");
    assert_eq!(english.sources[0].counts, "Recordings: 1 · Suggestions: 1");
}

#[test]
fn a_missing_file_marks_its_recording_and_a_source_elsewhere_has_no_path() {
    let f = Fixture::new("view-missing");
    f.put("DT1/Main/C0001.MP4");
    f.put("DT1/Main/C0001.NEV");
    let (materials, id) = f.scanned();
    fs::remove_file(f.card().join("DT1/Main/C0001.NEV")).unwrap();
    materials.rescan(&id).unwrap();

    let view = materials.view(Language::English, &id).unwrap();
    let elsewhere = f.materials(2).view(Language::English, &id).unwrap();

    assert!(view.recordings[0].missing);
    assert!(view.recordings[0].files.iter().any(|file| file.missing));
    assert!(view.sources[0].counts.contains("Missing: 1"));
    assert_eq!(elsewhere.sources[0].path, None);
    assert_eq!(elsewhere.recordings.len(), 1);
}

#[test]
fn an_unknown_source_shows_the_first() {
    let f = Fixture::new("view-first");
    let (materials, id) = f.scanned();

    let view = materials.view(Language::English, "nonesuch").unwrap();

    assert_eq!(view.current, id);
}

/// A catalogue that cannot be read (broken, or from a newer Klappe through Git) is listed as
/// such; the other sources stay usable.
#[test]
fn an_unreadable_catalogue_does_not_hide_the_others() {
    let f = Fixture::new("unreadable");
    let materials = f.materials(1);
    let id = materials.add_source("Karte A", &f.card()).unwrap();
    fs::write(
        f.session.dir().join("material/zukunft.yaml"),
        "schema: 99\nsource: {id: zukunft, name: Neu}\n",
    )
    .unwrap();

    let rows = materials.sources().unwrap();
    assert_eq!(rows.len(), 2);
    let good = rows.iter().find(|r| r.id == id).unwrap();
    assert_eq!(good.unreadable, None);
    let bad = rows.iter().find(|r| r.id == "zukunft").unwrap();
    assert_eq!(bad.unreadable, Some(CatalogueFault::Newer));

    fs::write(f.session.dir().join("material/kaputt.yaml"), "schema: [").unwrap();
    let rows = materials.sources().unwrap();
    let broken = rows.iter().find(|r| r.id == "kaputt").unwrap();
    assert_eq!(broken.unreadable, Some(CatalogueFault::Broken));
}

/// The listing for other programs keeps the readable sources when a catalogue is broken or
/// from a newer Klappe: those come as sources with their fault and no recordings.
#[test]
fn the_listing_survives_an_unreadable_catalogue() {
    let f = Fixture::new("listing-unreadable");
    f.put("DT1/Main/C0001.MP4");
    let (materials, id) = f.scanned();
    let dir = f.session.dir().join("material");
    fs::write(dir.join("kaputt.yaml"), "schema: [").unwrap();
    fs::write(
        dir.join("zukunft.yaml"),
        "schema: 99\nsource: {id: zukunft, name: Neu}\n",
    )
    .unwrap();

    let text = materials.listing_yaml().unwrap();

    assert!(text.contains(&format!("id: {id}")), "{text}");
    assert!(text.contains("unreadable: broken"), "{text}");
    assert!(text.contains("unreadable: newer"), "{text}");
    assert!(!text.contains("null"), "{text}");
}
