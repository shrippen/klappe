//! Locked versions of the screenplay and the revision against the last one (DB-40 to DB-44).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_services::{
    Draft, Laid, Language, OnOutside, RevisionColor, Revisions, Saved, SceneNumbering, ScenePlace,
    SceneStatus, ScriptPrint, ServiceError, Session,
};

const VERSIONS_FILE: &str = "drehbuch/fassungen.toml";

fn scene(head: &str, tag: &str) -> String {
    let mut s = format!("INT. {head} – TAG\n\n");
    for i in 1..=4 {
        s.push_str(&format!("{tag} geht durch den Raum und tut Ding {i}.\n\n"));
    }
    s
}

fn book(scenes: &[(&str, &str)]) -> String {
    scenes.iter().map(|(h, t)| scene(h, t)).collect()
}

const THREE: [(&str, &str); 3] = [("SAAL", "Alpha"), ("KÜCHE", "Beta"), ("HOF", "Gamma")];

/// An empty project (automatic numbering, English) holding `text`.
fn session(name: &str, text: &str) -> (PathBuf, Session) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::create(&dir, "Nachtwache", Language::English).unwrap();
    s.set_script_text(text);

    (dir, s)
}

fn lock(s: &mut Session, name: &str) {
    let saved = s
        .lock_version(name, Language::English, OnOutside::Ask)
        .unwrap();
    assert_eq!(saved, Saved::Done);
}

fn read(dir: &Path, file: &str) -> String {
    std::fs::read_to_string(dir.join(file)).unwrap()
}

#[test]
fn locking_saves_numbers_and_keeps_the_text() {
    let (dir, mut s) = session("versions-lock", &book(&THREE));

    lock(&mut s, "  Drehfassung ");

    // Saved like Ctrl+S: the numbers are in the file, and are locked now.
    let saved = read(&dir, "drehbuch.fountain");
    assert!(saved.contains("#1#") && saved.contains("#3#"), "{saved}");
    assert_eq!(s.project().script.scene_numbering, SceneNumbering::Locked);
    // `locked` is the default of `projekt.toml`, so the file says nothing but "not automatic".
    assert!(!read(&dir, "projekt.toml").contains("automatic"));

    let [version] = s.versions() else {
        panic!("one version expected");
    };
    assert_eq!(version.name, "Drehfassung");
    assert_eq!(version.color, RevisionColor::White);
    assert!(klappe_model::is_version_date(&version.date));
    assert_eq!(
        read(&dir, &format!("drehbuch/fassungen/{}.fountain", version.id)),
        saved
    );
    assert!(read(&dir, VERSIONS_FILE).contains("farbe = \"white\""));

    // The pages were laid out, and the next session knows the version.
    assert_eq!(s.script_pages().map(|p| p.pages), Some(1));
    let id = version.id.clone();
    assert_eq!(Session::open(&dir).unwrap().versions()[0].id, id);
}

#[test]
fn the_colours_follow_the_order_of_locking() {
    let (_, mut s) = session("versions-colours", &book(&THREE));

    for name in ["Eins", "Zwei", "Drei"] {
        lock(&mut s, name);
    }

    let colours: Vec<RevisionColor> = s.versions().iter().map(|v| v.color).collect();
    assert_eq!(
        colours,
        vec![
            RevisionColor::White,
            RevisionColor::Blue,
            RevisionColor::Pink
        ]
    );
}

/// The revision's colour is the one after the last version's; none before the first.
#[test]
fn the_revision_colour_is_the_one_after_the_last_version() {
    let (_, mut s) = session("versions-revision-colour", &book(&THREE));
    assert_eq!(s.revision_color(), None);

    lock(&mut s, "Eins");
    assert_eq!(s.revision_color(), Some(RevisionColor::Blue));

    lock(&mut s, "Zwei");
    assert_eq!(s.revision_color(), Some(RevisionColor::Pink));
}

#[test]
fn an_empty_or_used_name_is_refused_and_nothing_is_written() {
    let (dir, mut s) = session("versions-names", &book(&THREE));

    let empty = s.lock_version("  ", Language::English, OnOutside::Ask);
    assert!(matches!(empty, Err(ServiceError::EmptyVersionName)));
    assert!(!dir.join("drehbuch").exists());

    lock(&mut s, "Drehfassung");
    let used = s.lock_version("drehfassung", Language::English, OnOutside::Ask);
    assert!(matches!(used, Err(ServiceError::NameTaken(_))));
    assert_eq!(s.versions().len(), 1);
}

