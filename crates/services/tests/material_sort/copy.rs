//! Sorting onto another drive (D-80, 6): a proven copy becomes the source, the old folder is
//! never touched.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use klappe_services::{
    list_warning, CopyCount, CopyReport, CopyRequest, CopyWatch, MissReason, RecordingRow,
};

use super::*;

mod waits;

/// Every file below `root` with its content and time, hidden ones too.
type Snapshot = BTreeMap<String, (Vec<u8>, SystemTime)>;

fn snapshot(root: &Path) -> Snapshot {
    let tree = klappe_store::read_source_tree(root).unwrap();

    tree.files
        .into_iter()
        .map(|f| {
            let bytes = fs::read(root.join(&f.path)).unwrap();
            (f.path, (bytes, f.modified.unwrap()))
        })
        .collect()
}

fn card(fixture: &Fixture) -> PathBuf {
    fixture.root.join("card")
}

fn target(fixture: &Fixture) -> PathBuf {
    let target = fixture.root.join("disk");
    fs::create_dir_all(&target).unwrap();

    target
}

fn request(fixture: &Fixture, target: &Path) -> CopyRequest {
    CopyRequest {
        source: fixture.source.clone(),
        options: by_role(),
        shown: fixture.preview(&by_role()).plan,
        target: target.to_path_buf(),
    }
}

fn copy_watched(
    fixture: &Fixture,
    target: &Path,
    cancel: &AtomicBool,
    on_count: &mut dyn FnMut(CopyCount),
) -> Result<CopyReport, ServiceError> {
    let watch = CopyWatch {
        cancel,
        on_count,
        on_file: &mut |_, _| {},
    };

    fixture
        .materials
        .copy_source(Language::German, &request(fixture, target), watch)
}

fn copy(fixture: &Fixture, target: &Path) -> Result<CopyReport, ServiceError> {
    copy_watched(fixture, target, &AtomicBool::new(false), &mut |_| {})
}

/// The folder `quellen.yaml` has for the source.
fn folder(fixture: &Fixture) -> PathBuf {
    let paths = klappe_store::read_source_paths(&fixture.root.join("config/quellen.yaml")).unwrap();

    paths[&fixture.source].clone()
}

fn catalogue_file(fixture: &Fixture) -> PathBuf {
    fixture
        .root
        .join(format!("project.klappe/material/{}.yaml", fixture.source))
}

fn recordings(fixture: &Fixture) -> Vec<RecordingRow> {
    fixture.materials.recordings(&fixture.source).unwrap()
}

fn paths(fixture: &Fixture) -> Vec<String> {
    let mut paths: Vec<String> = recordings(fixture)
        .iter()
        .flat_map(|r| r.files.iter().map(|f| f.path.clone()))
        .collect();
    paths.sort();

    paths
}

/// The reasons of a failed copy, by path.
fn misses(result: Result<CopyReport, ServiceError>) -> Vec<(String, MissReason)> {
    let misses = match result {
        Err(ServiceError::Material(MaterialProblem::CopyFailed(misses))) => Some(misses),
        _ => None,
    };

    let misses = misses.unwrap().into_iter();
    misses.map(|m| (m.path, m.reason)).collect()
}

/// Nothing of the material changed: same folder, same catalogue, no log of a copy.
fn assert_unchanged(fixture: &Fixture, catalogue: &str) {
    assert_eq!(folder(fixture), card(fixture));
    assert_eq!(
        fs::read_to_string(catalogue_file(fixture)).unwrap(),
        catalogue
    );
    assert!(logs(fixture).is_empty());
}

fn logs(fixture: &Fixture) -> Vec<klappe_store::CopyLog> {
    klappe_store::read_copy_logs(&fixture.root.join("project.klappe"), &fixture.source).unwrap()
}

fn parts(target: &Path) -> usize {
    klappe_store::read_source_tree(target)
        .unwrap()
        .files
        .iter()
        .filter(|f| f.path.ends_with(".teil"))
        .count()
}

