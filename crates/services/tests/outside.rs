//! Changes made outside the session, in the project folder (two sessions on one folder).
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use klappe_model::FigureColor;
use klappe_services::{BackupState, OnOutside, ProjectEdit, Saved, ServiceError, Session};
use klappe_store::FileKind;

const SCRIPT_FILE: &str = "drehbuch.fountain";
const PROJECT_FILE: &str = "projekt.toml";
const SCENE_FILE: &str = "szenen/m4djbtj6.json";
const ADDED_LINE: &str = "Ein Satz, den das Fenster nicht kennt.\n";
const OUTSIDE_PLAN: &str = "Plan von draussen";

/// A copy of the example to write to.
fn copy(name: &str) -> PathBuf {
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

    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&example, &dir);
    dir
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap()
}

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).unwrap();
}

/// What another program does to the screenplay.
fn append_line(dir: &Path) -> String {
    let text = format!("{}{ADDED_LINE}", read(dir, SCRIPT_FILE));
    write(dir, SCRIPT_FILE, &text);

    text
}

/// What another program does to the plans of the example's scene.
fn rename_plan_outside(dir: &Path) {
    let scene = read(dir, SCENE_FILE).replace("\"Plan A\"", &format!("\"{OUTSIDE_PLAN}\""));
    write(dir, SCENE_FILE, &scene);
}

#[test]
fn a_save_keeps_the_script_another_session_saved() {
    let dir = copy("outside-script-kept");
    let mut terminal = Session::open(&dir).unwrap();
    let mut window = Session::open(&dir).unwrap();

    let text = format!("{}{ADDED_LINE}", terminal.script_text());
    terminal.set_script_text(&text);
    terminal
        .save_script(klappe_services::OnOutside::Overwrite)
        .unwrap();

    window.add_plan("Plan B").unwrap();
    window.save(OnOutside::Ask).unwrap();

    let on_disk = read(&dir, SCRIPT_FILE);
    assert!(
        on_disk.contains(ADDED_LINE),
        "the window's save lost the text"
    );
}

#[test]
fn an_outside_change_without_own_work_is_taken_silently() {
    let dir = copy("outside-silent");
    let mut s = Session::open(&dir).unwrap();
    let scene = s.scene().map(|c| c.id.clone());
    let plan = s.plan().map(|p| p.id.clone());

    let text = append_line(&dir);
    let found = s.check().unwrap();

    assert_eq!(found.taken.len(), 1);
    assert_eq!(found.taken[0].kind, FileKind::Script);
    assert!(found.both.is_empty());
    assert_eq!(s.script_text(), text);
    assert!(!s.can_undo() && !s.can_redo());
    assert!(!s.is_dirty());
    assert_eq!(s.scene().map(|c| c.id.clone()), scene);
    assert_eq!(s.plan().map(|p| p.id.clone()), plan);
    // Nothing is left to find.
    assert_eq!(s.check().unwrap(), Default::default());
}

#[test]
fn an_outside_script_and_an_own_plan_are_both_kept_without_a_question() {
    let dir = copy("outside-both-files");
    let mut s = Session::open(&dir).unwrap();
    s.add_plan("Plan B").unwrap();

    let text = append_line(&dir);
    let saved = s.save(OnOutside::Ask).unwrap();

    assert_eq!(saved, Saved::Done);
    assert_eq!(read(&dir, SCRIPT_FILE), text);
    assert!(read(&dir, SCENE_FILE).contains("Plan B"));
    assert_eq!(s.script_text(), text);
    assert!(!s.is_dirty());
}

/// An own plan edit and an outside one of the same scene file.
fn conflict(name: &str) -> (PathBuf, Session) {
    let dir = copy(name);
    let mut s = Session::open(&dir).unwrap();
    s.add_plan("Plan B").unwrap();
    rename_plan_outside(&dir);

    (dir, s)
}

#[test]
fn a_file_both_changed_is_a_conflict_and_nothing_is_written() {
    let (dir, mut s) = conflict("outside-conflict");
    let outside = read(&dir, SCENE_FILE);

    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Conflict);

    assert_eq!(read(&dir, SCENE_FILE), outside);
    assert_eq!(s.outside().len(), 1);
    assert_eq!(s.outside()[0].kind, FileKind::Scene);
    assert_eq!(s.outside()[0].name, SCENE_FILE);
    assert!(s.is_dirty());
}