#[test]
fn a_book_without_text_cannot_be_locked() {
    let (_, mut s) = session("versions-empty", "  \n");

    let locked = s.lock_version("Leer", Language::English, OnOutside::Ask);

    assert!(matches!(locked, Err(ServiceError::NoScript)));
}

#[test]
fn a_conflict_locks_nothing() {
    let (dir, mut s) = session("versions-conflict", &book(&THREE));
    s.save(OnOutside::Ask).unwrap();
    s.set_script_text(&book(&THREE[..2]));
    std::fs::write(dir.join("drehbuch.fountain"), book(&THREE[1..])).unwrap();

    let saved = s
        .lock_version("Drehfassung", Language::English, OnOutside::Ask)
        .unwrap();

    assert_eq!(saved, Saved::Conflict);
    assert!(s.versions().is_empty());
    assert!(!dir.join(VERSIONS_FILE).exists());
    assert_eq!(
        s.project().script.scene_numbering,
        SceneNumbering::Automatic
    );
}

/// The pages of the last version are kept (DB-34); without it the next layout is a new one.
#[test]
fn deleting_the_last_version_frees_the_pages() {
    let (_dir, mut s) = session("versions-delete-pages", &book(&THREE));
    lock(&mut s, "Eins");
    s.paginate(Language::English);
    assert_eq!(s.paginate_if_changed(Language::English), Laid::Kept);
    let id = s.versions()[0].id.clone();

    s.remove_version(&id).unwrap();

    assert_eq!(s.paginate_if_changed(Language::English), Laid::Anew);
}

#[test]
fn a_version_can_be_deleted() {
    let (dir, mut s) = session("versions-delete", &book(&THREE));
    lock(&mut s, "Eins");
    lock(&mut s, "Zwei");
    let id = s.versions()[0].id.clone();

    s.remove_version(&id).unwrap();

    assert_eq!(s.versions().len(), 1);
    assert_eq!(s.versions()[0].name, "Zwei");
    assert!(!dir
        .join(format!("drehbuch/fassungen/{id}.fountain"))
        .exists());
    assert!(!read(&dir, VERSIONS_FILE).contains(&id));
    assert!(matches!(
        s.remove_version(&id),
        Err(ServiceError::NoVersion(_))
    ));
}

#[test]
fn a_broken_list_does_not_open() {
    let (dir, mut s) = session("versions-broken", &book(&THREE));
    lock(&mut s, "Eins");
    drop(s);

    std::fs::write(dir.join(VERSIONS_FILE), "<<<<<<< HEAD\n").unwrap();

    assert!(Session::open(&dir).is_err());
}

#[test]
fn the_revision_tells_new_and_changed_scenes() {
    let (_, mut s) = session("versions-revision", &book(&THREE));
    assert!(matches!(s.revision(), Err(ServiceError::NoVersions)));
    lock(&mut s, "Drehfassung");

    // A scene at the start and the kitchen's first line changed.
    let text = s.script_text().to_owned();
    let changed = text.replace("Beta geht durch den Raum und tut Ding 1.", "Beta schläft.");
    let new = format!("{}{}", scene("NEU", "Delta"), changed);
    s.set_script_text(&new);

    let revision = s.revision().unwrap();
    let kinds: Vec<SceneStatus> = revision.scenes.iter().map(|d| d.status).collect();
    assert_eq!(
        kinds,
        vec![
            SceneStatus::New,
            SceneStatus::Same,
            SceneStatus::Changed,
            SceneStatus::Same
        ]
    );
    assert!(revision.scenes.iter().all(|d| d.place == ScenePlace::Kept));

    // Against the version by id is the same.
    let id = s.versions()[0].id.clone();
    let direct = s
        .compare_drafts(&Draft::Version(id.clone()), &Draft::Current)
        .unwrap();
    assert_eq!(direct, revision);
    assert!(matches!(
        s.compare_drafts(&Draft::Version("nope".into()), &Draft::Current),
        Err(ServiceError::NoVersion(_))
    ));

    // Two versions compare with each other.
    lock(&mut s, "Nachdreh");
    let id2 = s.versions()[1].id.clone();
    let between = s
        .compare_drafts(&Draft::Version(id), &Draft::Version(id2))
        .unwrap();
    let statuses =
        |c: &klappe_services::Comparison| c.scenes.iter().map(|d| d.status).collect::<Vec<_>>();
    assert_eq!(statuses(&between), statuses(&revision));
    assert!(s
        .revision()
        .unwrap()
        .scenes
        .iter()
        .all(|d| d.status == SceneStatus::Same));
}