const SORTED: [&str; 4] = [
    "A001/C0002.NEV",
    "Hauptshot/C0001.NEV",
    "Hauptshot/Proxy/C0001.MP4",
    "Ton/T001.WAV",
];

#[test]
fn the_proven_copy_becomes_the_source_and_goes_back() {
    let fixture = Fixture::new("copy");
    let notes = card(&fixture).join(".hidden/notes.txt");
    fs::create_dir_all(notes.parent().unwrap()).unwrap();
    fs::write(&notes, "keep me").unwrap();
    let before = snapshot(&card(&fixture));
    let rows = recordings(&fixture);
    let old_paths = paths(&fixture);
    let disk = target(&fixture);

    let report = copy(&fixture, &disk).unwrap();

    assert_eq!(report.files, before.len());
    assert_eq!(snapshot(&card(&fixture)), before);
    assert_eq!(folder(&fixture), disk);
    assert_eq!(paths(&fixture), SORTED);
    let copied = snapshot(&disk);
    assert_eq!(copied["Hauptshot/C0001.NEV"], before[CLIP]);
    assert_eq!(copied[".hidden/notes.txt"], before[".hidden/notes.txt"]);
    assert_eq!(copied.len(), before.len());
    let ids = |rows: &[RecordingRow]| {
        rows.iter()
            .map(|r| (r.id.clone(), r.role.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&recordings(&fixture)), ids(&rows));
    // Reading the new folder finds the same material.
    fixture.materials.rescan(&fixture.source).unwrap();
    assert_eq!(paths(&fixture), SORTED);

    assert_eq!(fixture.undo().unwrap(), before.len());

    assert_eq!(fixture.materials.take_copy_left(), Some(disk.clone()));
    assert_eq!(folder(&fixture), card(&fixture));
    assert_eq!(paths(&fixture), old_paths);
    assert_eq!(snapshot(&card(&fixture)), before);
    assert_eq!(snapshot(&disk), copied);
    assert!(logs(&fixture).is_empty());
}

/// A copy that reads back otherwise is found, removed, and nothing changes.
#[test]
fn a_falsified_copy_changes_nothing() {
    let fixture = Fixture::new("copy-falsified");
    let before = snapshot(&card(&fixture));
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);

    // Changes the part file of the sound between writing and reading it back.
    let failed = copy_watched(&fixture, &disk, &AtomicBool::new(false), &mut |_| {
        for entry in fs::read_dir(disk.join("Ton")).into_iter().flatten() {
            let part = entry.unwrap().path();
            if part.extension().is_some_and(|e| e == "teil") {
                fs::write(part, "falsified!!!").unwrap();
            }
        }
    });

    assert_eq!(misses(failed), [(SOUND.to_string(), MissReason::Differs)]);
    assert!(!disk.join("Ton/T001.WAV").exists());
    assert_eq!(parts(&disk), 0);
    assert_eq!(snapshot(&card(&fixture)), before);
    assert_unchanged(&fixture, &catalogue);
}

#[test]
fn a_cancelled_copy_goes_on_later() {
    let fixture = Fixture::new("copy-cancel");
    let before = snapshot(&card(&fixture));
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);
    let cancel = AtomicBool::new(false);

    let stopped = copy_watched(&fixture, &disk, &cancel, &mut |count| {
        cancel.store(count.files >= 2, Ordering::Relaxed);
    });

    assert!(matches!(
        stopped,
        Err(ServiceError::Material(MaterialProblem::CopyCancelled))
    ));
    assert_eq!(snapshot(&disk).len(), 2);
    assert_eq!(snapshot(&card(&fixture)), before);
    assert_unchanged(&fixture, &catalogue);
    // A part file a crash left is written anew.
    fs::write(disk.join(".klappe-left.teil"), "half").unwrap();

    assert_eq!(copy(&fixture, &disk).unwrap().files, before.len());

    assert_eq!(folder(&fixture), disk);
    assert_eq!(snapshot(&card(&fixture)), before);
}

