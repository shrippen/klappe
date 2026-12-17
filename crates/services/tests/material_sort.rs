//! Sorting the files of a source into folders (D-68, M4): preview, run, undo, a run cut off,
//! and the lock of Klecks. Invented files beside a copy of the example project.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_datenblatt::{device_yaml, DeviceId, Mark, Now, Sheet};
use klappe_services::{
    list_warning, sorted_text, Assignment, Language, MaterialProblem, Materials, ProxyPlace,
    ServiceError, Session, SortLine, SortOptions, SortPreview, Sorted,
};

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

/// A project copy and a card of three recordings, scanned: a clip with its proxy and a sound,
/// both with a role, and a clip without one.
struct Fixture {
    root: PathBuf,
    materials: Materials,
    source: String,
}

const CLIP: &str = "A001/C0001.NEV";
const PROXY: &str = "A001/C0001.MP4";
const SOUND: &str = "W01/T001.WAV";
const LOOSE: &str = "A001/C0002.NEV";

impl Fixture {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("klappe-material-sort")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
        copy_dir(&example, &root.join("project.klappe"));
        for path in [CLIP, PROXY, SOUND, LOOSE] {
            let file = root.join("card").join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, path).unwrap();
        }

        let session = Session::open(&root.join("project.klappe")).unwrap();
        let machine = root.join("config/quellen.yaml");
        let materials = Materials::new(session.dir(), &machine, session.project());
        let source = materials.add_source("Karte A", &root.join("card")).unwrap();
        materials.rescan(&source).unwrap();
        let fixture = Fixture {
            root,
            materials,
            source,
        };
        for (path, role) in [(CLIP, "main"), (SOUND, "sound")] {
            let id = fixture.recording(path);
            let materials = &fixture.materials;
            materials
                .set_role(&fixture.source, &id, Some(role))
                .unwrap();
        }

        fixture
    }

    /// The id of the recording with this file.
    fn recording(&self, path: &str) -> String {
        let rows = self.materials.recordings(&self.source).unwrap();
        let row = rows
            .iter()
            .find(|r| r.files.iter().any(|f| f.path == path))
            .unwrap();

        row.id.clone()
    }

    /// Every file on the card that is not hidden, by path.
    fn card(&self) -> Vec<String> {
        let scanned = klappe_store::scan_folder(&self.root.join("card")).unwrap();

        scanned.into_iter().map(|s| s.path).collect()
    }

    fn preview(&self, options: &SortOptions) -> SortPreview {
        self.materials
            .sort_preview(Language::German, &self.source, Some(options.clone()))
            .unwrap()
    }

    /// Previews and runs.
    fn sort(&self, options: &SortOptions) -> Result<usize, ServiceError> {
        self.sort_as(options, &self.preview(options))
    }

    /// Runs after the preview `shown`.
    fn sort_as(&self, options: &SortOptions, shown: &SortPreview) -> Result<usize, ServiceError> {
        let sorted = self.sorted(options, shown)?;

        Ok(sorted.files)
    }

    fn sorted(&self, options: &SortOptions, shown: &SortPreview) -> Result<Sorted, ServiceError> {
        let (id, language) = (&self.source, Language::German);

        self.materials
            .sort_files(language, id, options, &shown.plan, &mut |_, _| {})
    }

    /// Takes the sorting back the view shows.
    fn undo(&self) -> Result<usize, ServiceError> {
        let shown = self.materials.view(Language::German, &self.source)?.undo_id;

        let sorted = self
            .materials
            .undo_sort(&self.source, &shown, &mut |_, _| {})?;

        Ok(sorted.files)
    }

    fn klecks(&self, device: &str, text: &str) {
        let file = self.root.join(format!(
            "project.klappe/unterwegs/klecks/lauf-{device}.yaml"
        ));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
}

fn by_role() -> SortOptions {
    SortOptions {
        template: "{rolle}/{datei}".into(),
        proxies: ProxyPlace::Subfolder,
    }
}

