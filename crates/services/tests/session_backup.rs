//! The session's autosave backup on a copy of the example project.
#![allow(clippy::unwrap_used)]

mod session_common;

use klappe_services::{Autosave, BackupState, Session, ShotField};
use session_common::copy;

fn change_lens(s: &mut Session) {
    s.edit_shot("s12-1", ShotField::Lens, "85 mm").unwrap();
}

#[test]
fn autosave_survives_a_crash_and_restores() {
    let dir = copy("session-autosave");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    let saved = std::fs::read(dir.join("szenen/m4djbtj6.json")).unwrap();

    assert_eq!(s.autosave().unwrap(), Autosave::Written);
    drop(s); // the crash: no save

    // Project files are untouched.
    assert_eq!(
        std::fs::read(dir.join("szenen/m4djbtj6.json")).unwrap(),
        saved
    );
    let mut s = Session::open(&dir).unwrap();
    assert_eq!(s.backup(), &BackupState::Found);
    assert_eq!(s.shots()[0].lens_mm, 35.0);

    s.restore_backup().unwrap();

    assert_eq!(s.shots()[0].lens_mm, 85.0);
    assert_eq!(s.backup(), &BackupState::None);
    assert!(s.is_dirty());
}

#[test]
fn undo_follows_restore() {
    let dir = copy("session-restore-undo");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    let mut s = Session::open(&dir).unwrap();

    s.restore_backup().unwrap();
    assert!(s.can_undo());
    s.undo();

    assert_eq!(s.shots()[0].lens_mm, 35.0);
}

#[test]
fn restore_takes_the_script_too() {
    let dir = copy("session-restore-script");
    let mut s = Session::open(&dir).unwrap();
    s.set_script_text("Neu.\n");
    s.autosave().unwrap();
    let mut s = Session::open(&dir).unwrap();

    s.restore_backup().unwrap();

    assert_eq!(s.script_text(), "Neu.\n");
}

#[test]
fn save_removes_the_backup() {
    let dir = copy("session-save-backup");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    assert!(dir.join(".sicherung").exists());

    s.save(klappe_services::OnOutside::Overwrite).unwrap();

    assert!(!dir.join(".sicherung").exists());
    assert_eq!(Session::open(&dir).unwrap().backup(), &BackupState::None);
}

#[test]
fn autosave_writes_only_after_a_change() {
    let dir = copy("session-autosave-clean");
    let mut s = Session::open(&dir).unwrap();

    assert_eq!(s.autosave().unwrap(), Autosave::Clean);
    assert!(!dir.join(".sicherung").exists());

    change_lens(&mut s);
    assert_eq!(s.autosave().unwrap(), Autosave::Written);
    assert_eq!(s.autosave().unwrap(), Autosave::Clean);

    s.save(klappe_services::OnOutside::Overwrite).unwrap();
    assert_eq!(s.autosave().unwrap(), Autosave::Clean);
    assert!(!dir.join(".sicherung").exists());
}

#[test]
fn a_backup_equal_to_the_project_is_removed_on_open() {
    let dir = copy("session-backup-equal");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.undo();
    assert_eq!(s.autosave().unwrap(), Autosave::Written);
    assert!(dir.join(".sicherung").exists());

    let s = Session::open(&dir).unwrap();

    assert_eq!(s.backup(), &BackupState::None);
    assert!(!dir.join(".sicherung").exists());
}

#[test]
fn an_unreadable_backup_does_not_stop_open() {
    let dir = copy("session-backup-broken");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    std::fs::write(dir.join(".sicherung/projekt.toml"), "kaputt = [").unwrap();

    let mut s = Session::open(&dir).unwrap();

    let BackupState::Unreadable(message) = s.backup() else {
        panic!("expected Unreadable, got {:?}", s.backup());
    };
    assert!(message.contains("projekt.toml"), "{message}");
    assert!(s.restore_backup().is_err());

    s.discard_backup().unwrap();
    assert_eq!(s.backup(), &BackupState::None);
    assert!(!dir.join(".sicherung").exists());
}

#[test]
fn autosave_keeps_an_unanswered_backup() {
    let dir = copy("session-backup-held");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    let mut s = Session::open(&dir).unwrap();
    let backup = std::fs::read(dir.join(".sicherung/szenen/m4djbtj6.json")).unwrap();

    s.edit_shot("s12-1", ShotField::Lens, "50 mm").unwrap();

    assert_eq!(s.autosave().unwrap(), Autosave::Held);
    assert_eq!(
        std::fs::read(dir.join(".sicherung/szenen/m4djbtj6.json")).unwrap(),
        backup
    );
}

