//! Rename, move, archive and trash of a project folder from the start page, on a copy of the example
//! project. The trash is a folder of the test: `XDG_DATA_HOME` is set before the first call.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    folder_named, move_project, rename_project, OnOutside, PrintNotes, Saved, ServiceError, Session,
};

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("folder")
        .join(name);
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

/// Whether a folder without write rights keeps a file out. A root user (a CI container) writes
/// anywhere, so a test that needs the lock is skipped there. `name`: the probe's own folder,
/// as the tests run side by side.
#[cfg(unix)]
fn folder_lock_works(name: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;

    let dir = scratch(name);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let works = std::fs::write(dir.join("probe"), "").is_err();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();

    works
}

/// Whether a file without any rights cannot be read (not so for root).
#[cfg(unix)]
fn file_lock_works(name: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;

    let file = scratch(name).join("probe");
    std::fs::write(&file, "x").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    let works = std::fs::read(&file).is_err();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();

    works
}

fn project(parent: &Path, name: &str) -> PathBuf {
    let dir = parent.join(name);
    copy_dir(&example(), &dir);
    dir
}

#[test]
fn a_rename_gives_the_folder_the_title_as_its_name() {
    let parent = scratch("rename");
    let dir = project(&parent, "film.klappe");
    let script = Session::open(&dir).unwrap().script_text().to_owned();

    let renamed = rename_project(&dir, "  Neuer Titel ").unwrap().dir;

    assert_eq!(renamed, parent.join("Neuer-Titel.klappe"));
    assert!(!dir.exists());
    let session = Session::open(&renamed).unwrap();
    assert_eq!(session.project().title, "Neuer Titel");
    assert_eq!(session.script_text(), script);
}

#[test]
fn a_taken_name_gets_a_number() {
    let parent = scratch("rename-taken");
    let dir = project(&parent, "film.klappe");
    project(&parent, "Neu.klappe");

    let renamed = rename_project(&dir, "Neu").unwrap().dir;

    assert_eq!(renamed, parent.join("Neu (2).klappe"));
    assert!(parent.join("Neu.klappe").is_dir());
}

#[test]
fn a_numbered_folder_stays_for_the_same_name() {
    let parent = scratch("rename-numbered");
    let dir = project(&parent, "Neu (3).klappe");
    project(&parent, "Neu.klappe");

    let renamed = rename_project(&dir, "Neu").unwrap().dir;

    assert_eq!(renamed, dir);
    assert_eq!(Session::open(&dir).unwrap().project().title, "Neu");
    assert!(!parent.join("Neu (2).klappe").exists());
}

#[test]
fn characters_a_file_name_cannot_hold_are_replaced() {
    let parent = scratch("rename-chars");
    let dir = project(&parent, "film.klappe");

    let renamed = rename_project(&dir, "Wartburg · Teil 1/2").unwrap().dir;

    assert_eq!(renamed, parent.join("Wartburg---Teil-1-2.klappe"));
    assert_eq!(
        Session::open(&renamed).unwrap().project().title,
        "Wartburg · Teil 1/2"
    );
}

#[test]
fn the_same_name_changes_only_the_title() {
    let parent = scratch("rename-same");
    let dir = project(&parent, "Neu.klappe");

    let renamed = rename_project(&dir, "Neu").unwrap().dir;

    assert_eq!(renamed, dir);
    assert_eq!(Session::open(&dir).unwrap().project().title, "Neu");
}

/// A project that does not load is refused before anything changes: the folder keeps its name.
#[test]
fn an_unreadable_project_keeps_its_folder_name() {
    let parent = scratch("rename-unreadable");
    let dir = project(&parent, "film.klappe");
    std::fs::write(dir.join("szenen.toml"), "<<<<<<< HEAD\nkaputt\n").unwrap();

    let refused = rename_project(&dir, "Anders");

    assert!(refused.is_err());
    assert!(dir.is_dir(), "the folder was renamed");
    assert!(!parent.join("Anders.klappe").exists());
}

