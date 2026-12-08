//! The WebDAV sync of a project, against a server of its own (tests/dav_server).
#![allow(clippy::unwrap_used)]

mod dav_server;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Once;

use dav_server::{Dav, APP_PASSWORD, LOGIN_TOKEN};
use klappe_services::{
    move_project, read_konto, remove_konto, write_konto, Abgleich, ConflictKind, HeldReason, Keep,
    Konflikt, Konto, Language, NextcloudLogin, Ordner, ServiceError, SyncSide,
};

const PASSWORD: &str = "geheim";
const FOLDER: &str = "Film";

fn tmp(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sync-{name}"))
}

/// The config folder of the whole test binary: each project has its own state file in it.
fn config() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("XDG_CONFIG_HOME", tmp("config")));
}

struct Fix {
    dav: Dav,
    dir: PathBuf,
    ab: Abgleich,
}

fn fix(name: &str) -> Fix {
    config();
    let dir = tmp(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let dav = Dav::start();
    let konto = Konto::new(&dav.url, "anna");
    let ab = Abgleich::with_roots(&dir, &konto, PASSWORD, &dav.ca).unwrap();
    ab.set_link(FOLDER).unwrap();

    Fix { dav, dir, ab }
}

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn read(dir: &Path, path: &str) -> String {
    fs::read_to_string(dir.join(path)).unwrap()
}

fn remote(path: &str) -> String {
    format!("{FOLDER}/{path}")
}

/// Three files up and a clean second run.
fn synced(name: &str) -> Fix {
    let f = fix(name);
    write(&f.dir, "a.txt", "eins");
    write(&f.dir, "szenen/b.txt", "zwei");
    write(&f.dir, "szenen/c.txt", "drei");
    let first = f.ab.run().unwrap();
    assert_eq!(first.up, 3);

    f
}

/// The conflict copies of `a.txt` here.
fn copies(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.contains(".konflikt-"))
        .collect();
    found.sort();

    found
}

fn conflict(f: &Fix) {
    f.dav.put(&remote("a.txt"), b"fern");
    write(&f.dir, "a.txt", "lokal");
    let run = f.ab.run().unwrap();
    assert_eq!(
        run.conflicts,
        vec![Konflikt {
            path: "a.txt".into(),
            kind: ConflictKind::BothChanged
        }]
    );
}

#[test]
fn the_first_run_sends_everything_and_the_second_nothing() {
    let f = fix("first");
    write(&f.dir, "a.txt", "eins");
    write(&f.dir, "szenen/b.txt", "zwei");
    write(&f.dir, "szenen/c.txt", "drei");

    let first = f.ab.run().unwrap();

    assert_eq!((first.up, first.down, first.deleted), (3, 0, 0));
    assert!(first.conflicts.is_empty() && first.skipped.is_empty());
    assert_eq!(
        f.dav.paths(),
        vec![
            remote("a.txt"),
            remote("szenen/b.txt"),
            remote("szenen/c.txt")
        ]
    );
    assert!(f
        .dav
        .puts()
        .iter()
        .all(|p| p.if_none_match.as_deref() == Some("*")));

    let before = f.dav.requests().len();
    let second = f.ab.run().unwrap();

    assert_eq!((second.up, second.down, second.deleted), (0, 0, 0));
    assert!(second.conflicts.is_empty() && second.skipped.is_empty());
    assert!(f.dav.requests()[before..]
        .iter()
        .all(|r| r.method == "PROPFIND"));
    assert_eq!(f.ab.link().unwrap().as_deref(), Some(FOLDER));
}

#[test]
fn a_change_on_the_server_comes_down_and_one_here_goes_up_with_if_match() {
    let f = synced("changes");

    f.dav.put(&remote("a.txt"), b"neu");
    let down = f.ab.run().unwrap();
    assert_eq!((down.up, down.down), (0, 1));
    assert_eq!(read(&f.dir, "a.txt"), "neu");

    write(&f.dir, "a.txt", "lokal");
    let up = f.ab.run().unwrap();
    assert_eq!((up.up, up.down), (1, 0));
    assert_eq!(f.dav.get(&remote("a.txt")), Some(b"lokal".to_vec()));
    let put = f.dav.puts().pop().unwrap();
    assert!(put.if_match.is_some() && put.if_none_match.is_none());
    assert_eq!(f.ab.run().unwrap().up, 0);
}

