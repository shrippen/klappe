//! Format 6 (N-54): a folder of format 5 holds the agency as a text of the person. Opening it
//! once moves the texts into `kontakte.toml`; an interrupted run goes on at the next opening.
#![allow(clippy::unwrap_used)]

// The test server of the sync.
mod dav_server;
// Only a part of the shared helpers is used here.
#[allow(dead_code)]
mod team_common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use dav_server::Dav;
use klappe_model::Project;
use klappe_services::{
    error_text, load_notes_text, project_card, Abgleich, BackupState, CardState, Konto, Language,
    OnOutside, Saved, ServiceError, Session,
};
use klappe_store::StoreError;
use team_common::dir_of;

const PEOPLE: &str = "personen.toml";
const CONTACTS: &str = "kontakte.toml";
const PROJECT: &str = "projekt.toml";
/// In the order the conversion writes them; the version comes last.
const WRITTEN: [&str; 3] = [CONTACTS, PEOPLE, PROJECT];
const OLD_PEOPLE: &str = "[[person]]\nid = \"p1\"\nname = \"Ines\"\nagency = \"Nordlicht\"\n\n\
    [[person]]\nid = \"p2\"\nname = \"Jo\"\nagency = \" nordlicht \"\n\n\
    [[person]]\nid = \"p3\"\nname = \"Ole\"\nagency = \"Funke\"\n";
const OLD_CONTACTS: &str = "[[kontakt]]\nperson = \"p1\"\nphone = \"0151\"\n";

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).unwrap();
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap_or_default()
}

/// Every file of the folder with its text.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    klappe_store::read_files(dir).unwrap().into_iter().collect()
}

fn set_version(dir: &Path, from: u32, to: u32) {
    let text = read(dir, PROJECT);
    let line = |version| format!("format_version = {version}\n");
    assert!(text.contains(&line(from)), "{text}");
    write(dir, PROJECT, &text.replace(&line(from), &line(to)));
}

/// A project of format 5 with the given team files.
fn folder(name: &str, people: &str, contacts: &str) -> PathBuf {
    let dir = dir_of(name);
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    let current = klappe_model::FORMAT_VERSION;
    set_version(&dir, current, 5);
    write(&dir, PEOPLE, people);
    write(&dir, CONTACTS, contacts);

    dir
}

fn old_folder(name: &str) -> PathBuf {
    folder(name, OLD_PEOPLE, OLD_CONTACTS)
}

fn agencies(s: &Session) -> Vec<String> {
    ["p1", "p2", "p3"]
        .map(|id| {
            let agency = s.project().team.agency_for(id);
            agency.map(|a| a.name.clone()).unwrap_or_default()
        })
        .into()
}

fn assert_converted(dir: &Path) {
    let s = Session::open(dir).unwrap();

    assert_eq!(agencies(&s), ["Nordlicht", "Nordlicht", "Funke"]);
    assert_eq!(s.project().team.agencies.len(), 2);
    assert_eq!(s.project().team.contacts["p1"].phone, "0151");
    assert!(read(dir, PROJECT).contains("format_version = 6"));
    assert!(!read(dir, PEOPLE).contains("agency ="));
    assert_eq!(read(dir, CONTACTS).matches("[[agentur]]").count(), 2);
}

fn open_error(dir: &Path) -> ServiceError {
    Session::open(dir).map(|_| ()).unwrap_err()
}

#[test]
fn opening_converts_once_and_saves() {
    let dir = old_folder("convert-once");

    assert_converted(&dir);
    let first = files(&dir);
    assert_converted(&dir);

    assert_eq!(files(&dir), first);
}

#[test]
fn a_person_with_an_agency_keeps_it() {
    let contacts = "[[kontakt]]\nperson = \"p1\"\nagency = \"a1\"\n\n\
        [[agentur]]\nid = \"a1\"\nname = \"Funke\"\n";
    let dir = folder("convert-held", OLD_PEOPLE, contacts);

    let s = Session::open(&dir).unwrap();

    assert_eq!(agencies(&s), ["Funke", "Nordlicht", "Funke"]);
    assert_eq!(s.project().team.agencies.len(), 2);
    let told = load_notes_text(Language::German, s.load_notes());
    assert_eq!(
        told,
        "Ines: Agentur bleibt „Funke“, „Nordlicht“ aus dem alten Eintrag steht bei den Agenturen."
    );
}