fn line(from: &str, to: &str, why: &str) -> SortLine {
    SortLine {
        from: from.into(),
        to: to.into(),
        why: why.into(),
    }
}

#[test]
fn the_preview_shows_every_way_and_moves_nothing() {
    let fixture = Fixture::new("preview");
    let before = fixture.card();

    let preview = fixture.preview(&by_role());

    assert_eq!(
        preview.lines,
        [
            line(PROXY, "Hauptshot/Proxy/C0001.MP4", ""),
            line(CLIP, "Hauptshot/C0001.NEV", ""),
            line(LOOSE, "", "bleibt liegen, es fehlt: Rolle"),
            line(SOUND, "Ton/T001.WAV", ""),
        ]
    );
    assert_eq!(preview.moves, 3);
    assert_eq!(
        preview.summary,
        "3 Datei(en) ziehen um · 1 Aufnahme(n) bleiben liegen"
    );
    assert_eq!((preview.fault.as_str(), preview.notice.as_str()), ("", ""));
    assert_eq!(fixture.card(), before);
}

/// The folder of a day is named as the data sheet names it, by the date on the camera's clock;
/// a date without a day there names itself, a file without a time stays.
#[test]
fn a_day_is_named_by_the_data_sheet() {
    let fixture = Fixture::new("day");
    let project = fixture.root.join("project.klappe");
    let now = Now {
        stamp: "2026-12-03T08:00:00+01:00".parse().unwrap(),
        mark: Mark::new(1, 0, DeviceId::new(10)),
    };
    let mut sheet = Sheet::new(now);
    sheet.add_day("DT07", now).unwrap();
    fs::create_dir_all(project.join("unterwegs/vfx")).unwrap();
    let file = project.join("unterwegs/vfx/0000000a.yaml");
    fs::write(file, device_yaml(&[sheet]).unwrap()).unwrap();

    // The times exiftool would find: 00:30 on the 3rd by the camera, the 2nd in UTC. The proxy
    // was made days later; the original says when it was shot.
    let catalogue = project.join(format!("material/{}.yaml", fixture.source));
    let mut text = fs::read_to_string(&catalogue).unwrap();
    for (path, at) in [
        (PROXY, "2026-12-20T09:00:00Z"),
        (CLIP, "2026-12-02T23:30:00Z"),
        (SOUND, "2026-12-05T09:00:00Z"),
    ] {
        let (before, after) = text.split_once(&format!("- path: {path}\n")).unwrap();
        let time = format!("    created: {at}\n    created_offset_s: 3600\n");
        let after = after.replacen("  meta:\n", &format!("  meta:\n{time}"), 1);
        text = format!("{before}- path: {path}\n{after}");
    }
    fs::write(&catalogue, text).unwrap();

    let preview = fixture.preview(&SortOptions {
        template: "{tag}".into(),
        proxies: ProxyPlace::AsTheyLie,
    });

    assert_eq!(
        preview.lines,
        [
            line(PROXY, "DT07/C0001.MP4", ""),
            line(CLIP, "DT07/C0001.NEV", ""),
            line(LOOSE, "", "bleibt liegen, es fehlt: Aufgenommen"),
            line(SOUND, "2026-12-05/T001.WAV", ""),
        ]
    );
}

/// The day a recording is assigned to goes before the camera's clock, as in the window.
#[test]
fn an_assigned_day_names_the_folder() {
    let fixture = Fixture::new("assigned");
    let assigned = Assignment {
        day: Some("2026-12-16".into()),
        ..Assignment::default()
    };
    let id = fixture.recording(SOUND);
    let materials = &fixture.materials;
    materials
        .set_assignment(&fixture.source, &id, assigned)
        .unwrap();

    let preview = fixture.preview(&SortOptions {
        template: "{tag}".into(),
        proxies: ProxyPlace::AsTheyLie,
    });

    assert!(preview
        .lines
        .contains(&line(SOUND, "2026-12-16/T001.WAV", "")));
}