#[test]
fn a_file_changed_on_both_sides_is_a_conflict_and_nothing_is_overwritten() {
    let f = synced("conflict");

    conflict(&f);

    assert_eq!(read(&f.dir, "a.txt"), "lokal");
    assert_eq!(f.dav.get(&remote("a.txt")), Some(b"fern".to_vec()));
    assert!(copies(&f.dir).is_empty());
}

#[test]
fn the_same_content_on_both_sides_is_no_conflict() {
    let f = synced("same");

    f.dav.put(&remote("a.txt"), b"gleich");
    write(&f.dir, "a.txt", "gleich");
    let run = f.ab.run().unwrap();

    assert!(run.conflicts.is_empty() && run.skipped.is_empty());
    assert_eq!((run.up, run.down), (0, 0));
    let again = f.ab.run().unwrap();
    assert!(again.conflicts.is_empty());
}

#[test]
fn keeping_mine_sends_my_file_and_keeps_the_servers_as_a_copy() {
    let f = synced("mine");
    conflict(&f);

    f.ab.resolve("a.txt", Keep::Mine).unwrap();

    assert_eq!(f.dav.get(&remote("a.txt")), Some(b"lokal".to_vec()));
    assert_eq!(read(&f.dir, "a.txt"), "lokal");
    let found = copies(&f.dir);
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("a.konflikt-") && found[0].ends_with(".txt"));
    assert_eq!(read(&f.dir, &found[0]), "fern");

    let run = f.ab.run().unwrap();
    assert!(run.conflicts.is_empty() && run.skipped.is_empty());
    assert_eq!((run.up, run.down), (0, 0));
    assert!(f.dav.paths().iter().all(|p| !p.contains(".konflikt-")));
}

#[test]
fn keeping_theirs_takes_the_servers_file_and_keeps_mine_as_a_copy() {
    let f = synced("theirs");
    conflict(&f);

    f.ab.resolve("a.txt", Keep::Theirs).unwrap();

    assert_eq!(read(&f.dir, "a.txt"), "fern");
    assert_eq!(f.dav.get(&remote("a.txt")), Some(b"fern".to_vec()));
    let found = copies(&f.dir);
    assert_eq!(found.len(), 1);
    assert_eq!(read(&f.dir, &found[0]), "lokal");

    let run = f.ab.run().unwrap();
    assert!(run.conflicts.is_empty() && run.skipped.is_empty());
    assert_eq!((run.up, run.down), (0, 0));
}

#[test]
fn resolving_a_path_that_is_no_conflict_fails() {
    let f = synced("noconflict");

    let result = f.ab.resolve("a.txt", Keep::Mine);

    assert!(matches!(result, Err(ServiceError::Sync(_))));
}

#[test]
fn deleted_on_one_side_and_changed_on_the_other_is_settled_by_the_choice() {
    let f = synced("deleted");
    fs::remove_file(f.dir.join("a.txt")).unwrap();
    f.dav.put(&remote("a.txt"), b"fern");
    let run = f.ab.run().unwrap();
    assert_eq!(run.conflicts[0].kind, ConflictKind::DeletedHereChangedThere);

    f.ab.resolve("a.txt", Keep::Theirs).unwrap();
    assert_eq!(read(&f.dir, "a.txt"), "fern");

    write(&f.dir, "szenen/b.txt", "lokal");
    f.dav.remove(&remote("szenen/b.txt"));
    let run = f.ab.run().unwrap();
    assert_eq!(run.conflicts[0].kind, ConflictKind::ChangedHereDeletedThere);

    f.ab.resolve("szenen/b.txt", Keep::Mine).unwrap();
    assert_eq!(f.dav.get(&remote("szenen/b.txt")), Some(b"lokal".to_vec()));
    assert!(f.ab.run().unwrap().conflicts.is_empty());
}