#[test]
fn save_script_alone_removes_a_script_only_backup() {
    let dir = copy("session-script-only");
    let mut s = Session::open(&dir).unwrap();
    s.set_script_text("Neu.\n");
    s.autosave().unwrap();
    assert!(dir.join(".sicherung").exists());

    s.save_script(klappe_services::OnOutside::Overwrite)
        .unwrap();

    assert!(!dir.join(".sicherung").exists());
    assert!(!s.is_dirty());
    assert_eq!(s.autosave().unwrap(), Autosave::Clean);
    assert_eq!(Session::open(&dir).unwrap().backup(), &BackupState::None);
}

#[test]
fn save_script_rewrites_the_backup_when_the_project_changed() {
    let dir = copy("session-script-and-project");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.set_script_text("Neu.\n");
    s.autosave().unwrap();

    s.save_script(klappe_services::OnOutside::Overwrite)
        .unwrap();

    assert!(s.is_dirty());
    assert_eq!(s.autosave().unwrap(), Autosave::Clean);
    // Reopened: the backup differs by the lens only; the script is saved already.
    let mut s = Session::open(&dir).unwrap();
    assert_eq!(s.backup(), &BackupState::Found);
    assert_eq!(s.script_text(), "Neu.\n");
    s.restore_backup().unwrap();
    assert_eq!(s.shots()[0].lens_mm, 85.0);
    assert_eq!(s.script_text(), "Neu.\n");
}

#[test]
fn save_keeps_an_unanswered_backup() {
    let dir = copy("session-save-held");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    let mut s = Session::open(&dir).unwrap();
    assert_eq!(s.backup(), &BackupState::Found);

    s.edit_shot("s12-1", ShotField::Lens, "50 mm").unwrap();
    s.save(klappe_services::OnOutside::Overwrite).unwrap();

    assert!(dir.join(".sicherung").exists());
    assert_eq!(s.backup(), &BackupState::Found);
    assert!(!s.is_dirty());
    s.restore_backup().unwrap();
    assert_eq!(s.shots()[0].lens_mm, 85.0);
}

#[test]
fn a_half_deleted_backup_is_not_found() {
    let dir = copy("session-backup-half-deleted");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    std::fs::remove_file(dir.join(".sicherung/fertig")).unwrap();
    std::fs::remove_dir_all(dir.join(".sicherung/szenen")).unwrap();

    assert_eq!(Session::open(&dir).unwrap().backup(), &BackupState::None);
}

/// The window checks the folder while the question about the backup is open: restoring must
/// not turn what that check took over into the session's own change.
#[test]
fn a_restore_keeps_what_was_taken_from_outside() {
    let dir = copy("session-restore-checked");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    drop(s);
    let mut s = Session::open(&dir).unwrap();
    for (name, from, to) in [
        ("projekt.toml", "Die Wartburg-Szene", "Von draussen"),
        ("drehbuch.fountain", "\n", "\n\nVon draussen.\n"),
    ] {
        let text = std::fs::read_to_string(dir.join(name)).unwrap();
        std::fs::write(dir.join(name), text.replacen(from, to, 1)).unwrap();
    }
    s.check().unwrap();

    s.restore_backup().unwrap();
    s.save(klappe_services::OnOutside::Ask).unwrap();

    for name in ["projekt.toml", "drehbuch.fountain"] {
        let text = std::fs::read_to_string(dir.join(name)).unwrap();
        assert!(text.contains("Von draussen"), "{name}: {text}");
    }
    assert_eq!(s.shots()[0].lens_mm, 85.0);
}

/// A restore that fails changes nothing: the next one still keeps what was taken from outside.
#[test]
fn a_failed_restore_changes_nothing() {
    let dir = copy("session-restore-failed");
    let mut s = Session::open(&dir).unwrap();
    change_lens(&mut s);
    s.autosave().unwrap();
    drop(s);
    let mut s = Session::open(&dir).unwrap();
    let header = std::fs::read_to_string(dir.join("projekt.toml")).unwrap();
    let header = header.replace("Die Wartburg-Szene", "Von draussen");
    std::fs::write(dir.join("projekt.toml"), header).unwrap();
    std::fs::write(dir.join("orte.toml"), "<<<<<<< a\n=======\n>>>>>>> b\n").unwrap();

    assert!(s.check().is_err());
    assert!(s.restore_backup().is_err());
    assert!(!s.can_undo());
    assert_eq!(s.backup(), &BackupState::Found);

    std::fs::remove_file(dir.join("orte.toml")).unwrap();
    s.check().unwrap();
    s.restore_backup().unwrap();
    s.save(klappe_services::OnOutside::Ask).unwrap();

    let header = std::fs::read_to_string(dir.join("projekt.toml")).unwrap();
    assert!(header.contains("Von draussen"), "{header}");
}