#[test]
fn overwrite_writes_the_session_s_version() {
    let (dir, mut s) = conflict("outside-overwrite");

    assert_eq!(s.save(OnOutside::Overwrite).unwrap(), Saved::Done);

    let scene = read(&dir, SCENE_FILE);
    assert!(scene.contains("Plan B"));
    assert!(!scene.contains(OUTSIDE_PLAN));
    assert!(s.outside().is_empty());
    assert_eq!(s.check().unwrap(), Default::default());
}

#[test]
fn reload_drops_the_own_changes_and_takes_the_folder() {
    let (dir, mut s) = conflict("outside-reload");
    s.save(OnOutside::Ask).unwrap();

    s.reload().unwrap();

    let names: Vec<_> = s
        .scene()
        .unwrap()
        .plans
        .iter()
        .map(|p| p.name.clone())
        .collect();
    assert_eq!(names, [OUTSIDE_PLAN]);
    assert!(!s.is_dirty());
    assert!(!s.can_undo());
    assert!(s.outside().is_empty());
    assert!(read(&dir, SCENE_FILE).contains(OUTSIDE_PLAN));
}

#[test]
fn a_scene_file_made_outside_survives_a_save() {
    let dir = copy("outside-new-scene");
    let mut s = Session::open(&dir).unwrap();
    s.add_plan("Plan B").unwrap();

    let scene = read(&dir, SCENE_FILE).replace("m4djbtj6", "neu");
    write(&dir, "szenen/neu.json", &scene);
    s.save(OnOutside::Ask).unwrap();

    assert!(dir.join("szenen/neu.json").exists());
    assert!(s.project().scenes.iter().any(|c| c.id == "neu"));
}

#[test]
fn a_scene_the_session_deleted_is_gone_after_a_save() {
    let dir = copy("outside-deleted-scene");
    let mut s = Session::open(&dir).unwrap();
    s.edit_project(ProjectEdit::RemoveScene {
        id: "m4djbtj6".into(),
    })
    .unwrap();

    s.save(OnOutside::Ask).unwrap();

    assert!(!dir.join(SCENE_FILE).exists());
}

#[test]
fn normalising_a_hand_formatted_file_is_no_own_change() {
    let dir = copy("outside-normalised");
    let original = read(&dir, PROJECT_FILE);
    write(&dir, PROJECT_FILE, &format!("# von Hand\n{original}"));
    let mut s = Session::open(&dir).unwrap();
    assert!(!s.is_dirty());

    write(
        &dir,
        PROJECT_FILE,
        &format!(
            "# von Hand, anders\n{}",
            original.replace("Die Wartburg-Szene", "Von draussen")
        ),
    );
    let found = s.check().unwrap();

    assert_eq!(found.taken.len(), 1);
    assert_eq!(found.taken[0].kind, FileKind::Project);
    assert!(found.both.is_empty());
}

#[test]
fn a_broken_outside_file_is_an_error_and_changes_nothing() {
    let dir = copy("outside-broken");
    let good = read(&dir, PROJECT_FILE);
    let mut s = Session::open(&dir).unwrap();
    s.add_plan("Plan B").unwrap();
    let before = s.project().clone();

    write(&dir, PROJECT_FILE, "title = [");
    append_line(&dir);

    assert!(s.check().is_err());
    assert_eq!(*s.project(), before);
    assert!(!s.script_text().contains(ADDED_LINE));
    assert!(s.save(OnOutside::Ask).is_err());
    assert_eq!(read(&dir, PROJECT_FILE), "title = [");

    assert_eq!(s.save(OnOutside::Overwrite).unwrap(), Saved::Done);
    assert_eq!(read(&dir, PROJECT_FILE), good);
}

type Writer = fn(&mut Session) -> Result<(), ServiceError>;

/// The two writers of the whole register: after an answer, and after its undo or redo.
const REGISTER_WRITERS: [(&str, Writer); 2] = [
    ("register", Session::save_register),
    ("answer", Session::save_answer),
];

