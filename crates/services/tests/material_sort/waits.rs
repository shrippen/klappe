//! A change of folder that cannot end yet, and what it must not lose.

use klappe_services::error_text;

use super::*;

/// Not a recording: missing, it keeps a folder from being whole without touching one.
const JUNK: &str = "junk.txt";

fn with_junk(fixture: &Fixture) {
    fs::write(card(fixture).join(JUNK), "junk").unwrap();
    fixture.materials.rescan(&fixture.source).unwrap();
}

fn other_template() -> SortOptions {
    SortOptions {
        template: "Neu/{rolle}/{datei}".into(),
        proxies: ProxyPlace::Subfolder,
    }
}

fn roles(fixture: &Fixture) -> Vec<(String, Option<String>)> {
    recordings(fixture)
        .iter()
        .map(|r| (r.id.clone(), r.role.clone()))
        .collect()
}

fn says_waiting(result: Result<usize, ServiceError>) -> bool {
    result.is_err_and(|e| error_text(Language::German, &e).contains("wartet"))
}

fn warning(fixture: &Fixture) -> String {
    list_warning(Language::German, &fixture.materials.take_list_report())
}

#[test]
fn the_old_folder_coming_back_finds_its_paths() {
    let fixture = Fixture::new("waits-old-back");
    with_junk(&fixture);
    let (old_paths, old_roles) = (paths(&fixture), roles(&fixture));
    let disk = target(&fixture);
    cut_off_copy(&fixture, &disk, Written::Catalogue);
    fs::remove_file(disk.join(JUNK)).unwrap();
    let away = fixture.root.join("card-away");
    fs::rename(card(&fixture), &away).unwrap();

    fixture.materials.rescan(&fixture.source).unwrap();
    let said = warning(&fixture);
    let sorted = fixture.sort(&other_template());
    fs::rename(&away, card(&fixture)).unwrap();
    fixture.materials.rescan(&fixture.source).unwrap();

    assert_eq!(folder(&fixture), card(&fixture));
    assert_eq!(paths(&fixture), old_paths);
    assert_eq!(roles(&fixture), old_roles);
    assert!(said.contains("wartet") && said.contains(JUNK), "{said}");
    assert!(says_waiting(sorted));
}

#[test]
fn the_target_coming_back_finds_its_paths() {
    let fixture = Fixture::new("waits-target-back");
    with_junk(&fixture);
    let old_roles = roles(&fixture);
    let disk = target(&fixture);
    cut_off_copy(&fixture, &disk, Written::Log);
    fs::remove_file(card(&fixture).join(JUNK)).unwrap();
    let away = fixture.root.join("disk-away");
    fs::rename(&disk, &away).unwrap();

    fixture.materials.rescan(&fixture.source).unwrap();
    let said = warning(&fixture);
    let sorted = fixture.sort(&other_template());
    fs::rename(&away, &disk).unwrap();
    fixture.materials.rescan(&fixture.source).unwrap();

    assert_eq!(folder(&fixture), disk);
    let mut expected = [SORTED.as_slice(), &[JUNK]].concat();
    expected.sort_unstable();
    assert_eq!(paths(&fixture), expected);
    assert_eq!(roles(&fixture), old_roles);
    assert!(said.contains("wartet"), "{said}");
    assert!(says_waiting(sorted));
}

#[test]
fn a_waiting_change_refuses_another_copy() {
    let fixture = Fixture::new("waits-no-second-copy");
    with_junk(&fixture);
    let disk = target(&fixture);
    cut_off_copy(&fixture, &disk, Written::Catalogue);
    fs::remove_file(disk.join(JUNK)).unwrap();
    fs::rename(card(&fixture), fixture.root.join("card-away")).unwrap();
    let second = fixture.root.join("second");
    fs::create_dir_all(&second).unwrap();

    let copied = copy(&fixture, &second).map(|report| report.files);

    assert!(says_waiting(copied));
    assert_eq!(folder(&fixture), disk);
}