#[test]
fn another_file_at_the_target_stays() {
    let fixture = Fixture::new("copy-foreign");
    let before = snapshot(&card(&fixture));
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);
    fs::create_dir_all(disk.join("Ton")).unwrap();
    fs::write(disk.join("Ton/T001.WAV"), "another").unwrap();

    let failed = copy(&fixture, &disk);

    assert_eq!(misses(failed), [(SOUND.to_string(), MissReason::Taken)]);
    assert_eq!(
        fs::read_to_string(disk.join("Ton/T001.WAV")).unwrap(),
        "another"
    );
    assert_eq!(snapshot(&card(&fixture)), before);
    assert_unchanged(&fixture, &catalogue);
}

/// A link in the target does not lead a copy into the source.
#[cfg(unix)]
#[test]
fn no_link_in_the_target_is_written_through() {
    let fixture = Fixture::new("copy-link");
    let before = snapshot(&card(&fixture));
    let disk = target(&fixture);
    std::os::unix::fs::symlink(card(&fixture).join("W01"), disk.join("Ton")).unwrap();

    let failed = copy(&fixture, &disk);

    assert_eq!(misses(failed), [(SOUND.to_string(), MissReason::Taken)]);
    assert_eq!(snapshot(&card(&fixture)), before);
}

#[test]
fn target_and_source_do_not_lie_in_each_other() {
    let fixture = Fixture::new("copy-inside");
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let inside = card(&fixture).join("A001");
    let other = fixture.root.join("other");
    fs::create_dir_all(other.join("deep")).unwrap();
    fixture.materials.add_source("Karte B", &other).unwrap();
    let cases = [
        (inside.clone(), "TargetInSource"),
        (card(&fixture), "TargetInSource"),
        (fixture.root.clone(), "TargetInSource"),
        (other.join("deep"), "TargetIsSource"),
        (fixture.root.join("nowhere"), "TargetNoFolder"),
    ];
    #[cfg(unix)]
    let cases = {
        let link = fixture.root.join("link");
        std::os::unix::fs::symlink(inside, &link).unwrap();
        cases.into_iter().chain([(link, "TargetInSource")])
    };

    for (at, why) in cases {
        let problem = match copy(&fixture, &at) {
            Err(ServiceError::Material(problem)) => Some(problem),
            _ => None,
        };
        let problem = problem.unwrap();
        assert!(format!("{problem:?}").starts_with(why), "{problem:?}");
        assert_unchanged(&fixture, &catalogue);
    }
}

/// The files of a source are all there and stay as they were, or nothing changes.
#[test]
fn a_source_that_lacks_or_changes_a_file_is_not_left() {
    let fixture = Fixture::new("copy-changes");
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);

    let failed = copy_watched(&fixture, &disk, &AtomicBool::new(false), &mut |count| {
        if count.files == 2 {
            fs::write(card(&fixture).join("A001/late.txt"), "late").unwrap();
        }
    });
    assert_eq!(
        misses(failed),
        [("A001/late.txt".to_string(), MissReason::Changed)]
    );
    assert_unchanged(&fixture, &catalogue);

    let shown = request(&fixture, &disk);
    fs::remove_file(card(&fixture).join(LOOSE)).unwrap();
    let watch = CopyWatch {
        cancel: &AtomicBool::new(false),
        on_count: &mut |_| {},
        on_file: &mut |_, _| {},
    };
    let failed = fixture
        .materials
        .copy_source(Language::German, &shown, watch);
    assert_eq!(misses(failed), [(LOOSE.to_string(), MissReason::Gone)]);
    assert_unchanged(&fixture, &catalogue);
}

/// A later sorting in the new folder is undone first, then the copy.
#[test]
fn undo_goes_back_over_a_copy() {
    let fixture = Fixture::new("copy-then-sort");
    let before = snapshot(&card(&fixture));
    let old_paths = paths(&fixture);
    let disk = target(&fixture);
    copy(&fixture, &disk).unwrap();
    let again = SortOptions {
        template: "Neu/{rolle}/{datei}".into(),
        proxies: ProxyPlace::Subfolder,
    };
    fixture.sort(&again).unwrap();

    fixture.undo().unwrap();
    assert_eq!(paths(&fixture), SORTED);
    assert_eq!(folder(&fixture), disk);

    fixture.undo().unwrap();
    assert_eq!(paths(&fixture), old_paths);
    assert_eq!(snapshot(&card(&fixture)), before);
}