/// A `check` that fails takes nothing over: a register changed outside must not be written
/// whole from the session, one that stayed may be.
#[test]
fn an_answer_writes_over_no_register_that_was_not_taken_over() {
    let people = "[[person]]\nid = \"p1\"\nname = \"Ines\"\nagency = \"Nordlicht\"\n";
    for (writer, write_register) in REGISTER_WRITERS {
        for (case, people) in [("texts", Some(people)), ("contacts", None)] {
            let dir = copy(&format!("outside-register-{writer}-{case}"));
            let mut s = Session::open(&dir).unwrap();
            write(&dir, "kontakte.toml", "[[kaputt");
            if let Some(people) = people {
                write(&dir, "personen.toml", people);
            }
            write_register(&mut s).unwrap();
            let entry =
                "\n[[szene]]\nid = \"zzzz1111\"\nnumber = \"9\"\nheading = \"INT. DRAUSSEN\"\n";
            let outside = read(&dir, "szenen.toml") + entry;
            write(&dir, "szenen.toml", &outside);

            let written = write_register(&mut s);

            assert!(written.is_err(), "{writer} {case}: {written:?}");
            assert_eq!(read(&dir, "szenen.toml"), outside, "{writer} {case}");
            std::fs::remove_file(dir.join("kontakte.toml")).unwrap();
            write_register(&mut s).unwrap();
            assert!(read(&dir, "szenen.toml").contains("DRAUSSEN"));
        }
    }
}

#[test]
fn keep_contd_after_an_outside_header_change_keeps_both() {
    let dir = copy("outside-contd");
    let mut s = Session::open(&dir).unwrap();

    let header = read(&dir, PROJECT_FILE).replace("Die Wartburg-Szene", "Von draussen");
    write(&dir, PROJECT_FILE, &header);
    s.keep_contd(true).unwrap();

    assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Done);
    let on_disk = read(&dir, PROJECT_FILE);
    assert!(on_disk.contains("Von draussen"), "{on_disk}");
    assert!(on_disk.contains("contd_after_action = true"), "{on_disk}");
}

#[test]
fn the_partial_writers_leave_nothing_for_a_check_to_find() {
    let dir = copy("outside-writers-quiet");
    let mut s = Session::open(&dir).unwrap();

    s.keep_contd(true).unwrap();
    assert_eq!(s.check().unwrap(), Default::default());

    s.set_scene_numbering(klappe_services::SceneNumbering::Locked, 5)
        .unwrap();
    assert_eq!(s.check().unwrap(), Default::default());

    s.save_register().unwrap();
    assert_eq!(s.check().unwrap(), Default::default());

    let text = format!("{}{ADDED_LINE}", s.script_text());
    s.set_script_text(&text);
    assert_eq!(s.save_script(OnOutside::Ask).unwrap(), Saved::Done);
    assert_eq!(s.check().unwrap(), Default::default());
}

#[test]
fn a_script_both_changed_asks_in_save_script_too() {
    let dir = copy("outside-script-conflict");
    let mut s = Session::open(&dir).unwrap();
    let text = format!("{}Eigene Zeile.\n", s.script_text());
    s.set_script_text(&text);

    let outside = append_line(&dir);

    assert_eq!(s.save_script(OnOutside::Ask).unwrap(), Saved::Conflict);
    assert_eq!(read(&dir, SCRIPT_FILE), outside);
    assert_eq!(s.save_script(OnOutside::Overwrite).unwrap(), Saved::Done);
    assert_eq!(read(&dir, SCRIPT_FILE), text);
}

#[test]
fn reload_keeps_a_backup_nobody_answered() {
    let dir = copy("outside-reload-backup");
    let mut a = Session::open(&dir).unwrap();
    a.set_script_text("INT. A - TAG\n\nUngespeichert.\n");
    a.autosave().unwrap();
    drop(a);

    let mut b = Session::open(&dir).unwrap();
    assert_eq!(*b.backup(), BackupState::Found);
    b.add_plan("Plan B").unwrap();
    rename_plan_outside(&dir);
    assert_eq!(b.save(OnOutside::Ask).unwrap(), Saved::Conflict);

    b.reload().unwrap();

    assert!(dir.join(".sicherung").exists());
    assert_eq!(*b.backup(), BackupState::Found);
}