#[test]
fn without_texts_only_the_version_changes() {
    let people = "# von Hand\n[[person]]\nid = \"p1\"\nname = \"Ines\"\n";
    let dir = folder("convert-plain", people, "# von Hand\n");
    let before = files(&dir);

    Session::open(&dir).unwrap();

    let mut after = files(&dir);
    assert!(read(&dir, PROJECT).contains("format_version = 6"));
    after.insert(PROJECT.into(), before[PROJECT].clone());
    assert_eq!(after, before);
}

/// A folder in the way of a file's temp file stops the run at that write.
#[test]
fn a_run_cut_off_at_any_write_goes_on_at_the_next_opening() {
    for (at, name) in WRITTEN.into_iter().enumerate() {
        let dir = old_folder(&format!("convert-cut-{at}"));
        let before = files(&dir);
        let block = dir.join(format!(".{name}.tmp"));
        std::fs::create_dir(&block).unwrap();

        let text = error_text(Language::German, &open_error(&dir));

        assert!(text.contains(name), "{text}");
        for (done, written) in WRITTEN.into_iter().enumerate() {
            let changed = files(&dir)[written] != before[written];
            assert_eq!(changed, done < at, "{name}: {written}");
        }
        std::fs::remove_dir(&block).unwrap();
        assert_converted(&dir);
    }
}

#[cfg(unix)]
#[test]
fn a_folder_without_write_access_is_reported_and_left() {
    use std::os::unix::fs::PermissionsExt;

    let dir = old_folder("convert-locked");
    let before = files(&dir);
    let mode = |mode| std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode));
    mode(0o555).unwrap();

    let opened = Session::open(&dir).map(|_| ());
    mode(0o755).unwrap();

    assert!(
        matches!(opened, Err(ServiceError::Store(StoreError::Io { .. }))),
        "{opened:?}"
    );
    assert_eq!(files(&dir), before);
}

#[test]
fn other_versions_are_refused_and_left() {
    for version in [4, 7] {
        let dir = old_folder(&format!("convert-version-{version}"));
        set_version(&dir, 5, version);
        let before = files(&dir);

        let error = open_error(&dir);

        let refused = match version {
            4 => matches!(
                error,
                ServiceError::Store(StoreError::OlderFormat { found: 4, .. })
            ),
            _ => matches!(
                error,
                ServiceError::Store(StoreError::NewerFormat { found: 7, .. })
            ),
        };
        assert!(refused, "{error:?}");
        let card = project_card(&dir, &dir_of("convert-refused-cache"), Language::German);
        assert_eq!(card.state, CardState::Unreadable);
        if version == 4 {
            let told = error_text(Language::German, &error);
            assert!(told.contains("wird nicht umgewandelt"), "{told}");
        }
        assert_eq!(files(&dir), before);
    }
}

/// The start page's cards write nothing; the project still opens.
#[test]
fn a_card_and_a_load_write_nothing() {
    let dir = old_folder("convert-card");
    let before = files(&dir);

    let card = project_card(&dir, &dir_of("convert-card-cache"), Language::German);
    let loaded = klappe_store::load(&dir);

    assert_eq!(card.state, CardState::Unconverted);
    assert!(matches!(loaded, Err(StoreError::OlderFormat { .. })));
    assert_eq!(files(&dir), before);
    assert_converted(&dir);
}