fn base_print() -> ScriptPrint {
    ScriptPrint {
        revisions: Revisions::On,
        ..Default::default()
    }
}

fn pdf_of(s: &mut Session, name: &str, print: &ScriptPrint) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    s.export_script_pdf(&path, print).unwrap();

    String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned()
}

#[test]
fn the_pdf_marks_changed_lines_only_with_a_locked_version() {
    let (_, mut s) = session("versions-pdf", &book(&THREE));

    // No version yet: no marks, no header.
    let pdf = pdf_of(&mut s, "versions-pdf-none.pdf", &base_print());
    assert!(
        !pdf.contains("(*) Tj") && !pdf.contains("(**) Tj") && !pdf.contains("Revision"),
        "{pdf}"
    );

    lock(&mut s, "Drehfassung");
    let text = s
        .script_text()
        .replace("Beta geht durch den Raum und tut Ding 2.", "Beta schläft.");
    s.set_script_text(&text);

    // The second version would be blue: its mark is `**`.
    let pdf = pdf_of(&mut s, "versions-pdf-on.pdf", &base_print());
    assert_eq!(pdf.matches("(**) Tj").count(), 1, "{pdf}");
    assert_eq!(pdf.matches("(*) Tj").count(), 0, "{pdf}");
    assert!(pdf.contains("(Blue Revision"), "{pdf}");

    let off = ScriptPrint {
        revisions: Revisions::Off,
        ..base_print()
    };
    let pdf = pdf_of(&mut s, "versions-pdf-off.pdf", &off);
    assert!(
        !pdf.contains("(*) Tj") && !pdf.contains("(**) Tj") && !pdf.contains("Revision"),
        "{pdf}"
    );
}

#[test]
fn the_next_colour_follows_the_last_version_even_after_a_delete() {
    let (_, mut s) = session("versions-after-delete", &book(&THREE));
    lock(&mut s, "Eins");
    lock(&mut s, "Zwei");
    let first = s.versions()[0].id.clone();
    s.remove_version(&first).unwrap();

    lock(&mut s, "Drei");

    let colours: Vec<RevisionColor> = s.versions().iter().map(|v| v.color).collect();
    assert_eq!(colours, vec![RevisionColor::Blue, RevisionColor::Pink]);

    // The header names the colour after the last one: yellow.
    let pdf = pdf_of(&mut s, "versions-after-delete.pdf", &base_print());
    assert!(pdf.contains("(Yellow Revision"), "{pdf}");
}

/// The project view counts the locked versions, for the dialog that offers the revision marks.
#[test]
fn the_project_view_counts_the_versions() {
    let (_dir, mut s) = session("versions-count", &book(&THREE));
    assert_eq!(s.overview().script_versions.len(), 0);

    lock(&mut s, "Drehfassung");
    assert_eq!(s.overview().script_versions.len(), 1);
}

/// The revisions report is ready only once a version is locked; the others always.
#[test]
fn the_revisions_report_is_ready_with_a_version() {
    let (_dir, mut s) = session("versions-report-ready", &book(&THREE));
    assert!(!s.overview().reports_ready.contains(&"revisionen"));
    assert!(s.overview().reports_ready.contains(&"szenen"));

    lock(&mut s, "Drehfassung");
    assert!(s.overview().reports_ready.contains(&"revisionen"));
}

/// A second session on the folder of `s`: a terminal or another computer beside the window.
fn beside(dir: &Path) -> Session {
    Session::open(dir).unwrap()
}

fn names(s: &Session) -> Vec<&str> {
    s.versions().iter().map(|v| v.name.as_str()).collect()
}