const REPLACED_DIR: &str = ".verdraengt";
const BROKEN: &str = "title = [";

/// The folders below `.verdraengt/`, sorted.
fn set_asides(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir.join(REPLACED_DIR)) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    found.sort();

    found
}

/// Every file below `dir` by its name, with its bytes.
fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    klappe_store::read_files(dir).unwrap()
}

/// The one folder a save set aside, as names and bytes.
fn kept(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let folders = set_asides(dir);
    assert_eq!(folders.len(), 1, "{folders:?}");

    files(&folders[0])
}

fn entry(name: &str, text: &str) -> (String, Vec<u8>) {
    (name.to_owned(), text.as_bytes().to_vec())
}

#[test]
fn overwrite_keeps_a_broken_file_and_one_changed_only_outside() {
    let dir = copy("outside-kept-broken");
    let mut s = Session::open(&dir).unwrap();
    write(&dir, PROJECT_FILE, BROKEN);
    let script = append_line(&dir);

    assert_eq!(s.save(OnOutside::Overwrite).unwrap(), Saved::Done);

    assert_eq!(
        kept(&dir),
        [entry(SCRIPT_FILE, &script), entry(PROJECT_FILE, BROKEN)]
    );
}

#[test]
fn overwrite_keeps_the_outside_version_of_a_file_both_changed() {
    let (dir, mut s) = conflict("outside-kept-both");
    let outside = read(&dir, SCENE_FILE);

    s.save(OnOutside::Overwrite).unwrap();

    assert_eq!(kept(&dir), [entry(SCENE_FILE, &outside)]);
    assert!(read(&dir, SCENE_FILE).contains("Plan B"));
}

#[test]
fn overwrite_keeps_a_file_it_removes() {
    let dir = copy("outside-kept-removed");
    let mut s = Session::open(&dir).unwrap();
    let scene = read(&dir, SCENE_FILE).replace("m4djbtj6", "neu");
    write(&dir, "szenen/neu.json", &scene);
    write(&dir, "szenen.toml", "[[kaputt");

    s.save(OnOutside::Overwrite).unwrap();

    assert!(!dir.join("szenen/neu.json").exists());
    assert_eq!(
        kept(&dir),
        [
            entry("szenen.toml", "[[kaputt"),
            entry("szenen/neu.json", &scene)
        ]
    );
}

#[test]
fn a_save_with_nothing_changed_outside_sets_nothing_aside() {
    let dir = copy("outside-kept-nothing");
    let mut s = Session::open(&dir).unwrap();

    s.add_plan("Plan B").unwrap();
    s.save(OnOutside::Ask).unwrap();
    s.add_plan("Plan C").unwrap();
    s.save(OnOutside::Overwrite).unwrap();
    // Taken over, so nothing of it is lost.
    append_line(&dir);
    s.save(OnOutside::Overwrite).unwrap();

    assert!(!dir.join(REPLACED_DIR).exists());
}

#[test]
fn a_second_overwrite_leaves_the_first_copies() {
    let (dir, mut s) = conflict("outside-kept-twice");
    let first = read(&dir, SCENE_FILE);
    s.save(OnOutside::Overwrite).unwrap();

    s.add_plan("Plan C").unwrap();
    let second = read(&dir, SCENE_FILE).replace("\"Plan B\"", "\"Plan D\"");
    write(&dir, SCENE_FILE, &second);
    s.save(OnOutside::Overwrite).unwrap();

    let copies: Vec<_> = set_asides(&dir).iter().flat_map(|f| files(f)).collect();
    assert_eq!(
        copies,
        [entry(SCENE_FILE, &first), entry(SCENE_FILE, &second)]
    );
}