#[test]
fn files_move_keep_their_recording_and_go_back() {
    let fixture = Fixture::new("round");
    let before = fixture.card();
    let (clip, sound) = (fixture.recording(CLIP), fixture.recording(SOUND));
    let undo = |f: &Fixture| f.materials.view(Language::German, &f.source).unwrap().undo;
    assert_eq!(undo(&fixture), "");

    assert_eq!(fixture.sort(&by_role()).unwrap(), 3);

    assert_eq!(
        fixture.card(),
        [
            LOOSE,
            "Hauptshot/C0001.NEV",
            "Hauptshot/Proxy/C0001.MP4",
            "Ton/T001.WAV"
        ]
    );
    // Content, recording, role and the next reading hold.
    let moved = fixture.root.join("card/Ton/T001.WAV");
    assert_eq!(fs::read_to_string(moved).unwrap(), SOUND);
    fixture.materials.rescan(&fixture.source).unwrap();
    assert_eq!(fixture.recording("Hauptshot/Proxy/C0001.MP4"), clip);
    assert_eq!(fixture.recording("Ton/T001.WAV"), sound);
    assert_eq!(
        fixture.materials.recordings(&fixture.source).unwrap().len(),
        3
    );
    assert!(undo(&fixture).starts_with("Zuletzt einsortiert: 3 Datei(en), "));
    assert_eq!(fixture.preview(&by_role()).moves, 0);
    assert_eq!(fixture.materials.sort_options().unwrap(), by_role());

    assert_eq!(fixture.undo().unwrap(), 3);

    assert_eq!(fixture.card(), before);
    assert_eq!(fixture.recording(PROXY), clip);
    assert_eq!(undo(&fixture), "");
    assert!(matches!(
        fixture.undo(),
        Err(ServiceError::Material(MaterialProblem::NothingSorted))
    ));
}

/// Two runs go back one after the other.
#[test]
fn undo_goes_back_run_by_run() {
    let fixture = Fixture::new("two");
    let before = fixture.card();
    fixture.sort(&by_role()).unwrap();
    let first = fixture.card();
    let second = SortOptions {
        template: "B/{rolle}".into(),
        ..by_role()
    };
    fixture.sort(&second).unwrap();
    assert!(fixture.card().contains(&"B/Ton/T001.WAV".to_string()));

    fixture.undo().unwrap();
    assert_eq!(fixture.card(), first);
    fixture.undo().unwrap();
    assert_eq!(fixture.card(), before);
}

/// A file Klappe does not list (the scan passes links over) blocks the third move: the files
/// moved before it go back.
#[cfg(unix)]
#[test]
fn a_failed_run_moves_nothing() {
    let fixture = Fixture::new("failed");
    let before = fixture.card();
    let clip = fixture.recording(CLIP);
    fs::create_dir_all(fixture.root.join("card/Ton")).unwrap();
    std::os::unix::fs::symlink("/dev/null", fixture.root.join("card/Ton/T001.WAV")).unwrap();

    assert!(fixture.sort(&by_role()).is_err());

    assert_eq!(fixture.card(), before);
    assert_eq!(fixture.recording(CLIP), clip);
    assert!(matches!(
        fixture.undo(),
        Err(ServiceError::Material(MaterialProblem::NothingSorted))
    ));
}

/// A file that came after the last reading is in the way: the original stays what it is, and
/// the sorting before this one is the one to undo.
#[test]
fn a_file_in_the_way_is_not_taken_for_the_sorted_one() {
    let fixture = Fixture::new("way");
    let before = fixture.card();
    let other = SortOptions {
        template: "B/{rolle}".into(),
        ..by_role()
    };
    fixture.sort(&other).unwrap();
    let sorted = fixture.card();
    let sound = fixture.recording("B/Ton/T001.WAV");
    let way = fixture.root.join("card/Ton/T001.WAV");
    fs::create_dir_all(way.parent().unwrap()).unwrap();
    fs::write(&way, "another").unwrap();

    assert!(fixture.sort(&by_role()).is_err());

    assert_eq!(fixture.recording("B/Ton/T001.WAV"), sound);
    fs::remove_file(&way).unwrap();
    assert_eq!(fixture.card(), sorted);
    assert_eq!(fixture.undo().unwrap(), 3);
    assert_eq!(fixture.card(), before);
}