/// The folder is renamed and its title cannot be saved: the new folder is told in every case.
#[cfg(unix)]
#[test]
fn an_unsaved_title_still_tells_the_new_folder() {
    use std::os::unix::fs::PermissionsExt;

    if !folder_lock_works("probe-unsaved") {
        eprintln!("skipped: locks need a non-root user");
        return;
    }

    let parent = scratch("rename-unsaved");
    let offline = project(&parent, "a.klappe");
    let open = parent.join("b.klappe");
    let mut session = Session::create(&open, "B", klappe_services::Language::German).unwrap();
    let lock =
        |dir: &Path, mode| std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode));
    lock(&offline, 0o555).unwrap();
    lock(&open, 0o555).unwrap();

    let renamed = rename_project(&offline, "Aa").unwrap();
    let kept = session.rename_folder("Bb");
    lock(&parent.join("Aa.klappe"), 0o755).unwrap();
    lock(&parent.join("Bb.klappe"), 0o755).unwrap();
    assert_eq!(renamed.dir, parent.join("Aa.klappe"));
    assert!(renamed.unsaved.is_some());
    assert!(kept.is_err());
    assert_eq!(session.dir(), parent.join("Bb.klappe"));
}

#[test]
fn a_blank_title_is_refused_and_the_project_stays() {
    let dir = project(&scratch("rename-blank"), "film.klappe");
    let title = Session::open(&dir).unwrap().project().title.clone();

    let refused = rename_project(&dir, "  ");

    assert!(matches!(refused, Err(ServiceError::BadValue { .. })));
    assert_eq!(Session::open(&dir).unwrap().project().title, title);
}

/// A folder that cannot be renamed leaves the title as it was, on disk and in the session.
#[cfg(unix)]
#[test]
fn a_failed_rename_keeps_the_title() {
    use std::os::unix::fs::PermissionsExt;

    if !folder_lock_works("probe-rename") {
        eprintln!("skipped: locks need a non-root user");
        return;
    }

    let parent = scratch("rename-fail");
    let dir = project(&parent, "film.klappe");
    let title = Session::open(&dir).unwrap().project().title.clone();
    let mut session = Session::open(&dir).unwrap();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).unwrap();

    let offline = rename_project(&dir, "Anders");
    let open = session.rename_folder("Anders");

    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(offline.is_err());
    assert!(open.is_err());
    assert_eq!(session.project().title, title);
    assert_eq!(session.dir(), dir);
    assert_eq!(Session::open(&dir).unwrap().project().title, title);
}

#[test]
fn a_move_keeps_the_folder_name() {
    let parent = scratch("move");
    let dir = project(&parent, "film.klappe");
    let target = parent.join("anderswo");
    std::fs::create_dir_all(&target).unwrap();

    let moved = move_project(&dir, &target).unwrap();

    assert_eq!(moved, target.join("film.klappe"));
    assert!(!dir.exists());
    assert!(Session::open(&moved).is_ok());
}

#[test]
fn a_move_to_a_taken_name_gets_a_number() {
    let parent = scratch("move-taken");
    let dir = project(&parent, "a/film.klappe");
    let target = parent.join("b");
    project(&target, "film.klappe");

    let moved = move_project(&dir, &target).unwrap();

    assert_eq!(moved, target.join("film (2).klappe"));
    assert!(target.join("film.klappe").is_dir());
}

#[test]
fn a_move_to_the_same_parent_does_nothing() {
    let parent = scratch("move-same");
    let dir = project(&parent, "film.klappe");

    assert_eq!(move_project(&dir, &parent).unwrap(), dir);
    assert!(dir.is_dir());
}

/// "Already there" holds for another way to the same folder too.
#[cfg(unix)]
#[test]
fn a_move_to_the_same_parent_by_a_link_does_nothing() {
    let parent = scratch("move-link-parent");
    let dir = project(&parent.join("echt"), "film.klappe");
    std::os::unix::fs::symlink(parent.join("echt"), parent.join("link")).unwrap();

    assert_eq!(move_project(&dir, &parent.join("link")).unwrap(), dir);
    assert!(dir.is_dir());
    assert!(!parent.join("echt/film (2).klappe").exists());
}

/// The open project saves first, goes on in the new folder, and undo does not bring the old
/// title back.
#[test]
fn the_open_session_follows_a_rename() {
    let parent = scratch("session-rename");
    let dir = project(&parent, "film.klappe");
    let mut session = Session::open(&dir).unwrap();
    session.set_script_text("INT. KELLER - TAG\n\nEin Text.\n");
    session
        .edit_project(klappe_services::ProjectEdit::AddLocation {
            name: "Keller".into(),
            venue: klappe_model::Venue::Indoor,
            width_m: 4.0,
            depth_m: 4.0,
            wall_height_m: 2.5,
            site: None,
        })
        .unwrap();

    assert_eq!(session.rename_folder(" Neu ").unwrap(), Saved::Done);

    assert_eq!(session.dir(), parent.join("Neu.klappe"));
    assert!(!dir.exists());
    assert_eq!(session.project().title, "Neu");
    assert!(!session.is_dirty());
    session.undo();
    assert_eq!(session.project().title, "Neu");
    session.redo();
    assert_eq!(session.project().title, "Neu");
    let reopened = Session::open(session.dir()).unwrap();
    assert_eq!(reopened.project().title, "Neu");
    assert!(reopened
        .project()
        .locations
        .iter()
        .any(|l| l.name == "Keller"));
    assert!(reopened.script_text().contains("Ein Text."));
}