fn colours(s: &Session) -> Vec<RevisionColor> {
    s.versions().iter().map(|v| v.color).collect()
}

/// #671: the list is read again before a lock, not written from memory.
#[test]
fn a_lock_keeps_the_version_another_session_locked() {
    let (dir, mut a) = session("versions-two-lock", &book(&THREE));
    lock(&mut a, "White");
    let mut b = beside(&dir);

    lock(&mut b, "Outside");
    lock(&mut a, "Window");

    let disk = beside(&dir);
    assert_eq!(names(&disk), ["White", "Outside", "Window"]);
    assert_eq!(names(&a), ["White", "Outside", "Window"]);
    assert_eq!(
        colours(&disk),
        [
            RevisionColor::White,
            RevisionColor::Blue,
            RevisionColor::Pink
        ]
    );
}

#[test]
fn a_delete_keeps_the_version_another_session_locked() {
    let (dir, mut a) = session("versions-two-delete", &book(&THREE));
    lock(&mut a, "Eins");
    let mut b = beside(&dir);
    lock(&mut b, "Zwei");

    let first = a.versions()[0].id.clone();
    a.remove_version(&first).unwrap();

    assert_eq!(names(&beside(&dir)), ["Zwei"]);
    assert_eq!(names(&a), ["Zwei"]);
}

#[test]
fn a_version_deleted_elsewhere_does_not_come_back() {
    let (dir, mut a) = session("versions-two-back", &book(&THREE));
    lock(&mut a, "Eins");
    lock(&mut a, "Zwei");
    let mut b = beside(&dir);
    let first = b.versions()[0].id.clone();
    b.remove_version(&first).unwrap();

    lock(&mut a, "Drei");

    assert_eq!(names(&beside(&dir)), ["Zwei", "Drei"]);
    assert!(matches!(
        a.remove_version(&first),
        Err(ServiceError::NoVersion(_))
    ));
}

#[test]
fn a_name_locked_elsewhere_is_used() {
    let (dir, mut a) = session("versions-two-name", &book(&THREE));
    lock(&mut a, "Eins");
    lock(&mut beside(&dir), "Zwei");

    let used = a.lock_version("zwei", Language::English, OnOutside::Ask);

    assert!(matches!(used, Err(ServiceError::NameTaken(_))));
}

/// The list counts as changed outside like the other files, also a deletion.
#[test]
fn the_check_takes_the_list_another_session_wrote() {
    let (dir, mut a) = session("versions-two-check", &book(&THREE));
    lock(&mut a, "Eins");
    let mut b = beside(&dir);

    lock(&mut b, "Zwei");
    let found = a.check().unwrap();

    assert!(found.taken.iter().any(|f| f.name == VERSIONS_FILE));
    assert!(found.both.is_empty());
    assert_eq!(names(&a), ["Eins", "Zwei"]);
    assert_eq!(a.revision_color(), Some(RevisionColor::Pink));

    let second = b.versions()[1].id.clone();
    b.remove_version(&second).unwrap();
    a.check().unwrap();

    assert_eq!(names(&a), ["Eins"]);
    assert!(a
        .compare_drafts(&Draft::Version(second), &Draft::Current)
        .is_err());
}

/// The list is session-owned: a save neither writes nor removes it, and unsaved work and its
/// undo stay when only the list changed outside.
#[test]
fn a_save_leaves_the_list_of_another_session() {
    let (dir, mut a) = session("versions-two-save", &book(&THREE));
    a.save(OnOutside::Ask).unwrap();
    a.rename_project("Morgenwache").unwrap();
    lock(&mut beside(&dir), "Outside");
    let written = read(&dir, VERSIONS_FILE);

    a.check().unwrap();
    assert!(a.can_undo());
    a.save(OnOutside::Overwrite).unwrap();

    assert_eq!(read(&dir, VERSIONS_FILE), written);
}