/// D-73: whichever side is kept, the other version stays beside it as a copy.
#[test]
fn keeping_my_delete_keeps_the_servers_change_as_a_copy() {
    let f = synced("keep-delete");
    fs::remove_file(f.dir.join("a.txt")).unwrap();
    f.dav.put(&remote("a.txt"), b"fern geaendert");
    assert_eq!(
        f.ab.run().unwrap().conflicts[0].kind,
        ConflictKind::DeletedHereChangedThere
    );

    f.ab.resolve("a.txt", Keep::Mine).unwrap();

    assert_eq!(f.dav.get(&remote("a.txt")), None);
    let kept = copies(&f.dir);
    assert_eq!(kept.len(), 1, "the server's changed version is lost");
    assert_eq!(read(&f.dir, &kept[0]), "fern geaendert");
}

#[test]
fn an_empty_server_holds_the_plan_and_confirm_deletes_here() {
    let f = synced("held");
    for path in ["a.txt", "szenen/b.txt", "szenen/c.txt"] {
        f.dav.remove(&remote(path));
    }

    let run = f.ab.run().unwrap();

    let held = run.held.as_ref().unwrap();
    assert_eq!(held.reason, HeldReason::SideEmpty(SyncSide::There));
    assert_eq!(held.steps.len(), 3);
    assert_eq!((run.up, run.down, run.deleted), (0, 0, 0));
    assert_eq!(read(&f.dir, "a.txt"), "eins");
    assert_eq!(f.ab.run().unwrap().held.unwrap().steps.len(), 3);

    let done = f.ab.confirm(&run).unwrap();

    assert_eq!(done.deleted, 3);
    assert!(done.skipped.is_empty());
    assert!(!f.dir.join("a.txt").exists());
    assert!(!f.dir.join("szenen/b.txt").exists());
}

#[test]
fn confirm_leaves_a_file_that_changed_since_the_hold() {
    let f = synced("held-changed");
    for path in ["a.txt", "szenen/b.txt", "szenen/c.txt"] {
        f.dav.remove(&remote(path));
    }
    let run = f.ab.run().unwrap();
    write(&f.dir, "a.txt", "inzwischen geaendert");

    let done = f.ab.confirm(&run).unwrap();

    assert_eq!(done.deleted, 2);
    assert_eq!(done.skipped, vec!["a.txt".to_string()]);
    assert_eq!(read(&f.dir, "a.txt"), "inzwischen geaendert");
}

#[test]
fn a_file_changed_during_the_run_is_skipped_and_kept_for_the_next() {
    let f = synced("race");
    write(&f.dir, "a.txt", "lokal");
    f.dav.fail_next_put(&remote("a.txt"));

    let run = f.ab.run().unwrap();

    assert_eq!(run.up, 0);
    assert_eq!(run.skipped, vec!["a.txt".to_string()]);
    assert_eq!(f.dav.get(&remote("a.txt")), Some(b"eins".to_vec()));
    let next = f.ab.run().unwrap();
    assert_eq!(next.up, 1);
    assert!(next.skipped.is_empty());
}

#[test]
fn an_upload_without_an_etag_in_the_answer_is_recorded_from_a_listing() {
    let f = fix("no-etag");
    f.dav.no_put_etag();
    write(&f.dir, "a.txt", "eins");

    let run = f.ab.run().unwrap();

    assert_eq!(run.up, 1);
    assert!(run.skipped.is_empty());
    let before = f.dav.puts().len();
    let again = f.ab.run().unwrap();
    assert_eq!((again.up, again.down), (0, 0));
    assert_eq!(f.dav.puts().len(), before);
}

/// A name that could leave the project, or one Windows reserves, is left out of the server's
/// listing: never written, and the other files still sync.
#[test]
fn a_name_that_leaves_the_project_is_not_written() {
    for raw in ["..", "..%5Cx", "a%5Cb.txt", "C%3Ax.txt"] {
        let f = fix("evil");
        f.dav.put(&remote("gut.txt"), b"gut");
        f.dav.inject(FOLDER, raw);

        let run = f.ab.run().unwrap();

        assert_eq!(run.down, 1, "{raw}");
        assert_eq!(read(&f.dir, "gut.txt"), "gut");
        let outside = f.dir.parent().unwrap();
        assert!(!outside.join("x").exists() && !outside.join("a\\b.txt").exists());
        assert!(!f.dir.join("a\\b.txt").exists());
    }
}