#[test]
fn an_old_folder_that_lacks_a_file_is_no_way_back() {
    let fixture = Fixture::new("copy-old-gone");
    let disk = target(&fixture);
    copy(&fixture, &disk).unwrap();
    fs::remove_file(card(&fixture).join(SOUND)).unwrap();

    let refused = fixture.undo();

    assert!(matches!(
        refused,
        Err(ServiceError::Material(MaterialProblem::OldFolderGone(_)))
    ));
    assert_eq!(folder(&fixture), disk);
    assert_eq!(paths(&fixture), SORTED);
}

/// What the two writes of a change of folder had done when the program was cut off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Written {
    Log,
    Folder,
    Catalogue,
}

const STEPS: [Written; 3] = [Written::Log, Written::Folder, Written::Catalogue];

/// Puts `quellen.yaml` and the catalogue as they are once `step` is done, from how they were
/// before and after the whole change.
fn cut_off(fixture: &Fixture, step: Written, before: &(String, String)) {
    let sources = fixture.root.join("config/quellen.yaml");
    if step == Written::Log {
        fs::write(sources, &before.0).unwrap();
    }
    if step != Written::Catalogue {
        fs::write(catalogue_file(fixture), &before.1).unwrap();
    }
}

fn state(fixture: &Fixture) -> (String, String) {
    (
        fs::read_to_string(fixture.root.join("config/quellen.yaml")).unwrap(),
        fs::read_to_string(catalogue_file(fixture)).unwrap(),
    )
}

#[test]
fn a_copy_cut_off_after_each_write_is_ended() {
    for step in STEPS {
        let fixture = Fixture::new(&format!("copy-crash-{step:?}"));
        offload_list(&fixture);
        let source = snapshot(&card(&fixture));
        let disk = target(&fixture);
        let before = state(&fixture);
        copy(&fixture, &disk).unwrap();
        let mut log = logs(&fixture).remove(0);
        log.state = klappe_store::CopyState::Switching;
        klappe_store::write_copy_log(&fixture.root.join("project.klappe"), &log).unwrap();
        cut_off(&fixture, step, &before);

        fixture.materials.rescan(&fixture.source).unwrap();

        assert_eq!(folder(&fixture), disk, "{step:?}");
        assert_eq!(paths(&fixture), SORTED, "{step:?}");
        assert_eq!(logs(&fixture)[0].state, klappe_store::CopyState::Done);
        assert_eq!(snapshot(&card(&fixture)), source);
        assert_eq!(generations(&disk), 2, "{step:?}");
    }
}

#[test]
fn an_undo_cut_off_after_each_write_is_ended() {
    for step in STEPS {
        let fixture = Fixture::new(&format!("copy-undo-crash-{step:?}"));
        let source = snapshot(&card(&fixture));
        let old_paths = paths(&fixture);
        let disk = target(&fixture);
        copy(&fixture, &disk).unwrap();
        let before = state(&fixture);
        let mut log = logs(&fixture).remove(0);
        fixture.undo().unwrap();
        log.state = klappe_store::CopyState::Undoing;
        klappe_store::write_copy_log(&fixture.root.join("project.klappe"), &log).unwrap();
        cut_off(&fixture, step, &before);

        fixture.materials.rescan(&fixture.source).unwrap();

        assert_eq!(folder(&fixture), card(&fixture), "{step:?}");
        assert_eq!(paths(&fixture), old_paths, "{step:?}");
        assert!(logs(&fixture).is_empty());
        assert_eq!(snapshot(&card(&fixture)), source);
    }
}