#[test]
fn a_failed_set_aside_writes_nothing() {
    let dir = copy("outside-kept-fails");
    let mut s = Session::open(&dir).unwrap();
    // A new speaker and place: a save writes `figuren.toml` and `orte.toml` ahead of the rest.
    let text = format!(
        "{}\nINT. LEUCHTTURM - TAG\n\nBERTHOLDA\nHallo.\n",
        s.script_text()
    );
    s.set_script_text(&text);
    write(&dir, PROJECT_FILE, BROKEN);
    write(&dir, REPLACED_DIR, "im Weg");
    let before = files(&dir);

    assert!(s.save(OnOutside::Overwrite).is_err());

    assert_eq!(files(&dir), before);
    assert!(s.is_dirty());
    assert_eq!(s.script_text(), text);

    std::fs::remove_file(dir.join(REPLACED_DIR)).unwrap();
    s.save(OnOutside::Overwrite).unwrap();
    assert!(read(&dir, "figuren.toml").contains("Bertholda"));
    assert_eq!(kept(&dir), [entry(PROJECT_FILE, BROKEN)]);
}

#[test]
fn set_aside_copies_are_no_part_of_the_project() {
    let (dir, mut s) = conflict("outside-kept-apart");
    s.save(OnOutside::Overwrite).unwrap();
    assert!(!set_asides(&dir).is_empty());

    let tree = klappe_store::read_tree(&dir).unwrap();
    assert!(tree.keys().all(|n| !n.starts_with(REPLACED_DIR)));
    let synced = klappe_store::sync_files(&dir).unwrap();
    assert!(synced.iter().all(|f| !f.path.starts_with(REPLACED_DIR)));

    let mut again = Session::open(&dir).unwrap();
    assert_eq!(*again.backup(), BackupState::None);
    assert!(!again.is_dirty());
    assert_eq!(again.check().unwrap(), Default::default());
}

const FIGURES_FILE: &str = "figuren.toml";
const SHEET_FILE: &str = "breakdown/szenen/m4djbtj6.toml";

/// Whether `check` ran before the save, as the window does it.
const CHECKS: [(&str, bool); 2] = [("checked", true), ("unchecked", false)];

fn add_klara(s: &mut Session) {
    s.edit_project(ProjectEdit::AddCharacter {
        name: "Klara".into(),
        short: "K".into(),
        color: FigureColor::Cyan,
        group: None,
        size_m: None,
    })
    .unwrap();
}

fn check_and_overwrite(s: &mut Session, checked: bool) {
    if checked {
        s.check().unwrap();
    }
    s.save(OnOutside::Overwrite).unwrap();
}

/// Whether some folder of `.verdraengt/` holds `name` with exactly `text`.
fn set_aside_holds(dir: &Path, name: &str, text: &str) -> bool {
    set_asides(dir)
        .iter()
        .any(|folder| files(folder).contains(&entry(name, text)))
}

/// `load` leaves a sheet without its scene out, so the session never holds it.
#[test]
fn overwrite_keeps_the_sheet_of_a_scene_the_session_deleted() {
    for (case, checked) in CHECKS {
        let dir = copy(&format!("outside-kept-sheet-{case}"));
        let mut s = Session::open(&dir).unwrap();
        s.edit_project(ProjectEdit::RemoveScene {
            id: "m4djbtj6".into(),
        })
        .unwrap();
        std::fs::create_dir_all(dir.join("breakdown/szenen")).unwrap();
        let sheet = "note = \"von draussen\"\n";
        write(&dir, SHEET_FILE, sheet);
        rename_plan_outside(&dir);

        check_and_overwrite(&mut s, checked);

        assert!(set_aside_holds(&dir, SHEET_FILE, sheet), "{case}");
    }
}

/// The figure rule refuses a second figure of one name, so the session never holds it.
#[test]
fn overwrite_keeps_a_second_figure_of_the_same_name() {
    for (case, checked) in CHECKS {
        let dir = copy(&format!("outside-kept-figure-{case}"));
        let mut s = Session::open(&dir).unwrap();
        add_klara(&mut s);
        let figures = read(&dir, FIGURES_FILE)
            + "\n[[figur]]\nid = \"klara-aussen\"\nname = \"Klara\"\nshort = \"A\"\n\
               color = \"red\"\naliases = [\"DIE ALTE\"]\n";
        write(&dir, FIGURES_FILE, &figures);
        rename_plan_outside(&dir);

        check_and_overwrite(&mut s, checked);

        assert!(set_aside_holds(&dir, FIGURES_FILE, &figures), "{case}");
    }
}