/// A file renamed on the server to a name Klappe leaves out (`a: neu.txt`) looks deleted
/// there: the run must not delete it here, and tells which name it left out.
#[test]
fn a_file_renamed_to_a_left_out_name_is_not_deleted_here() {
    let f = synced("umbenannt");
    f.ab.run().unwrap();
    f.dav.remove(&remote("a.txt"));
    f.dav.inject(FOLDER, "a%3A%20neu.txt");

    let run = f.ab.run().unwrap();

    assert_eq!(
        read(&f.dir, "a.txt"),
        "eins",
        "deleted although only left out"
    );
    assert_eq!(run.deleted, 0);
    assert_eq!(run.left_out, vec!["a: neu.txt".to_string()]);
}

/// A held run names what it left out too: the plan it shows may hold deletes that are not
/// carried out while names are left out.
#[test]
fn a_held_run_names_the_left_out_names() {
    let f = synced("gehalten");
    f.ab.run().unwrap();
    f.dav.remove(&remote("szenen/b.txt"));
    f.dav.remove(&remote("szenen/c.txt"));
    f.dav.inject(FOLDER, "sz%3Aenen");

    let run = f.ab.run().unwrap();

    assert!(run.held.is_some());
    assert_eq!(run.left_out, vec!["sz:enen".to_string()]);
}

#[test]
fn hidden_names_on_the_server_are_neither_listed_nor_fetched() {
    let f = fix("hidden-server");
    f.dav.put(&remote(".versteckt"), b"x");
    f.dav.put(&remote(".git/HEAD"), b"x");
    f.dav.put(&remote("gut.txt"), b"gut");

    let run = f.ab.run().unwrap();

    assert_eq!(run.down, 1);
    assert!(!f.dir.join(".versteckt").exists() && !f.dir.join(".git").exists());
}

#[test]
fn hidden_folders_are_never_sent() {
    let f = fix("hidden");
    write(&f.dir, "a.txt", "eins");
    write(&f.dir, ".sicherung/x.txt", "x");
    write(&f.dir, ".git/HEAD", "x");
    write(&f.dir, ".abgleich/y", "x");
    write(&f.dir, ".sperre", "x");

    let run = f.ab.run().unwrap();

    assert_eq!(run.up, 1);
    assert_eq!(f.dav.paths(), vec![remote("a.txt")]);
}

const COPY_NAME: &str = "a.konflikt-2026-12-06-143005.txt";

#[test]
fn never_synced_names_stay_here_and_there_and_a_plain_file_goes_both_ways() {
    let f = fix("never");
    for path in [
        ".git/HEAD",
        ".abgleich/y",
        ".versteckt.txt",
        ".x/inner.txt",
        COPY_NAME,
    ] {
        write(&f.dir, path, "hier");
        f.dav.put(&remote(path), b"dort");
    }
    write(&f.dir, "hier.txt", "hier");
    f.dav.put(&remote("dort.txt"), b"dort");

    let run = f.ab.run().unwrap();

    assert_eq!((run.up, run.down), (1, 1));
    assert!(run.conflicts.is_empty());
    assert_eq!(read(&f.dir, COPY_NAME), "hier");
    assert_eq!(read(&f.dir, ".x/inner.txt"), "hier");
    assert_eq!(f.dav.get(&remote("hier.txt")), Some(b"hier".to_vec()));
    assert_eq!(f.dav.get(&remote(COPY_NAME)), Some(b"dort".to_vec()));
    assert_eq!(f.dav.get(&remote(".x/inner.txt")), Some(b"dort".to_vec()));
    assert_eq!(read(&f.dir, "dort.txt"), "dort");
}

#[test]
fn an_unlinked_project_does_not_run_and_a_link_can_be_dropped() {
    let f = fix("unlink");
    assert_eq!(f.ab.link().unwrap().as_deref(), Some(FOLDER));

    f.ab.unlink().unwrap();

    assert_eq!(f.ab.link().unwrap(), None);
    assert!(matches!(f.ab.run(), Err(ServiceError::Sync(_))));
}

#[test]
fn folders_are_listed_made_and_checked() {
    let f = fix("folders");
    f.dav.put("Alpha/x.txt", b"x");

    f.ab.make_folder("Beta/Tief").unwrap();

    f.ab.check().unwrap();
    assert_eq!(
        f.ab.folders("").unwrap(),
        vec![ordner("Alpha", "Alpha"), ordner("Beta", "Beta")]
    );
    assert_eq!(
        f.ab.folders("Beta").unwrap(),
        vec![ordner("Tief", "Beta/Tief")]
    );
    assert!(f.ab.folders("Gibtsnicht").unwrap().is_empty());
}