/// Unsaved work of an older Klappe is converted with its project.
#[test]
fn a_backup_of_format_5_stays_readable() {
    let dir = old_folder("convert-backup");
    let mut unsaved = Project::new("Ungespeichert");
    unsaved.title = "Ungespeichert".into();
    klappe_store::save_backup(&dir, &unsaved, None).unwrap();
    let backup = dir.join(".sicherung");
    set_version(&backup, klappe_model::FORMAT_VERSION, 5);
    write(&backup, PEOPLE, OLD_PEOPLE);

    let mut s = Session::open(&dir).unwrap();

    assert_eq!(s.backup(), &BackupState::Found);
    s.restore_backup().unwrap();
    assert_eq!(s.project().title, "Ungespeichert");
    assert_eq!(agencies(&s), ["Nordlicht", "Nordlicht", "Funke"]);
}

/// A converted project whose `personen.toml` alone came back in the old form (sync, Git).
fn people_back(name: &str) -> PathBuf {
    let dir = dir_of(name);
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, CONTACTS, OLD_CONTACTS);

    dir
}

#[test]
fn texts_back_in_a_closed_project_are_converted() {
    let dir = people_back("convert-people-closed");

    assert_converted(&dir);
}

/// Taken over like any change from outside: the user's unsaved work and the agencies both
/// stay, also through a backup that is restored.
#[test]
fn texts_back_in_an_open_project_are_taken_over() {
    let dir = dir_of("convert-people-open");
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    let mut s = Session::open(&dir).unwrap();
    s.set_script_text("INT. SAAL - TAG\n");
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, CONTACTS, OLD_CONTACTS);

    let taken = s.check().unwrap();

    assert_eq!((taken.taken.len(), taken.both.len()), (2, 0));
    assert_eq!(agencies(&s), ["Nordlicht", "Nordlicht", "Funke"]);
    s.autosave().unwrap();
    drop(s);
    let mut s = Session::open(&dir).unwrap();
    s.restore_backup().unwrap();
    assert!(s.script_text().contains("SAAL"));
    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Done);
    assert_converted(&dir);
}

/// Both sides changed the persons: saving asks, as for any file.
#[test]
fn saving_asks_about_texts_that_came_back() {
    let dir = dir_of("convert-people-both");
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    let mut s = Session::open(&dir).unwrap();
    s.add_person("Neu", None).unwrap();
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, CONTACTS, OLD_CONTACTS);

    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Conflict);

    assert_converted(&dir);
}

/// The person keeps the agency of `kontakte.toml`; the one of the text is still in the list
/// when the first opening fails after the files were rewritten.
#[test]
fn another_agency_outlives_an_opening_that_fails() {
    let contacts = "[[kontakt]]\nperson = \"p1\"\nagency = \"a1\"\n\n\
        [[agentur]]\nid = \"a1\"\nname = \"Funke\"\n";
    let people = "[[person]]\nid = \"p1\"\nname = \"Ines\"\nagency = \"Nordlicht\"\n";
    let names = |s: &Session| -> Vec<String> {
        let agencies = &s.project().team.agencies;
        agencies.iter().map(|a| a.name.clone()).collect()
    };

    let dir = folder("convert-fails-load", people, contacts);
    let scenes = read(&dir, "szenen.toml");
    write(&dir, "szenen.toml", "[[kaputt");
    open_error(&dir);
    write(&dir, "szenen.toml", &scenes);
    let s = Session::open(&dir).unwrap();
    assert_eq!(names(&s), ["Funke", "Nordlicht"]);
    assert_eq!(agencies(&s)[0], "Funke");

    let dir = folder("convert-fails-write", people, contacts);
    let block = dir.join(format!(".{PROJECT}.tmp"));
    std::fs::create_dir(&block).unwrap();
    open_error(&dir);
    std::fs::remove_dir(&block).unwrap();
    assert_eq!(names(&Session::open(&dir).unwrap()), ["Funke", "Nordlicht"]);
}

/// `p9` points at an agency that is gone (a Git merge): a new one does not take its id.
#[test]
fn a_new_agency_takes_no_id_in_use() {
    let contacts = "[[kontakt]]\nperson = \"p9\"\nagency = \"a1\"\n";
    let dir = folder("convert-dangling", OLD_PEOPLE, contacts);

    let s = Session::open(&dir).unwrap();

    assert!(s.project().team.agency_for("p9").is_none());
    assert_eq!(agencies(&s), ["Nordlicht", "Nordlicht", "Funke"]);
}