/// The list of an offload, for the clip and the sound.
fn offload_list(fixture: &Fixture) {
    let card = card(fixture);
    let entries: Vec<klappe_mhl::Entry> = [CLIP, SOUND]
        .iter()
        .map(|path| klappe_mhl::Entry {
            path: path.to_string(),
            hash: klappe_mhl::hash_on_disk(&card.join(path)).unwrap(),
            previous: None,
        })
        .collect();
    let author = klappe_mhl::Author {
        tool: "klappe-abzug",
        process: klappe_mhl::Process::Transfer,
    };
    let at = "2026-12-17T09:00:00Z".parse().unwrap();
    klappe_mhl::write_generation(&card, &entries, author, at).unwrap();
}

fn generations(root: &Path) -> usize {
    fs::read_dir(root.join("ascmhl"))
        .unwrap()
        .filter(|e| {
            let path = e.as_ref().unwrap().path();
            path.extension().is_some_and(|e| e == "mhl")
        })
        .count()
}

#[test]
fn the_checksum_list_goes_along() {
    let fixture = Fixture::new("copy-list");
    offload_list(&fixture);
    let before = snapshot(&card(&fixture));
    let disk = target(&fixture);

    copy(&fixture, &disk).unwrap();

    let report = fixture.materials.take_list_report();
    assert!(report.continued && report.changed.is_empty(), "{report:?}");
    assert_eq!((generations(&card(&fixture)), generations(&disk)), (1, 2));
    let hashes = klappe_mhl::listed_hashes(&disk).unwrap();
    assert!(hashes.contains_key("Hauptshot/C0001.NEV"), "{hashes:?}");
    assert_eq!(snapshot(&card(&fixture)), before);
}

/// The list's checksum counts too: a file changed since the offload is not taken along unseen.
#[test]
fn a_file_that_differs_from_the_list_stops_the_copy() {
    let fixture = Fixture::new("copy-unlisted");
    offload_list(&fixture);
    fs::write(card(&fixture).join(SOUND), "changed late").unwrap();
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();

    let failed = copy(&fixture, &target(&fixture));

    assert_eq!(misses(failed), [(SOUND.to_string(), MissReason::Unlisted)]);
    assert_unchanged(&fixture, &catalogue);
}

#[test]
fn the_preview_of_a_copy_says_size_and_target() {
    let fixture = Fixture::new("copy-preview");
    let disk = target(&fixture);
    let preview = |at: &Path| {
        fixture
            .materials
            .copy_preview(Language::German, &fixture.source, Some(by_role()), at)
            .unwrap()
    };

    let shown = preview(&disk);
    assert_eq!((shown.files, shown.refusal.as_str()), (4, ""));
    assert!(
        shown.summary.contains("4 Datei(en), 54 B zu kopieren"),
        "{}",
        shown.summary
    );
    // Only Linux tells the free space (`free_bytes`).
    let says_free = shown.summary.contains("frei am Ziel");
    assert_eq!(says_free, cfg!(target_os = "linux"), "{}", shown.summary);

    assert!(
        !shown.notice.contains("liegt schon etwas"),
        "{}",
        shown.notice
    );
    fs::write(disk.join("old.txt"), "left here").unwrap();
    let notice = preview(&disk).notice;
    assert!(notice.contains("mit eingelesen"), "{notice}");

    assert_eq!(
        preview(&card(&fixture)).refusal,
        "Ziel und Quelle dürfen nicht ineinander liegen."
    );
}

/// Another card in the old folder's place has the names, not the files.
#[test]
fn another_card_with_the_same_names_is_no_way_back() {
    let fixture = Fixture::new("copy-other-card");
    let disk = target(&fixture);
    copy(&fixture, &disk).unwrap();
    for name in snapshot(&card(&fixture)).keys() {
        fs::write(card(&fixture).join(name), "another card's footage").unwrap();
    }
    let kept = state(&fixture);

    let refused = fixture.undo();

    assert!(
        matches!(
            refused,
            Err(ServiceError::Material(MaterialProblem::OldFolderGone(_)))
        ),
        "{refused:?}"
    );
    assert_eq!(state(&fixture), kept);
    assert_eq!(logs(&fixture)[0].state, klappe_store::CopyState::Done);
}