/// Two computers locked blue each and the lists were merged: both stay, with their colour (it
/// is on the printed pages), and the next one follows the last of the list.
#[test]
fn two_versions_of_one_colour_both_stay() {
    let (dir, mut a) = session("versions-two-colour", &book(&THREE));
    lock(&mut a, "Eins");
    lock(&mut a, "Hier");
    let list = read(&dir, VERSIONS_FILE);
    let start = list.rfind("[[fassung]]").unwrap();
    let id = a.versions()[1].id.clone();
    let there = list[start..]
        .replace(&id, "zzzzzzzz")
        .replace("\"Hier\"", "\"Dort\"");
    std::fs::write(dir.join(VERSIONS_FILE), format!("{list}\n{there}")).unwrap();

    lock(&mut a, "Danach");

    assert_eq!(names(&a), ["Eins", "Hier", "Dort", "Danach"]);
    assert_eq!(
        colours(&a),
        [
            RevisionColor::White,
            RevisionColor::Blue,
            RevisionColor::Blue,
            RevisionColor::Pink
        ]
    );
}

/// Enough text for some pages.
fn long_book() -> String {
    book(&THREE).repeat(12)
}

fn labels(s: &Session, at: usize) -> Vec<&str> {
    s.versions()[at]
        .pages
        .iter()
        .map(|p| p.label.as_str())
        .collect()
}

#[test]
fn a_save_after_a_lock_leaves_nothing_to_find() {
    let (_dir, mut s) = session("versions-saved-quiet", &book(&THREE));
    lock(&mut s, "Eins");
    s.save(OnOutside::Ask).unwrap();
    s.rename_project("Morgenwache").unwrap();
    s.set_script_text(&format!("{}{}", s.script_text(), scene("NEU", "Delta")));

    let found = s.check().unwrap();

    assert!(found.taken.is_empty(), "{:?}", found.taken);
    assert!(s.can_undo());
}