fn ordner(name: &str, path: &str) -> Ordner {
    Ordner {
        name: name.to_string(),
        path: path.to_string(),
    }
}

#[test]
fn folder_paths_come_from_the_listing() {
    let f = fix("folder-paths");
    f.ab.make_folder("Beta/Tief").unwrap();

    let beta = &f.ab.folders("").unwrap()[0];
    assert_eq!(Abgleich::child_path("", "Beta"), beta.path);
    let tief = &f.ab.folders(&beta.path).unwrap()[0];
    assert_eq!(Abgleich::child_path(&beta.path, "Tief"), tief.path);
}

#[test]
fn the_parent_folder_is_the_path_without_its_last_name() {
    assert_eq!(Abgleich::parent_path("Filme/A/B"), "Filme/A");
    assert_eq!(Abgleich::parent_path("Filme"), "");
    assert_eq!(Abgleich::parent_path(""), "");
    assert_eq!(Abgleich::parent_path("Filme/A/"), "Filme/A");
    assert_eq!(Abgleich::parent_path("A/"), "A");
    assert_eq!(Abgleich::parent_path("/Filme/A"), "/Filme");
    assert_eq!(Abgleich::parent_path("Filme//A"), "Filme/");
}

#[test]
fn the_account_is_named_by_user_and_host() {
    let url = "https://cloud.example:8443/remote.php/dav/files/anna/";

    assert_eq!(Konto::new(url, "anna").label(), "anna@cloud.example:8443");
    assert_eq!(
        Konto::new("https://cloud.example/dav/", "bo").label(),
        "bo@cloud.example"
    );
    assert_eq!(
        Konto::new("cloud.example/dav", "bo").label(),
        "bo@cloud.example"
    );
}

#[test]
fn a_linked_folder_with_a_blank_in_its_name_comes_back_as_set() {
    let f = fix("blank");
    f.dav.put("Mein Film/x.txt", b"x");

    f.ab.set_link("/Mein Film/").unwrap();

    assert_eq!(f.ab.link().unwrap().as_deref(), Some("Mein Film"));
    assert_eq!(f.ab.run().unwrap().down, 1);
}

/// `%` is a plain character in a folder name: `a%20b` and `x%2Fy` stay one folder each.
#[test]
fn a_linked_folder_with_a_percent_sign_comes_back_as_set() {
    let f = fix("percent");

    for name in ["a%20b", "x%2Fy", "100%"] {
        f.ab.set_link(name).unwrap();
        assert_eq!(f.ab.link().unwrap().as_deref(), Some(name));
    }
}

/// What a linked folder's name holds survives the state's address: blank, umlaut, `#`, `+`,
/// `%`, a folder in a folder, and slashes at the edge.
#[test]
fn a_linked_folder_comes_back_with_any_character_and_a_depth() {
    let f = fix("characters");
    let cases = [
        ("Mein Film", "Mein Film"),
        ("Ärger ü", "Ärger ü"),
        ("a#b", "a#b"),
        ("a+b", "a+b"),
        ("a%zzb", "a%zzb"),
        ("Alpha/Beta/Gamma", "Alpha/Beta/Gamma"),
        ("//Alpha//Beta/", "Alpha/Beta"),
    ];

    for (set, back) in cases {
        f.ab.set_link(set).unwrap();
        assert_eq!(f.ab.link().unwrap().as_deref(), Some(back), "{set}");
    }
}

/// The same project on the same server under two spellings of the account's address is one link.
#[test]
fn a_link_set_under_another_spelling_of_the_account_is_still_found() {
    let f = fix("spelling");
    f.ab.set_link("Film").unwrap();
    let spelled = f.dav.url.replace("localhost", "LOCALHOST");
    let konto = Konto::new(spelled.trim_end_matches('/'), "anna");

    let other = Abgleich::with_roots(&f.dir, &konto, PASSWORD, &f.dav.ca).unwrap();

    assert_eq!(other.link().unwrap().as_deref(), Some("Film"));
}