/// `check` writes `figuren.toml` itself for the new speaker, before the save.
#[test]
fn the_copy_of_the_figures_is_the_outside_one() {
    for (case, checked) in CHECKS {
        let dir = copy(&format!("outside-kept-comment-{case}"));
        let mut s = Session::open(&dir).unwrap();
        // Every character stays one of the book: only then are new speakers made characters.
        s.edit_project(ProjectEdit::EditCharacter {
            id: "burgvogt".into(),
            name: "Burgvogt".into(),
            short: "B".into(),
            color: FigureColor::Red,
            group: None,
            size_m: None,
            aliases: None,
        })
        .unwrap();
        let figures = read(&dir, FIGURES_FILE).replacen("\"purple\"", "\"cyan\"", 1);
        let figures = format!("# Notiz von Hand\n{figures}");
        write(&dir, FIGURES_FILE, &figures);
        let script = read(&dir, SCRIPT_FILE) + "\nINT. LEUCHTTURM - TAG\n\nBERTHOLDA\nHallo.\n";
        write(&dir, SCRIPT_FILE, &script);

        check_and_overwrite(&mut s, checked);

        assert!(set_aside_holds(&dir, FIGURES_FILE, &figures), "{case}");
    }
}

#[test]
fn a_full_save_and_a_reload_forget_the_outside_versions() {
    for case in ["save", "reload"] {
        let dir = copy(&format!("outside-kept-forgotten-{case}"));
        let mut s = Session::open(&dir).unwrap();
        // Hand formatted: taken over, and written another way by the next encoding.
        let header = format!("# von Hand\n{}", read(&dir, PROJECT_FILE));
        write(&dir, PROJECT_FILE, &header);
        s.check().unwrap();
        match case {
            "save" => assert_eq!(s.save(OnOutside::Ask).unwrap(), Saved::Done),
            _ => s.reload().unwrap(),
        }

        s.add_plan("Plan B").unwrap();
        s.save(OnOutside::Overwrite).unwrap();

        assert!(set_asides(&dir).is_empty(), "{case}");
    }
}

/// One file of every kind changed outside: each outside byte is on disk or set aside after
/// an overwrite.
#[test]
fn overwrite_loses_no_outside_bytes_of_any_kind() {
    const COMMENT: &str = "# draussen\n";
    let files_of_each_kind = [
        "projekt.toml",
        "figuren.toml",
        "bibliothek.toml",
        "vorlagen.toml",
        "drehorte/saengersaal.toml",
        "szenen.toml",
        SCENE_FILE,
        "breakdown/elemente.toml",
        "breakdown/looks.toml",
        SHEET_FILE,
        "personen.toml",
        "kontakte.toml",
        "drehplan/aa.toml",
        SCRIPT_FILE,
        "drehbuch/fassungen.toml",
    ];

    for (at, name) in files_of_each_kind.into_iter().enumerate() {
        assert!(klappe_store::kind_of(name).is_some(), "{name}");
        let dir = copy(&format!("outside-kept-kind-{at}"));
        let mut s = Session::open(&dir).unwrap();
        let old = std::fs::read_to_string(dir.join(name)).unwrap_or_default();
        let text = match name {
            SCENE_FILE => old.replace("\"Plan A\"", &format!("\"{OUTSIDE_PLAN}\"")),
            SCRIPT_FILE => old + ADDED_LINE,
            "drehplan/aa.toml" => format!("{COMMENT}id = \"aa\"\nname = \"A\"\n"),
            // Files that must name their list.
            "bibliothek.toml" => format!("{COMMENT}objekt = []\n"),
            "vorlagen.toml" => format!("{COMMENT}vorlage = []\n"),
            _ => format!("{COMMENT}{old}"),
        };
        std::fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
        write(&dir, name, &text);

        s.check().unwrap_or_else(|e| panic!("{name}: {e}"));
        s.save(OnOutside::Overwrite).unwrap();

        let kept = std::fs::read_to_string(dir.join(name)).is_ok_and(|now| now == text)
            || set_aside_holds(&dir, name, &text);
        assert!(kept, "{name}");
    }
}