/// The program died after one of three moves: the next reading finds the files, not new ones.
#[test]
fn a_run_cut_off_is_ended_by_the_next_reading() {
    let fixture = Fixture::new("cut");
    let before = fixture.card();
    let (clip, sound) = (fixture.recording(CLIP), fixture.recording(SOUND));
    fixture.sort(&by_role()).unwrap();
    fixture.undo().unwrap();

    // As the disk looks then: the log says running, one file is at its new place.
    let project = fixture.root.join("project.klappe");
    let device = fs::read_to_string(fixture.root.join("config/geraet")).unwrap();
    let step = |from: &str, to: &str| klappe_store::FileMove {
        from: from.into(),
        to: to.into(),
    };
    let moves = vec![
        step(SOUND, "Ton/T001.WAV"),
        step(CLIP, "Hauptshot/C0001.NEV"),
    ];
    klappe_store::move_file(&fixture.root.join("card"), &moves[0]).unwrap();
    let log = klappe_store::MoveLog::new(&fixture.source, device.trim(), moves);
    klappe_store::write_move_log(&project, &log).unwrap();

    fixture.materials.rescan(&fixture.source).unwrap();

    assert_eq!(fixture.recording("Ton/T001.WAV"), sound);
    assert_eq!(fixture.recording(CLIP), clip);
    assert_eq!(fixture.undo().unwrap(), 1);
    assert_eq!(fixture.card(), before);
}

/// The files of a run cut off are gone, the source is there: it can be read and sorted again.
#[test]
fn a_run_whose_files_are_gone_is_no_obstacle() {
    let fixture = Fixture::new("gone");
    let project = fixture.root.join("project.klappe");
    let device = klappe_store::this_device(&fixture.root.join("config")).unwrap();
    let way = klappe_store::FileMove {
        from: SOUND.into(),
        to: "Ton/T001.WAV".into(),
    };
    let log = klappe_store::MoveLog::new(&fixture.source, &device, vec![way]);
    klappe_store::write_move_log(&project, &log).unwrap();
    fs::remove_file(fixture.root.join("card").join(SOUND)).unwrap();

    fixture.materials.rescan(&fixture.source).unwrap();

    assert_eq!(fixture.sort(&by_role()).unwrap(), 2);
}

/// Another machine's run is neither ended nor undone here: its files lie there.
#[test]
fn the_run_of_another_machine_is_left_alone() {
    let fixture = Fixture::new("other");
    let project = fixture.root.join("project.klappe");
    let log = klappe_store::MoveLog::new(&fixture.source, "ffffffff", Vec::new());
    klappe_store::write_move_log(&project, &log).unwrap();

    fixture.materials.rescan(&fixture.source).unwrap();

    let logs = klappe_store::read_move_logs(&project, &fixture.source).unwrap();
    assert_eq!(logs, [log]);
    assert!(fixture.undo().is_err());
}

#[test]
fn a_source_that_changed_since_the_preview_is_refused() {
    let fixture = Fixture::new("changed");
    let before = fixture.card();
    let materials = &fixture.materials;
    let result = materials.sort_files(
        Language::German,
        &fixture.source,
        &by_role(),
        "another plan",
        &mut |_, _| {},
    );

    assert!(matches!(
        result,
        Err(ServiceError::Material(MaterialProblem::PlanChanged))
    ));
    assert_eq!(fixture.card(), before);
}