#[test]
fn a_copy_that_worked_reports_no_take_back() {
    let fixture = Fixture::new("waits-copied-again");
    let disk = target(&fixture);
    cut_off_copy(&fixture, &disk, Written::Log);
    fs::remove_file(disk.join("Ton/T001.WAV")).unwrap();

    copy(&fixture, &disk).unwrap();

    assert_eq!(fixture.materials.take_list_report().taken_back, None);
}

/// A drive unmounted leaves its mount point: nothing is to be written there.
#[test]
fn an_empty_folder_at_the_target_gets_no_file() {
    let fixture = Fixture::new("waits-mount-point");
    let catalogue = fs::read_to_string(catalogue_file(&fixture)).unwrap();
    let disk = target(&fixture);
    let away = fixture.root.join("away");

    let failed = copy_watched(&fixture, &disk, &AtomicBool::new(false), &mut |count| {
        if count.files == 1 && !away.exists() {
            fs::rename(&disk, &away).unwrap();
            fs::create_dir(&disk).unwrap();
        }
    });

    assert!(gone(&failed), "{failed:?}");
    assert_eq!(fs::read_dir(&disk).unwrap().count(), 0);
    assert_unchanged(&fixture, &catalogue);
}

/// What file managers write: theirs, not the source's.
const SYSTEM_FILES: [&str; 3] = [".DS_Store", "Thumbs.db", "A001/._C0001.NEV"];

fn write_system_files(folder: &Path, text: &str) {
    for name in SYSTEM_FILES {
        fs::write(folder.join(name), text).unwrap();
    }
}

#[test]
fn system_files_do_not_block_the_way_back() {
    let fixture = Fixture::new("waits-system-files");
    write_system_files(&card(&fixture), "before");
    let disk = target(&fixture);
    copy(&fixture, &disk).unwrap();
    write_system_files(&card(&fixture), "written since");

    fixture.undo().unwrap();

    assert_eq!(folder(&fixture), card(&fixture));
}

#[test]
fn system_files_do_not_block_the_way_on() {
    let fixture = Fixture::new("waits-system-files-on");
    write_system_files(&card(&fixture), "before");
    let disk = target(&fixture);
    cut_off_copy(&fixture, &disk, Written::Log);
    write_system_files(&disk, "written since");

    fixture.materials.rescan(&fixture.source).unwrap();

    assert_eq!(folder(&fixture), disk);
}

/// A copy whose checksum list is still owed.
fn owing_the_list(fixture: &Fixture, disk: &Path) {
    copy(fixture, disk).unwrap();
    let mut log = logs(fixture).remove(0);
    log.state = klappe_store::CopyState::Listing;
    klappe_store::write_copy_log(&fixture.root.join("project.klappe"), &log).unwrap();
}

#[test]
fn a_change_owing_the_list_is_never_taken_back() {
    let fixture = Fixture::new("waits-listing");
    let disk = target(&fixture);
    offload_list(&fixture);
    owing_the_list(&fixture, &disk);
    fs::remove_file(disk.join("Ton/T001.WAV")).unwrap();

    fixture.materials.rescan(&fixture.source).unwrap();

    assert_eq!(folder(&fixture), disk);
    assert_eq!(logs(&fixture)[0].state, klappe_store::CopyState::Done);
    let report = fixture.materials.take_list_report();
    assert_eq!((report.taken_back, report.waiting), (None, None));
}

#[test]
fn without_the_new_folder_the_list_waits() {
    let fixture = Fixture::new("waits-listing-away");
    let old_paths = paths(&fixture);
    let disk = target(&fixture);
    owing_the_list(&fixture, &disk);
    fs::rename(&disk, fixture.root.join("disk-away")).unwrap();

    assert!(fixture.materials.rescan(&fixture.source).is_err());

    assert!(warning(&fixture).contains("wartet"));
    assert!(says_waiting(fixture.sort(&other_template())));
    assert_eq!(logs(&fixture)[0].state, klappe_store::CopyState::Listing);

    // By hand it still goes back.
    fixture.undo().unwrap();

    assert_eq!(folder(&fixture), card(&fixture));
    assert_eq!(paths(&fixture), old_paths);
    assert!(logs(&fixture).is_empty());
}