#[test]
fn a_blank_title_leaves_the_open_folder_alone() {
    let parent = scratch("session-blank");
    let dir = project(&parent, "film.klappe");
    let mut session = Session::open(&dir).unwrap();

    assert!(matches!(
        session.rename_folder("  "),
        Err(ServiceError::BadValue { .. })
    ));
    assert_eq!(session.dir(), dir);
}

#[test]
fn the_open_session_follows_a_move() {
    let parent = scratch("session-move");
    let dir = project(&parent, "film.klappe");
    let target = parent.join("anderswo");
    std::fs::create_dir_all(&target).unwrap();
    let mut session = Session::open(&dir).unwrap();
    session.rename_project("Nach dem Umzug").unwrap();

    assert_eq!(session.move_folder(&target).unwrap(), Saved::Done);

    assert_eq!(session.dir(), target.join("film.klappe"));
    assert_eq!(
        Session::open(session.dir()).unwrap().project().title,
        "Nach dem Umzug"
    );
    assert_eq!(session.save(OnOutside::Ask).unwrap(), Saved::Done);
}

/// Trash and archive: the trash is checked in its freedesktop folder (`XDG_DATA_HOME`), so on
/// Linux only.
#[cfg(target_os = "linux")]
mod trash {
    use std::sync::Once;

    use klappe_services::{archive_project, trash_project};

    use super::*;

    const LOCAL_SIGNATURE: [u8; 4] = [0x50, 0x4B, 0x03, 0x04];

    /// Leads the system trash into the tests' own folder, on the same disk as the projects.
    fn own_trash() -> PathBuf {
        static ONCE: Once = Once::new();
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("folder-trash");
        ONCE.call_once(|| {
            let _ = std::fs::remove_dir_all(&home);
            std::env::set_var("XDG_DATA_HOME", &home);
        });

        home.join("Trash/files")
    }

    /// Another file system: the folder is copied and the old one goes to the trash. `/dev/shm`
    /// is a RAM disk, the projects lie on the disk of the build.
    #[test]
    fn a_move_across_disks_copies_and_trashes_the_old_folder() {
        let shm = Path::new("/dev/shm/klappe-folder-test");
        let _ = std::fs::remove_dir_all(shm);
        if std::fs::create_dir_all(shm).is_err() {
            return;
        }
        let trash = own_trash();
        let dir = project(&scratch("move-disks"), "disks.klappe");
        let title = Session::open(&dir).unwrap().project().title.clone();

        let moved = move_project(&dir, shm).unwrap();

        assert_eq!(moved, shm.join("disks.klappe"));
        assert_eq!(Session::open(&moved).unwrap().project().title, title);
        assert!(!dir.exists());
        assert!(trash.join("disks.klappe").is_dir());
        let _ = std::fs::remove_dir_all(shm);
    }

    /// A copy that fails halfway leaves no half folder behind, and the project stays.
    #[test]
    fn a_failed_copy_leaves_no_target() {
        use std::os::unix::fs::PermissionsExt;

        if !file_lock_works("probe-copy") {
            eprintln!("skipped: locks need a non-root user");
            return;
        }

        let shm = Path::new("/dev/shm/klappe-folder-fail");
        let _ = std::fs::remove_dir_all(shm);
        if std::fs::create_dir_all(shm).is_err() {
            return;
        }
        own_trash();
        let dir = project(&scratch("move-fail"), "fail.klappe");
        let locked = dir.join("zzz-locked.txt");
        std::fs::write(&locked, "x").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

        let moved = move_project(&dir, shm);

        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(moved.is_err());
        assert!(!shm.join("fail.klappe").exists(), "half a copy is left");
        assert!(dir.is_dir());
        let _ = std::fs::remove_dir_all(shm);
    }