/// The walk over the server's tree: a folder in a folder, names that are left out at each
/// level (with their path), hidden names neither entered nor listed.
#[test]
fn the_server_is_walked_to_every_depth_and_left_out_names_keep_their_path() {
    let f = fix("walk");
    f.dav.put(&remote("a.txt"), b"a");
    f.dav.put(&remote("Szene 1/b.txt"), b"b");
    f.dav.put(&remote("Szene 1/Take 2/c.txt"), b"c");
    f.dav.put(&remote(".git/HEAD"), b"x");
    f.dav.put(&remote("Szene 1/.versteckt/d.txt"), b"d");
    f.dav.inject(FOLDER, "x%3Ay");
    f.dav.inject(&remote("Szene 1/Take 2"), "z%3Az");

    let run = f.ab.run().unwrap();

    assert_eq!(run.down, 3);
    assert_eq!(read(&f.dir, "Szene 1/Take 2/c.txt"), "c");
    let mut left_out = run.left_out;
    left_out.sort();
    assert_eq!(left_out, vec!["Szene 1/Take 2/z:z", "x:y"]);
    assert!(!f.dir.join(".git").exists());
}

#[test]
fn a_missing_server_folder_is_made_by_the_first_run() {
    let f = fix("made");
    f.ab.set_link("Neu/Film").unwrap();
    write(&f.dir, "a.txt", "eins");

    let run = f.ab.run().unwrap();

    assert_eq!(run.up, 1);
    assert_eq!(f.dav.paths(), vec!["Neu/Film/a.txt".to_string()]);
}

#[test]
fn a_refused_login_has_its_own_text() {
    let f = fix("login");
    f.dav.refuse_login();

    let error = f.ab.check().unwrap_err();

    let german = klappe_services::error_text(Language::German, &error);
    let english = klappe_services::error_text(Language::English, &error);
    assert!(german.starts_with("Anmeldung abgelehnt"), "{german}");
    assert!(english.starts_with("Login refused"), "{english}");
    assert!(matches!(f.ab.run(), Err(ServiceError::Sync(_))));
}

#[test]
fn an_error_text_holds_no_password() {
    let f = fix("network");
    let konto = Konto::new("https://localhost:1/dav/", "anna");
    let nowhere = Abgleich::with_roots(&f.dir, &konto, PASSWORD, &f.dav.ca).unwrap();

    let error = nowhere.check().unwrap_err();

    let text = klappe_services::error_text(Language::German, &error);
    assert!(!text.contains(PASSWORD) && !format!("{error:?}").contains(PASSWORD));
}

#[test]
fn no_debug_output_shows_the_password_or_the_login_token() {
    let f = fix("debug");
    let shown = format!("{:?}", f.ab);
    assert!(!shown.contains(PASSWORD), "{shown}");

    let login = NextcloudLogin::with_roots(&f.dav.base, &f.dav.ca).unwrap();
    assert_eq!(login.browser_url(), format!("{}/login/flow", f.dav.base));
    assert!(login.poll().unwrap().is_none());
    f.dav.grant();
    let (konto, password) = login.poll().unwrap().unwrap();

    assert_eq!(password, APP_PASSWORD);
    assert_eq!(konto.user, "anna");
    assert_eq!(
        konto.url,
        format!("{}/remote.php/dav/files/anna/", f.dav.base)
    );
    let shown = format!("{login:?}");
    assert!(
        !shown.contains(LOGIN_TOKEN) && !shown.contains(APP_PASSWORD),
        "{shown}"
    );
}