/// The list deleted outside is noticed after a save, also in a renamed or moved folder.
#[test]
fn a_list_deleted_after_a_save_is_noticed() {
    type Step = fn(&mut Session, &Path);
    let steps: [(&str, Step); 4] = [
        ("save", |s, _| {
            s.save(OnOutside::Ask).unwrap();
        }),
        ("overwrite", |s, _| {
            s.save(OnOutside::Overwrite).unwrap();
        }),
        ("rename", |s, _| {
            s.rename_folder("Umbenannt").unwrap();
        }),
        ("move", |s, root| {
            let parent = root.join("anderswo");
            std::fs::create_dir_all(&parent).unwrap();
            s.move_folder(&parent).unwrap();
        }),
    ];

    for (name, step) in steps {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("versions-gone-{name}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut s = Session::create(&root.join("buch.klappe"), "Buch", Language::English).unwrap();
        s.set_script_text(&book(&THREE));
        lock(&mut s, "Eins");
        step(&mut s, &root);

        std::fs::remove_file(s.dir().join(VERSIONS_FILE)).unwrap();
        let found = s.check().unwrap();

        assert!(
            found.taken.iter().any(|f| f.name == VERSIONS_FILE),
            "{name}"
        );
        assert!(s.versions().is_empty(), "{name}");
    }
}

#[test]
fn a_lock_after_the_list_is_deleted_counts_the_pages_anew() {
    let (dir, mut s) = session("versions-gone-pages", &book(&THREE));
    lock(&mut s, "Eins");
    s.set_script_text(&long_book());
    s.save(OnOutside::Ask).unwrap();

    std::fs::remove_file(dir.join(VERSIONS_FILE)).unwrap();
    lock(&mut s, "Neu");

    let pages = labels(&s, 0);
    assert!(pages.len() > 1, "{pages:?}");
    assert!(pages.iter().all(|p| p.parse::<u32>().is_ok()), "{pages:?}");
}

/// Only the list changed: nothing else is read, so undo and typed text stay.
#[test]
fn a_new_list_alone_keeps_undo_and_an_unsaved_scene() {
    let (dir, mut a) = session("versions-list-alone", &book(&THREE));
    lock(&mut a, "Eins");
    a.rename_project("Morgenwache").unwrap();
    let typed = format!("{}{}", a.script_text(), scene("NEU", "Delta"));
    a.set_script_text(&typed);
    lock(&mut beside(&dir), "Zwei");
    let project = a.project().clone();

    let found = a.check().unwrap();

    let taken: Vec<&str> = found.taken.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(taken, [VERSIONS_FILE]);
    assert_eq!(names(&a), ["Eins", "Zwei"]);
    assert_eq!(a.script_text(), typed);
    assert!(a.is_dirty());
    // The register is as it was, so nothing was aligned; the rename is still the step to undo.
    assert_eq!(a.project(), &project);
    assert_eq!(a.check().unwrap(), Default::default());
    a.undo();
    assert_eq!(a.project().title, "Nachtwache");
}

/// The print dialog follows `edits`; the list alone is no unsaved work.
#[test]
fn a_new_list_moves_the_edits_and_nothing_else() {
    let (dir, mut a) = session("versions-edits", &book(&THREE));
    lock(&mut a, "Eins");
    a.rename_project("Morgenwache").unwrap();
    a.save(OnOutside::Ask).unwrap();
    let before = a.edits();

    a.check().unwrap();
    assert_eq!(a.edits(), before);

    lock(&mut beside(&dir), "Zwei");
    a.check().unwrap();

    assert_ne!(a.edits(), before);
    assert!(!a.is_dirty());
    assert!(a.can_undo());
}

/// The overview is what the window compares to read the list again.
#[test]
fn the_overview_tells_one_version_from_another() {
    let (dir, mut a) = session("versions-overview-ids", &book(&THREE));
    lock(&mut a, "Eins");
    lock(&mut a, "Zwei");
    let before = a.overview().script_versions;

    let mut b = beside(&dir);
    let second = b.versions()[1].id.clone();
    b.remove_version(&second).unwrap();
    lock(&mut b, "Zwei neu");
    a.check().unwrap();

    assert_ne!(a.overview().script_versions, before);
}

/// A version renamed outside (by hand, through Git) is another overview as well.
#[test]
fn the_overview_tells_a_renamed_version() {
    let (dir, mut a) = session("versions-overview-name", &book(&THREE));
    lock(&mut a, "Eins");
    let before = a.overview().script_versions;

    let list = dir.join("drehbuch/fassungen.toml");
    let text = std::fs::read_to_string(&list).unwrap();
    assert!(text.contains("Eins"));
    std::fs::write(&list, text.replace("Eins", "Anders")).unwrap();
    a.check().unwrap();

    assert_ne!(a.overview().script_versions, before);
}

/// A check that fails over another file takes nothing, and tells the list once it works.
#[test]
fn a_failed_check_takes_no_list() {
    for broken in ["projekt.toml", "orte.toml"] {
        let (dir, mut a) = session(&format!("versions-half-{broken}"), &book(&THREE));
        lock(&mut a, "Eins");
        lock(&mut beside(&dir), "Zwei");
        let sound = std::fs::read_to_string(dir.join(broken)).ok();
        std::fs::write(dir.join(broken), "<<<<<<< HEAD\n").unwrap();

        assert!(a.check().is_err(), "{broken}");
        assert_eq!(names(&a), ["Eins"], "{broken}");

        match sound {
            Some(text) => std::fs::write(dir.join(broken), text).unwrap(),
            None => std::fs::remove_file(dir.join(broken)).unwrap(),
        }
        let found = a.check().unwrap();

        assert!(
            found.taken.iter().any(|f| f.name == VERSIONS_FILE),
            "{broken}"
        );
        assert_eq!(names(&a), ["Eins", "Zwei"], "{broken}");
    }
}

/// Overwrite answers for the files both changed, never for one only the other side wrote.
#[test]
fn an_overwrite_after_a_failed_check_keeps_the_other_text() {
    let (dir, mut a) = session("versions-overwrite-broken", &book(&THREE));
    lock(&mut a, "Eins");
    a.rename_project("Morgenwache").unwrap();
    let theirs = format!(
        "{}{}",
        read(&dir, "drehbuch.fountain"),
        scene("NEU", "Delta")
    );
    std::fs::write(dir.join("drehbuch.fountain"), &theirs).unwrap();
    std::fs::write(dir.join(VERSIONS_FILE), "<<<<<<< HEAD\n").unwrap();

    assert!(a.save(OnOutside::Overwrite).is_err());
    assert_eq!(read(&dir, "drehbuch.fountain"), theirs);

    // A broken list alone stops no overwrite.
    std::fs::write(dir.join("drehbuch.fountain"), a.script_text()).unwrap();
    assert_eq!(a.save(OnOutside::Overwrite).unwrap(), Saved::Done);
}