    /// A target that was there before is not ours to clean up.
    #[test]
    fn a_taken_target_stays_as_it_was() {
        let shm = Path::new("/dev/shm/klappe-folder-taken");
        let _ = std::fs::remove_dir_all(shm);
        let taken = shm.join("taken.klappe");
        if std::fs::create_dir_all(&taken).is_err() {
            return;
        }
        own_trash();
        std::fs::write(taken.join("keep.txt"), "mine").unwrap();
        let dir = project(&scratch("move-taken-target"), "taken.klappe");

        let moved = klappe_store::move_folder(&dir, &taken);

        assert!(moved.is_err());
        assert_eq!(
            std::fs::read_to_string(taken.join("keep.txt")).unwrap(),
            "mine"
        );
        assert!(dir.is_dir());
        let _ = std::fs::remove_dir_all(shm);
    }

    /// A link is copied as a link: one to the parent folder neither loops nor copies the world.
    #[test]
    fn a_link_is_copied_as_a_link() {
        let shm = Path::new("/dev/shm/klappe-folder-link");
        let _ = std::fs::remove_dir_all(shm);
        if std::fs::create_dir_all(shm).is_err() {
            return;
        }
        own_trash();
        let dir = project(&scratch("move-link"), "link.klappe");
        std::os::unix::fs::symlink("..", dir.join("loop")).unwrap();

        let moved = move_project(&dir, shm).unwrap();

        let copy = moved.join("loop");
        assert!(copy.symlink_metadata().unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_link(&copy).unwrap(), Path::new(".."));
        let _ = std::fs::remove_dir_all(shm);
    }

    /// The stored entries of a ZIP written by `zip_files`: name and bytes, in order.
    fn entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
        let u16_at = |at: usize| usize::from(u16::from_le_bytes([zip[at], zip[at + 1]]));
        let u32_at = |at: usize| u32::from_le_bytes(zip[at..at + 4].try_into().unwrap()) as usize;
        let mut found = Vec::new();
        let mut at = 0;
        while zip[at..at + 4] == LOCAL_SIGNATURE {
            let size = u32_at(at + 18);
            let name_at = at + 30;
            let name_len = u16_at(at + 26);
            let data_at = name_at + name_len + u16_at(at + 28);
            let name = String::from_utf8(zip[name_at..name_at + name_len].to_vec()).unwrap();
            found.push((name, zip[data_at..data_at + size].to_vec()));
            at = data_at + size;
        }

        found
    }

    #[test]
    fn trashing_takes_the_folder_away_and_the_trash_has_it() {
        let trash = own_trash();
        let dir = project(&scratch("trash"), "wegdamit.klappe");

        trash_project(&dir).unwrap();

        assert!(!dir.exists());
        assert!(trash.join("wegdamit.klappe/projekt.toml").is_file());
    }

    #[test]
    fn an_archive_holds_every_file_of_the_folder_and_the_folder_goes() {
        let trash = own_trash();
        let parent = scratch("archive");
        let dir = project(&parent, "archiv.klappe");
        std::fs::create_dir_all(dir.join(".sicherung")).unwrap();
        std::fs::write(dir.join(".sicherung/fertig"), b"x").unwrap();
        let want = klappe_store::read_files(&dir).unwrap();

        let zip = archive_project(&dir).unwrap();

        assert_eq!(zip, parent.join("archiv.klappe.zip"));
        assert!(!dir.exists());
        assert!(trash.join("archiv.klappe").is_dir());
        let got = entries(&std::fs::read(&zip).unwrap());
        let want: Vec<_> = want
            .into_iter()
            .map(|(name, bytes)| (format!("archiv.klappe/{name}"), bytes))
            .collect();
        assert!(want.len() > 3);
        assert_eq!(got, want);
    }

    #[test]
    fn a_folder_with_too_many_files_is_refused_and_stays() {
        let trash = own_trash();
        let parent = scratch("archive-big");
        let dir = project(&parent, "gross.klappe");
        let many = dir.join("viele");
        std::fs::create_dir_all(&many).unwrap();
        for n in 0..=u16::MAX {
            std::fs::write(many.join(n.to_string()), b"").unwrap();
        }

        let refused = archive_project(&dir);

        assert!(matches!(
            refused,
            Err(ServiceError::Export(klappe_export::ExportError::ZipTooBig))
        ));
        assert!(dir.join("projekt.toml").is_file());
        assert!(!trash.join("gross.klappe").exists());
        assert!(!parent.join("gross.klappe.zip").exists());
    }

    #[test]
    fn a_taken_archive_name_is_not_overwritten() {
        own_trash();
        let parent = scratch("archive-taken");
        std::fs::write(parent.join("zwei.klappe.zip"), b"old").unwrap();
        let dir = project(&parent, "zwei.klappe");

        let zip = archive_project(&dir).unwrap();

        assert_eq!(zip, parent.join("zwei.klappe (2).zip"));
        assert_eq!(
            std::fs::read(parent.join("zwei.klappe.zip")).unwrap(),
            b"old"
        );
    }
}