/// D-73, owner 06.12.: an account per project, not per machine; kept outside the project.
#[test]
fn each_project_keeps_its_own_account_without_a_password() {
    let f = fix("konto-a");
    let g = fix("konto-b");
    let anna = Konto::new("https://cloud.example/remote.php/dav/files/anna/", "anna");

    write_konto(&f.dir, &anna).unwrap();

    assert_eq!(read_konto(&f.dir).unwrap(), Some(anna));
    assert_eq!(read_konto(&g.dir).unwrap(), None);
    let kept: Vec<String> = fs::read_dir(tmp("config").join("klappe/abgleich"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(".konto.yaml"))
        .map(|p| fs::read_to_string(p).unwrap())
        .filter(|t| t.contains("anna"))
        .collect();
    assert!(!kept.is_empty());
    assert!(kept.iter().all(|t| !t.to_lowercase().contains("password")));
    assert!(!fs::read_dir(&f.dir).unwrap().any(|e| e
        .unwrap()
        .file_name()
        .to_string_lossy()
        .contains("konto")));
}

/// The account and the link follow the project when its folder moves or is renamed (D-67).
#[test]
fn account_and_link_follow_a_moved_folder() {
    let f = fix("folgt");
    let konto = Konto::new(&f.dav.url, "anna");
    write_konto(&f.dir, &konto).unwrap();
    let parent = tmp("folgt-ziel");
    let _ = fs::remove_dir_all(&parent);
    fs::create_dir_all(&parent).unwrap();

    let moved = move_project(&f.dir, &parent).unwrap();

    assert_eq!(read_konto(&moved).unwrap(), Some(konto.clone()));
    let ab = Abgleich::with_roots(&moved, &konto, PASSWORD, &f.dav.ca).unwrap();
    assert_eq!(ab.link().unwrap().as_deref(), Some(FOLDER));
}

#[test]
fn removing_the_account_unlinks_the_project() {
    let f = fix("konto-weg");
    let konto = Konto::new(&f.dav.url, "anna");
    write_konto(&f.dir, &konto).unwrap();

    remove_konto(&f.dir).unwrap();

    assert_eq!(read_konto(&f.dir).unwrap(), None);
    assert_eq!(f.ab.link().unwrap(), None);
}

/// D-73 (3): the keystore entry is the project's own, so signing out of one project cannot
/// take the password of another on the same account.
#[test]
fn two_projects_on_one_account_have_their_own_key() {
    let url = "https://cloud.example/remote.php/dav/files/anna/".to_string();
    let a = Konto::new(&url, "anna");
    let b = Konto::new(&url, "anna");

    assert_ne!(a.key(), b.key());
}

#[test]
fn the_key_stays_when_the_project_moves() {
    let f = fix("schluessel");
    let konto = Konto::new(&f.dav.url, "anna");
    write_konto(&f.dir, &konto).unwrap();
    let parent = tmp("schluessel-ziel");
    let _ = fs::remove_dir_all(&parent);
    fs::create_dir_all(&parent).unwrap();

    let moved = move_project(&f.dir, &parent).unwrap();

    assert_eq!(read_konto(&moved).unwrap().unwrap().key(), konto.key());
}

/// E-19: the phones' files in `unterwegs/vfx/` only come down; Klappe puts its own file and
/// never writes or deletes another device's file on the server.
#[test]
fn the_files_of_other_devices_in_unterwegs_only_come_down() {
    const PHONE: &str = "unterwegs/vfx/0000000a.yaml";
    const MEDIUM: &str = "unterwegs/vfx/medien/0000000a/x.jpg";
    const OWN: &str = "unterwegs/vfx/0000000b.yaml";
    let f = synced("unterwegs");

    f.dav.put(&remote(PHONE), b"schema: 8\nprojects: []\n");
    f.dav.put(&remote(MEDIUM), b"jpg");
    let first = f.ab.run().unwrap();
    assert_eq!((first.up, first.down), (0, 2));
    assert_eq!(read(&f.dir, PHONE), "schema: 8\nprojects: []\n");

    // Klappe writes its own file; the phone writes its own again.
    write(&f.dir, OWN, "schema: 8\nprojects: []\n");
    f.dav
        .put(&remote(PHONE), b"schema: 8\nprojects: []\n# neu\n");
    let second = f.ab.run().unwrap();
    assert_eq!((second.up, second.down, second.deleted), (1, 1, 0));
    assert_eq!(
        f.dav.get(&remote(OWN)),
        Some(b"schema: 8\nprojects: []\n".to_vec())
    );

    let puts: Vec<String> = f.dav.puts().into_iter().map(|r| r.path).collect();
    for other in [PHONE, MEDIUM] {
        assert!(puts.iter().all(|p| !p.ends_with(other)), "{puts:?}");
    }
    let deletes = f
        .dav
        .requests()
        .into_iter()
        .filter(|r| r.method == "DELETE")
        .count();
    assert_eq!(deletes, 0);
    assert_eq!(f.ab.run().unwrap().up, 0);
}