/// The other computer, not updated yet, names an agency; this one converts the project when it
/// opens it and the sync then brings `personen.toml` alone down.
#[test]
fn texts_from_the_sync_are_not_lost() {
    std::env::set_var("XDG_CONFIG_HOME", dir_of("convert-sync-config"));
    let ines = "[[person]]\nid = \"p1\"\nname = \"Ines\"\n";
    let dir = folder("convert-sync", ines, "");
    let dav = Dav::start();
    let sync =
        Abgleich::with_roots(&dir, &Konto::new(&dav.url, "anna"), "geheim", &dav.ca).unwrap();
    sync.set_link("Film").unwrap();
    sync.run().unwrap();
    let old = format!("{ines}agency = \"Komet\"\n");
    dav.put(&format!("Film/{PEOPLE}"), old.as_bytes());

    let mut s = Session::open(&dir).unwrap();
    let run = sync.run().unwrap();
    assert!(run.conflicts.is_empty(), "{:?}", run.conflicts);
    assert_eq!(read(&dir, PEOPLE), old);
    s.check().unwrap();
    assert_eq!(agencies(&s)[0], "Komet");
    sync.run().unwrap();
    let remote = dav.get(&format!("Film/{CONTACTS}")).unwrap();
    assert!(String::from_utf8(remote).unwrap().contains("Komet"));
}

fn assert_older(result: Result<(), ServiceError>) {
    assert!(
        matches!(
            result,
            Err(ServiceError::Store(StoreError::OlderFormat { .. }))
        ),
        "{result:?}"
    );
}

/// An older Klappe or a sync brings format 5 back while the project is open.
#[test]
fn a_returned_folder_of_format_5_is_reported_and_not_written() {
    let dir = old_folder("convert-returned");
    let mut s = Session::open(&dir).unwrap();
    s.add_person("Neu", None).unwrap();
    s.set_script_text("INT. SAAL - TAG\n");
    set_version(&dir, 6, 5);
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, CONTACTS, OLD_CONTACTS);
    let outside = files(&dir);

    assert_older(s.check().map(|_| ()));
    for on in [OnOutside::Ask, OnOutside::Overwrite] {
        assert_older(s.save(on).map(|_| ()));
        assert_older(s.save_script(on).map(|_| ()));
    }
    assert_older(s.save_register());
    assert_older(s.keep_contd(true));

    assert_eq!(files(&dir), outside);
}

/// Texts that cannot be converted hold back no screenplay-only save, which leaves them alone.
#[test]
fn a_script_is_saved_beside_texts_that_cannot_be_converted() {
    let twice = format!("{OLD_PEOPLE}\n[[person]]\nid = \"p1\"\nname = \"Zwei\"\n");
    for (name, people, contacts) in [
        ("convert-script-broken", OLD_PEOPLE, "[[kaputt"),
        ("convert-script-twice", twice.as_str(), OLD_CONTACTS),
    ] {
        let dir = dir_of(name);
        klappe_store::save(&dir, &Project::new("T"), None).unwrap();
        let mut s = Session::open(&dir).unwrap();
        // A new cue: the save makes its character, a write of its own.
        s.set_script_text("INT. SAAL - TAG\n\nGUSTAV\nHallo.\n");
        write(&dir, PEOPLE, people);
        write(&dir, CONTACTS, contacts);

        assert!(s.save(OnOutside::Ask).is_err());
        assert!(s.save(OnOutside::Overwrite).is_err());
        let saved = s.save_script(OnOutside::Ask);

        assert_eq!(saved.ok(), Some(Saved::Done), "{name}");
        assert!(read(&dir, "drehbuch.fountain").contains("SAAL"));
        assert!(read(&dir, "figuren.toml").contains("Gustav"));
        assert_eq!(read(&dir, PEOPLE), people);
        assert_eq!(read(&dir, CONTACTS), contacts);
        write(&dir, PEOPLE, OLD_PEOPLE);
        write(&dir, CONTACTS, OLD_CONTACTS);
        s.check().unwrap();
        assert_eq!(agencies(&s), ["Nordlicht", "Nordlicht", "Funke"]);
    }
}