/// Another Klappe moved the folder: a save finds it gone and makes no stump under the old name.
#[test]
fn a_save_in_a_folder_that_is_gone_makes_nothing() {
    for on in [OnOutside::Ask, OnOutside::Overwrite] {
        let parent = scratch("save-gone");
        let dir = project(&parent, "film.klappe");
        let mut session = Session::open(&dir).unwrap();
        session.set_script_text("INT. KELLER - TAG\n\nEin Text.\n");
        std::fs::rename(&dir, parent.join("woanders.klappe")).unwrap();

        let saved = session.save(on);
        let script = session.save_script(on);

        assert!(
            matches!(saved, Err(ServiceError::FolderGone(_))),
            "{on:?}: {saved:?}"
        );
        assert!(
            matches!(script, Err(ServiceError::FolderGone(_))),
            "{on:?}: {script:?}"
        );
        assert!(!dir.exists(), "{on:?}: a stump was made");
    }
}

#[test]
fn a_folder_is_named_when_the_rule_would_keep_it() {
    let dir = Path::new("/p/Wartburg-Film (2).klappe");

    assert!(folder_named(dir, " Wartburg Film "));
    assert!(!folder_named(dir, "Wartburg"));
    assert!(!folder_named(
        Path::new("/p/unbenannt-1.klappe"),
        "Wartburg"
    ));
}

/// A project whose folder another program renamed: every way to write into it fails with
/// `FolderGone` and none makes the folder again under the old name.
fn gone(name: &str) -> (Session, PathBuf) {
    let parent = scratch(name);
    let dir = project(&parent, "film.klappe");
    let session = Session::open(&dir).unwrap();

    (session, dir)
}

fn rename_away(dir: &Path) {
    std::fs::rename(dir, dir.with_file_name("woanders.klappe")).unwrap();
}

fn assert_gone<T: std::fmt::Debug>(result: Result<T, ServiceError>, dir: &Path) {
    assert!(
        matches!(result, Err(ServiceError::FolderGone(_))),
        "{result:?}"
    );
    assert!(!dir.exists(), "a stump was made");
}

#[test]
fn a_storyboard_picture_does_not_make_the_folder_again() {
    let (mut session, dir) = gone("gone-image");
    let shot = session.plan().unwrap().shots[0].id.clone();
    let picture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/skizze.png");
    rename_away(&dir);

    assert_gone(session.set_shot_image(&shot, Some(&picture)), &dir);
}

#[test]
fn deleting_a_version_does_not_make_the_folder_again() {
    let (mut session, dir) = gone("gone-version");
    session.set_script_text("INT. KELLER - TAG\n\nEin Text.\n");
    session
        .lock_version(
            "Erste",
            klappe_services::Language::German,
            OnOutside::Overwrite,
        )
        .unwrap();
    let id = session.versions()[0].id.clone();
    rename_away(&dir);

    assert_gone(session.remove_version(&id), &dir);
}

#[test]
fn the_terminals_register_save_does_not_make_the_folder_again() {
    let (mut session, dir) = gone("gone-register");
    rename_away(&dir);

    assert_gone(session.save_register(), &dir);
}

#[test]
fn an_autosave_does_not_make_the_folder_again() {
    let (mut session, dir) = gone("gone-autosave");
    session.set_script_text("INT. KELLER - TAG\n\nEin Text.\n");
    rename_away(&dir);

    assert_gone(session.autosave(), &dir);
}

/// An export into the project (the terminal's `drehbuch.pdf`) is a write into the folder; one
/// to another place stays free.
#[test]
fn a_pdf_into_the_project_does_not_make_the_folder_again() {
    let (mut session, dir) = gone("gone-pdf");
    session.set_script_text("INT. KELLER - TAG\n\nEin Text.\n");
    let print = klappe_services::ScriptPrint {
        scene_numbers: klappe_services::SceneNumbers::Hidden,
        header: klappe_services::HeaderLine::Off,
        language: klappe_services::Language::German,
        revisions: klappe_services::Revisions::Off,
        highlight: Vec::new(),
        notes: PrintNotes::Off,
    };
    rename_away(&dir);

    assert_gone(
        session.export_script_pdf(&dir.join("drehbuch.pdf"), &print),
        &dir,
    );

    let elsewhere = dir.with_file_name("woanders.klappe").join("aussen.pdf");
    assert!(session.export_script_pdf(&elsewhere, &print).is_ok());
}