#[test]
fn what_klecks_reads_stays() {
    let fixture = Fixture::new("klecks");
    let sound = fixture.recording(SOUND);
    let text = |at: &str| format!("lebenszeichen: {at}\naufnahmen: [{sound}]\n");
    fixture.klecks("aaaaaaaa", &text("2126-01-01T00:00:00Z"));

    let preview = fixture.preview(&by_role());
    assert_eq!(preview.moves, 2);
    assert!(preview
        .lines
        .contains(&line(SOUND, "", "bleibt liegen, Klecks liest sie gerade")));
    assert_eq!(preview.runs.len(), 1);
    assert!(!preview.runs[0].silent);

    // Without a sign of life it still locks, until the user drops it.
    fixture.klecks("aaaaaaaa", &text("2026-01-01T00:00:00Z"));
    let preview = fixture.preview(&by_role());
    assert_eq!((preview.moves, preview.runs[0].silent), (2, true));
    fixture.materials.drop_klecks_run("aaaaaaaa").unwrap();
    assert_eq!(fixture.preview(&by_role()).moves, 3);

    // A file that cannot be read locks every recording, and an undo too.
    fixture.sort(&by_role()).unwrap();
    fixture.klecks("bbbbbbbb", "{");
    assert!(matches!(
        fixture.undo(),
        Err(ServiceError::Material(MaterialProblem::InUse))
    ));
}

#[test]
fn a_mistake_in_the_template_is_said() {
    let fixture = Fixture::new("template");
    let options = SortOptions {
        template: "{nope}/{datei}".into(),
        ..by_role()
    };

    let preview = fixture.preview(&options);

    assert_eq!(preview.fault, "Diesen Platzhalter gibt es nicht: {nope}");
    assert!(preview.lines.is_empty());
    assert!(fixture.sort(&options).is_err());
}

/// Writes the list an offload leaves, for the clip and the sound.
fn offload_list(fixture: &Fixture) {
    list_of(fixture, &[CLIP, SOUND]);
}