fn gone(result: &Result<CopyReport, ServiceError>) -> bool {
    matches!(
        result,
        Err(ServiceError::Material(MaterialProblem::TargetGone))
    )
}

#[test]
fn a_proven_file_that_vanishes_stops_the_change() {
    let fixture = Fixture::new("copy-vanishes");
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);

    let failed = copy_watched(&fixture, &disk, &AtomicBool::new(false), &mut |count| {
        if count.files == 3 {
            let _ = fs::remove_file(disk.join("Hauptshot/C0001.NEV"));
        }
    });

    assert_eq!(misses(failed), [(CLIP.to_string(), MissReason::Lost)]);
    assert_unchanged(&fixture, &catalogue);
}

/// A drive taken away is not made anew as a folder.
#[test]
fn a_target_that_goes_away_ends_the_run() {
    let fixture = Fixture::new("copy-target-away");
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);
    let away = fixture.root.join("away");

    let failed = copy_watched(&fixture, &disk, &AtomicBool::new(false), &mut |count| {
        if count.files == 2 && disk.exists() && !away.exists() {
            fs::rename(&disk, &away).unwrap();
        }
    });

    assert!(gone(&failed), "{failed:?}");
    assert!(!disk.exists());
    assert_unchanged(&fixture, &catalogue);
}

/// Another folder at the target's path, with the same files, is not the one copied to. Other
/// systems tell a folder by its files only (`folder_id`).
#[cfg(unix)]
#[test]
fn another_folder_at_the_target_stops_the_change() {
    let fixture = Fixture::new("copy-target-swapped");
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);
    let away = fixture.root.join("away");

    let failed = copy_watched(&fixture, &disk, &AtomicBool::new(false), &mut |count| {
        if count.files == 4 && !away.exists() {
            fs::rename(&disk, &away).unwrap();
            copy_dir(&away, &disk);
        }
    });

    assert!(gone(&failed), "{failed:?}");
    assert_unchanged(&fixture, &catalogue);
}

/// A copy made, its log set back to `switching`, the writes undone up to `step`.
fn cut_off_copy(fixture: &Fixture, disk: &Path, step: Written) {
    let before = state(fixture);
    copy(fixture, disk).unwrap();
    let mut log = logs(fixture).remove(0);
    log.state = klappe_store::CopyState::Switching;
    klappe_store::write_copy_log(&fixture.root.join("project.klappe"), &log).unwrap();
    cut_off(fixture, step, &before);
}

#[test]
fn a_cut_off_change_without_all_its_files_goes_back() {
    for step in STEPS {
        let fixture = Fixture::new(&format!("copy-lost-{step:?}"));
        let old_paths = paths(&fixture);
        let disk = target(&fixture);
        cut_off_copy(&fixture, &disk, step);
        fs::remove_file(disk.join("Ton/T001.WAV")).unwrap();

        fixture.materials.rescan(&fixture.source).unwrap();

        assert_eq!(folder(&fixture), card(&fixture), "{step:?}");
        assert_eq!(paths(&fixture), old_paths, "{step:?}");
        assert!(logs(&fixture).is_empty(), "{step:?}");
        let report = fixture.materials.take_list_report();
        assert_eq!(report.taken_back, Some(disk), "{step:?}");
        assert!(list_warning(Language::German, &report).contains("unvollständig"));
    }
}

#[test]
fn a_cut_off_change_without_both_folders_waits() {
    let fixture = Fixture::new("copy-both-gone");
    let disk = target(&fixture);
    cut_off_copy(&fixture, &disk, Written::Log);
    let kept = state(&fixture);
    fs::rename(card(&fixture), fixture.root.join("card-away")).unwrap();
    fs::rename(&disk, fixture.root.join("disk-away")).unwrap();

    assert!(fixture.materials.rescan(&fixture.source).is_err());

    assert_eq!(state(&fixture), kept);
    assert_eq!(logs(&fixture)[0].state, klappe_store::CopyState::Switching);
}