#[test]
fn reload_converts_texts_that_came_back() {
    let dir = dir_of("convert-people-reload");
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    let mut s = Session::open(&dir).unwrap();
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, CONTACTS, OLD_CONTACTS);

    let reloaded = s.reload();

    assert!(reloaded.is_ok(), "{reloaded:?}");
    assert_eq!(agencies(&s), ["Nordlicht", "Nordlicht", "Funke"]);
}

#[test]
fn an_open_project_tells_a_differing_agency() {
    let dir = dir_of("convert-people-told");
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    let mut s = Session::open(&dir).unwrap();
    let contacts = "[[kontakt]]\nperson = \"p1\"\nagency = \"a1\"\n\n\
        [[agentur]]\nid = \"a1\"\nname = \"Funke\"\n";
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, CONTACTS, contacts);

    s.check().unwrap();

    assert_eq!(
        load_notes_text(Language::German, &s.take_notes()),
        "Ines: Agentur bleibt „Funke“, „Nordlicht“ aus dem alten Eintrag steht bei den Agenturen."
    );
    assert!(s.take_notes().is_empty(), "told once");
}

/// What a Git merge with an older state leaves in `projekt.toml`.
const MERGED_HEADER: &str =
    "<<<<<<< a\nformat_version = 6\n=======\nformat_version = 5\n>>>>>>> b\n";

/// A project with unsaved screenplay, beside which `personen.toml` came back in the old form
/// and `projekt.toml` broke.
fn header_broke(name: &str) -> (PathBuf, Session, String) {
    let dir = dir_of(name);
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    let good = read(&dir, PROJECT);
    let mut s = Session::open(&dir).unwrap();
    // The session has a `personen.toml` of its own to write.
    s.add_person("Alt", None).unwrap();
    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Done);
    s.set_script_text("INT. SAAL - TAG\n");
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, PROJECT, MERGED_HEADER);

    (dir, s, good)
}

/// The texts are readable: overwriting the broken header must not write over them.
#[test]
fn overwrite_beside_a_broken_header_converts_the_texts() {
    let (dir, mut s, good) = header_broke("convert-overwrite");
    let contacts = "[[kontakt]]\nperson = \"p1\"\nagency = \"a1\"\n\n\
        [[agentur]]\nid = \"a1\"\nname = \"Funke\"\n";
    write(&dir, CONTACTS, contacts);

    assert_eq!(s.save(OnOutside::Overwrite).unwrap(), Saved::Done);

    assert_eq!(read(&dir, PROJECT), good);
    assert_eq!(agencies(&s), ["Funke", "Nordlicht", "Funke"]);
    assert!(read(&dir, "drehbuch.fountain").contains("SAAL"));
    assert_eq!(s.take_notes().len(), 1, "the kept agency is told");
}

#[test]
fn overwrite_keeps_texts_that_cannot_be_converted() {
    let (dir, mut s, good) = header_broke("convert-overwrite-fails");
    write(&dir, CONTACTS, "[[kaputt");

    assert!(s.save(OnOutside::Overwrite).is_err());

    assert_eq!(read(&dir, PROJECT), good);
    assert_eq!(read(&dir, PEOPLE), OLD_PEOPLE);
}

/// Persons changed on both sides: overwriting takes the session's, the agencies are moved
/// first all the same.
#[test]
fn overwrite_converts_texts_beside_own_persons() {
    let dir = dir_of("convert-overwrite-both");
    klappe_store::save(&dir, &Project::new("T"), None).unwrap();
    let mut s = Session::open(&dir).unwrap();
    s.add_person("Neu", None).unwrap();
    write(&dir, PEOPLE, OLD_PEOPLE);
    write(&dir, PROJECT, MERGED_HEADER);

    assert_eq!(s.save(OnOutside::Overwrite).unwrap(), Saved::Done);

    let contacts = read(&dir, CONTACTS);
    assert!(
        contacts.contains("Nordlicht") && contacts.contains("Funke"),
        "{contacts}"
    );
}