fn list_of(fixture: &Fixture, paths: &[&str]) {
    let card = fixture.root.join("card");
    let entries: Vec<klappe_mhl::Entry> = paths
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

/// The text of the newest generation, and how many there are.
fn newest(fixture: &Fixture) -> (String, usize) {
    let mut files: Vec<PathBuf> = fs::read_dir(fixture.root.join("card/ascmhl"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "mhl"))
        .collect();
    files.sort();

    (
        fs::read_to_string(files.last().unwrap()).unwrap(),
        files.len(),
    )
}

/// The checksum list of an offload follows the files, there and back (E6).
#[test]
fn the_list_of_an_offload_follows() {
    let fixture = Fixture::new("list");
    offload_list(&fixture);
    let preview = fixture.preview(&by_role());
    assert!(preview.notice.contains("ASC MHL"));

    let sorted = fixture.sorted(&by_role(), &preview).unwrap();

    assert_eq!(
        sorted_text(Language::German, &sorted),
        "3 Datei(en) einsortiert · Prüfliste fortgeschrieben"
    );
    let (text, count) = newest(&fixture);
    assert_eq!(count, 2);
    assert!(text.contains(">Ton/T001.WAV</path>"));
    assert!(text.contains(&format!("<previousPath>{SOUND}</previousPath>")));
    // The proxy was not in the list: it stays out.
    assert_eq!(text.matches("action=\"verified\"").count(), 2);

    fixture.undo().unwrap();
    let (text, count) = newest(&fixture);
    assert_eq!(count, 3);
    assert!(text.contains(&format!(">{SOUND}</path>")));
}

/// Nothing moved, so the list says nothing, though a listed file once had the new name.
#[test]
fn a_failed_run_leaves_the_list() {
    let fixture = Fixture::new("list-failed");
    let card = fixture.root.join("card");
    let way = card.join("Ton/T001.WAV");
    fs::create_dir_all(way.parent().unwrap()).unwrap();
    fs::write(&way, "another").unwrap();
    list_of(&fixture, &["Ton/T001.WAV"]);

    assert!(fixture.sort(&by_role()).is_err());

    assert_eq!(newest(&fixture).1, 1);
}

/// A file that rotted on the disk is named, the others are sorted.
#[test]
fn a_file_changed_since_the_offload_is_named() {
    let fixture = Fixture::new("rotten");
    offload_list(&fixture);
    fs::write(fixture.root.join("card").join(SOUND), "rotten").unwrap();

    let preview = fixture.preview(&by_role());
    let sorted = fixture.sorted(&by_role(), &preview).unwrap();

    assert_eq!(sorted.files, 3);
    assert_eq!(sorted.list.changed, ["Ton/T001.WAV"]);
    assert!(list_warning(Language::German, &sorted).ends_with("verändert: Ton/T001.WAV"));
}

/// A list another program changed is left as it is; the files are sorted all the same.
#[test]
fn a_list_that_cannot_be_continued_is_said() {
    let fixture = Fixture::new("altered");
    offload_list(&fixture);
    let chain = fixture.root.join("card/ascmhl/ascmhl_chain.xml");
    fs::write(&chain, "<hashlist sequencenr=\"x\"></hashlist>").unwrap();

    let preview = fixture.preview(&by_role());
    let sorted = fixture.sorted(&by_role(), &preview).unwrap();

    assert_eq!(sorted.files, 3);
    assert!(!sorted.list.continued && sorted.list.fault.is_some());
    assert_eq!(fixture.undo().unwrap(), 3);
}

/// Only the report of an offload: it keeps the old paths.
#[test]
fn the_report_of_an_offload_is_pointed_out() {
    let fixture = Fixture::new("lists");
    fs::write(fixture.root.join("card/abzug-20261217.yaml"), "schema: 1\n").unwrap();

    let notice = fixture.preview(&by_role()).notice;

    assert!(notice.contains("abzug-"));
    assert!(!notice.contains("ASC MHL"));
}

/// With the drive out, an undo fails and can be done once the drive is back.
#[test]
fn an_undo_waits_for_the_drive() {
    let fixture = Fixture::new("drive");
    let before = fixture.card();
    fixture.sort(&by_role()).unwrap();
    let (card, away) = (fixture.root.join("card"), fixture.root.join("away"));
    fs::rename(&card, &away).unwrap();

    assert!(fixture.undo().is_err());
    // The mount point can stay, empty.
    fs::create_dir(&card).unwrap();
    assert!(fixture.undo().is_err());

    fs::remove_dir(&card).unwrap();
    fs::rename(&away, &card).unwrap();
    assert_eq!(fixture.undo().unwrap(), 3);
    assert_eq!(fixture.card(), before);
}

/// The files of the last sorting were deleted, the drive is there: the one before is next.
#[test]
fn a_sorting_whose_files_are_deleted_gives_way() {
    let fixture = Fixture::new("deleted");
    fixture.sort(&by_role()).unwrap();
    let loose = fixture.recording(LOOSE);
    let materials = &fixture.materials;
    materials
        .set_role(&fixture.source, &loose, Some("main"))
        .unwrap();
    assert_eq!(fixture.sort(&by_role()).unwrap(), 1);
    fs::remove_file(fixture.root.join("card/Hauptshot/C0002.NEV")).unwrap();
    fixture.materials.rescan(&fixture.source).unwrap();

    assert!(matches!(
        fixture.undo(),
        Err(ServiceError::Material(MaterialProblem::SortedDeleted))
    ));

    assert_eq!(fixture.undo().unwrap(), 3);
    assert!(fixture.card().contains(&CLIP.to_string()));
}

/// Another file lies at the old place by now: the undo says so and can be done later.
#[test]
fn an_undo_keeps_what_it_cannot_take_back() {
    let fixture = Fixture::new("blocked");
    let before = fixture.card();
    fixture.sort(&by_role()).unwrap();
    let old = fixture.root.join("card").join(SOUND);
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::write(&old, "another").unwrap();

    assert!(fixture.undo().is_err());
    assert_eq!(fs::read_to_string(&old).unwrap(), "another");
    assert!(fixture.root.join("card").join(CLIP).exists());

    fs::remove_file(&old).unwrap();
    assert_eq!(fixture.undo().unwrap(), 1);
    assert_eq!(fixture.card(), before);
}

/// A log nobody can read costs the undo, not the view.
#[test]
fn a_broken_log_leaves_the_view() {
    let fixture = Fixture::new("broken");
    fixture.sort(&by_role()).unwrap();
    let logs = fixture.root.join("project.klappe/material/einsortiert");
    let name = format!("{}-20990101T000000000.yaml", fixture.source);
    fs::write(logs.join(name), "{").unwrap();

    let view = fixture.materials.view(Language::German, &fixture.source);

    assert_eq!(view.unwrap().undo, "");
    assert!(fixture.undo().is_err());
}

/// The window shows one sorting, another one was done since.
#[test]
fn only_the_sorting_shown_is_undone() {
    let fixture = Fixture::new("shown");
    fixture.sort(&by_role()).unwrap();
    let materials = &fixture.materials;
    let shown = materials.view(Language::German, &fixture.source).unwrap();
    let second = SortOptions {
        template: "B/{rolle}".into(),
        ..by_role()
    };
    fixture.sort(&second).unwrap();
    let sorted = fixture.card();

    assert!(matches!(
        materials.undo_sort(&fixture.source, &shown.undo_id, &mut |_, _| {}),
        Err(ServiceError::Material(MaterialProblem::UndoChanged))
    ));
    assert_eq!(fixture.card(), sorted);
}

/// While another window moves files, this one neither moves any nor ends the other's run.
#[test]
fn a_second_window_waits() {
    let fixture = Fixture::new("second");
    let before = fixture.card();
    let project = fixture.root.join("project.klappe");
    let config = fixture.root.join("config");
    let lock = klappe_store::lock_moves(&config).unwrap();
    let device = klappe_store::this_device(&config).unwrap();
    let way = klappe_store::FileMove {
        from: SOUND.into(),
        to: "Ton/T001.WAV".into(),
    };
    let log = klappe_store::MoveLog::new(&fixture.source, &device, vec![way]);
    klappe_store::write_move_log(&project, &log).unwrap();

    assert!(matches!(
        fixture.sort(&by_role()),
        Err(ServiceError::Material(MaterialProblem::MovingElsewhere))
    ));
    assert!(fixture.materials.rescan(&fixture.source).is_err());
    let logs = klappe_store::read_move_logs(&project, &fixture.source).unwrap();
    assert_eq!(logs, [log]);
    assert_eq!(fixture.card(), before);

    drop(lock);
    fixture.materials.rescan(&fixture.source).unwrap();
}

/// A role changed while the dialog was open: as many files, but another folder.
#[test]
fn only_the_ways_shown_are_gone() {
    let fixture = Fixture::new("ways");
    let before = fixture.card();
    let shown = fixture.preview(&by_role());
    let sound = fixture.recording(SOUND);
    let materials = &fixture.materials;
    materials
        .set_role(&fixture.source, &sound, Some("main"))
        .unwrap();

    assert!(matches!(
        fixture.sort_as(&by_role(), &shown),
        Err(ServiceError::Material(MaterialProblem::PlanChanged))
    ));
    assert_eq!(fixture.card(), before);
}

/// A run that gave a sign of life since the dialog showed it is not dropped.
#[test]
fn only_a_silent_run_is_dropped() {
    let fixture = Fixture::new("alive");
    fixture.klecks("aaaaaaaa", "lebenszeichen: 2126-01-01T00:00:00Z\n");

    assert!(fixture.materials.drop_klecks_run("aaaaaaaa").is_err());

    let preview = fixture.preview(&by_role());
    assert_eq!(preview.moves, 3);
    let runs = klappe_store::read_klecks_runs(&fixture.root.join("project.klappe")).unwrap();
    assert_eq!(runs.len(), 1);
}
