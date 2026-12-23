//! Runs the QML scenarios in `tests/controller` against the real controller, offscreen: the
//! controller cannot be built from Rust, QML makes it. A scenario ends with `Qt.exit(0)` when
//! it holds and `Qt.exit(1)` (after `console.error`) when it does not; `lib/Watchdog.qml`
//! ends one that hangs.

use cxx::UniquePtr;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
/// The copy of the example `image_pick.qml` opens, inside the scenarios' folder.
const IMAGE_PROJECT: &str = "bild-projekt";
/// The project `script_untouched.qml` opens: its screenplay has CRLF line ends and a no-break
/// space, which the editor's text area does not give back as it got them.
const CRLF_PROJECT: &str = "crlf-projekt";
/// The project `schedule.qml` plans the shooting days of: four scenes, one with a synopsis.
const SCHEDULE_PROJECT: &str = "drehplan-projekt";
const SCHEDULE_SCRIPT: &str = "INT. SAAL - TAG\n\n= Die Wache schläft.\n\nStille.\n\nEXT. HOF - NACHT\n\nRegen.\n\nINT. TURM - NACHT\n\nWind.\n\nEXT. TOR - TAG\n\nSonne.\n";
const LOCKED_DIR: &str = "gesperrt";
const LOCKED_SCENARIO: &str = "project_folder_unsaved.qml";
const LOCKED_PROJECTS: [&str; 2] = ["liste.klappe", "offen.klappe"];
const READ_ONLY_DIR: u32 = 0o555;
const WRITABLE_DIR: u32 = 0o755;
const CRLF_SCRIPT: &str = "INT. HALLE - TAG\r\n\r\nSie\u{a0}kommt an.\r\n";
/// The project `script_hervor.qml` opens: a screenplay with emphasis, and lines the writer
/// would write another way.
const HERVOR_PROJECT: &str = "hervor-projekt";
/// Line 2 is typed in; line 3 is not written the way the editor writes it, line 4 holds a
/// backslash and a note, line 5 trailing blanks.
const HERVOR_SCRIPT: &str = "Ein Anfang.\n\nDas ist **fett** und *kursiv*.\n\nNicht ***kanonisch** und *so*  \n\nEin \\*Stern\\* [[Notiz]] und _Strich_.\n";
/// The project `sync_choose_busy.qml` opens: an account on a server nobody answers.
const SYNC_PROJECT: &str = "abgleich-projekt";
/// The copy of the example `place_answer.qml` opens.
const PLACE_PROJECT: &str = "orte-projekt";
/// The copy of the example `outside.qml` changes from two controllers.
const OUTSIDE_PROJECT: &str = "aussen-projekt";
/// The copy of the example `report_view.qml` changes the book of.
const REPORT_PROJECT: &str = "berichte-projekt";
/// The copy of the example `looks_window.qml` puts looks on.
const LOOKS_PROJECT: &str = "looks-projekt";
/// The copy of the example `vfx_window.qml` puts VFX needs and points on.
const VFX_PROJECT: &str = "vfx-projekt";
/// The copy of the example `words.qml` adds own words to.
const WORDS_PROJECT: &str = "woerter-projekt";
/// The copy of the example `element_use.qml` notes quantities in.
const USE_PROJECT: &str = "menge-projekt";
/// The copy of the example `strands.qml` puts scenes on strands in.
const STRAND_PROJECT: &str = "strang-projekt";
/// The copy of the example `silent_figures.qml` suggests figures in.
const SILENT_PROJECT: &str = "stumm-projekt";
/// The copy of the example `set_data.qml` reads the data from the set of: a phone's file in
/// `unterwegs/vfx/` (device `0000000a`, two takes of the first shot, HDRI answered yes).
const SET_PROJECT: &str = "set-projekt";
/// The copy `set_other_project.qml` switches away from, with the same phone's file.
const SET_SWITCH_PROJECT: &str = "set-wechsel-projekt";
const SET_PHONE_FILE: &str = "unterwegs/vfx/0000000a.yaml";
const SET_PHONE: &str = include_str!("../../tests/controller/data/set-phone.yaml");
/// The copy the `DEVICE_SCENARIOS` change, each with the machine's device id broken.
const DEVICE_PROJECT: &str = "geraet-projekt";
const DEVICE_CARD: &str = "geraet-karte";
const DEVICE_SCENARIOS: [&str; 2] = ["device_replaced.qml", "device_sorted.qml"];
/// The copy of the example `versions_window.qml` locks versions of.
const VERSIONS_PROJECT: &str = "versionen-projekt";
/// The copy of the example `versions_outside.qml` changes from two controllers.
const VERSIONS_OUTSIDE_PROJECT: &str = "versionen-aussen-projekt";
/// The copy of the example `versions_unreadable.qml` opens: its list names a version whose text
/// file is not there.
const VERSIONS_UNREADABLE_PROJECT: &str = "versionen-fehlt-projekt";
/// The list of that copy: one version, no `drehbuch/fassungen/fehlt.fountain`.
const UNREADABLE_LIST: &str = "[[fassung]]\nid = \"fehlt\"\nname = \"Drehfassung\"\ndatum = \"2026-11-25\"\nfarbe = \"white\"\n";
/// The copy of the example `material.qml` adds a source to, and the card it reads: invented
/// files, a clip with its sidecar and a sound file named by its slate.
const MATERIAL_PROJECT: &str = "material-projekt";
const MATERIAL_CARD: &str = "material-karte";
/// The empty folder `material.qml` copies the source to.
const MATERIAL_DISK: &str = "material-platte";
const MATERIAL_FILES: [&str; 4] = [
    "DT1/Main/C0001.MP4",
    "DT1/Main/C0001.NEV",
    "Ton/012-003_001.WAV",
    // A checksum list that lost its chain: sorting warns of it.
    "ascmhl/0001_karte_2026-12-17_090000Z.mhl",
];
/// The copy of the example `blocked.qml` enters blocked times in.
const BLOCKED_PROJECT: &str = "sperr-projekt";
/// The copy of the example `abzug_read.qml` opens, with the report of a card offload of this
/// machine (device id `ABZUG_DEVICE` in the config folder). `abzug-ziel` is the first target of
/// the run `eins`. The scenario marks (a file it exports) that the project is open and read;
/// `play_offloads_when_marked` then appends the runs `zwei`, `drei` and `vier` to the report, as
/// the offload program would, and plugs in the drive of `drei` on the second marker. The drive of
/// `vier` never comes back.
const ABZUG_PROJECT: &str = "abzug-projekt";
const ABZUG_DEVICE: &str = "0a1b2c3d";
const ABZUG_MARKS: [&str; 4] = [
    "abzug-marke.svg",
    "abzug-marke2.svg",
    "abzug-marke3.svg",
    "abzug-marke4.svg",
];
/// A report of a newer program: the window cannot read it.
const ABZUG_NEWER: &str = "schema: 2\nruns: []\n";
const MARKER_POLL: std::time::Duration = std::time::Duration::from_millis(50);
const MARKER_TRIES: u32 = 2400;
const ABZUG_TARGETS: [(&str, &str); 4] = [
    ("abzug-ziel", "eins"),
    ("abzug-ziel2", "zwei"),
    ("abzug-ziel3", "drei"),
    ("abzug-ziel4", "vier"),
];
/// The scripted location of the example, and the name the copy has before the scenario renames it.
const PLACE_NAME: &str = "SÄNGERSAAL";
const PLACE_OLD_NAME: &str = "FESTSAAL";
/// The id of the renamed scripted location in the example project; a rename keeps it.
const PLACE_ID: &str = "k3m9q2xa";
/// The copy of the example `locations.qml` writes to.
const PHOTO_PROJECT: &str = "drehort-foto-projekt";
/// The copy of the example `role_profile.qml` writes to.
const ROLE_PROJECT: &str = "rollenfoto-projekt";
/// Where the width sits in a PNG file; the height follows.
const PNG_WIDTH_AT: usize = 16;

/// The scenarios' runtime folder below the test folder, and the socket a window serves there.
const RUNTIME_DIR: &str = "run";
const MCP_SOCKET: &str = "klappe-mcp.sock";
const USER_ONLY: u32 = 0o700;

fn scenarios() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/controller");
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "qml"))
        .collect();
    found.sort();

    found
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

/// The example, copied for `image_pick.qml`: placing an image writes into `bilder/`, which must
/// not happen in `testdata`.
fn copy_example(base: &Path) {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");

    copy_dir(&example, &base.join(IMAGE_PROJECT));
    copy_dir(&example, &base.join(PLACE_PROJECT));
    copy_dir(&example, &base.join(OUTSIDE_PROJECT));
    copy_dir(&example, &base.join(REPORT_PROJECT));
    copy_dir(&example, &base.join(LOOKS_PROJECT));
    copy_dir(&example, &base.join(VFX_PROJECT));
    copy_dir(&example, &base.join(USE_PROJECT));
    copy_dir(&example, &base.join(STRAND_PROJECT));
    copy_dir(&example, &base.join(WORDS_PROJECT));
    copy_dir(&example, &base.join(SILENT_PROJECT));
    copy_dir(&example, &base.join(BLOCKED_PROJECT));
    copy_dir(&example, &base.join(VERSIONS_PROJECT));
    copy_dir(&example, &base.join(SET_PROJECT));
    let phone = base.join(SET_PROJECT).join(SET_PHONE_FILE);
    std::fs::create_dir_all(phone.parent().unwrap()).unwrap();
    std::fs::write(phone, SET_PHONE).unwrap();
    copy_dir(&example, &base.join(SET_SWITCH_PROJECT));
    let phone = base.join(SET_SWITCH_PROJECT).join(SET_PHONE_FILE);
    std::fs::create_dir_all(phone.parent().unwrap()).unwrap();
    std::fs::write(phone, SET_PHONE).unwrap();
    copy_dir(&example, &base.join(VERSIONS_OUTSIDE_PROJECT));
    copy_dir(&example, &base.join(VERSIONS_UNREADABLE_PROJECT));
    copy_dir(&example, &base.join(DEVICE_PROJECT));
    copy_dir(&example, &base.join(MATERIAL_PROJECT));
    copy_dir(&example, &base.join(ABZUG_PROJECT));
    copy_dir(&example, &base.join(PHOTO_PROJECT));
    copy_dir(&example, &base.join(ROLE_PROJECT));

    let unreadable = base.join(VERSIONS_UNREADABLE_PROJECT).join("drehbuch");
    std::fs::create_dir_all(&unreadable).unwrap();
    std::fs::write(unreadable.join("fassungen.toml"), UNREADABLE_LIST).unwrap();

    // The heading says SÄNGERSAAL: the book renamed what the file calls FESTSAAL.
    let places = base.join(PLACE_PROJECT).join("orte.toml");
    let old = std::fs::read_to_string(&places).unwrap();
    assert!(old.contains(PLACE_NAME));
    std::fs::write(places, old.replace(PLACE_NAME, PLACE_OLD_NAME)).unwrap();
}

/// The card of `material.qml`: files with invented content, never real footage.
fn write_material_card(base: &Path) {
    std::fs::create_dir_all(base.join(MATERIAL_DISK)).unwrap();
    for file in MATERIAL_FILES {
        let path = base.join(MATERIAL_CARD).join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"invented").unwrap();
    }
}

/// The report of `abzug_read.qml` with the first run, and the card files the first two runs
/// left at their targets (invented). The third target is a drive that is out: `plug_in` makes it.
/// Returns the report's path and its text with all three runs.
fn write_abzug_reports(base: &Path) -> (PathBuf, String) {
    let mut runs = Vec::new();
    for (target, id) in ABZUG_TARGETS {
        let folder = base.join(target);
        runs.push(format!(
            "- id: {id}\n  started: 2026-12-06T09:00:00Z\n  finished: 2026-12-06T09:10:00Z\n  \
             card: A001\n  targets:\n  - {folder:?}\n  file_count: 2\n  bytes: 16\n  \
             state: ok\n  files: []\n"
        ));
    }
    for (target, _) in &ABZUG_TARGETS[..2] {
        plug_in(&base.join(target));
    }
    let report = |runs: &[String]| format!("schema: 1\nruns:\n{}", runs.concat());
    let dir = base.join(ABZUG_PROJECT).join("unterwegs/abzug");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{ABZUG_DEVICE}.yaml"));
    std::fs::write(&file, report(&runs[..1])).unwrap();

    let machine = base.join("config/klappe");
    std::fs::create_dir_all(&machine).unwrap();
    std::fs::write(machine.join("geraet"), ABZUG_DEVICE).unwrap();

    (file, report(&runs))
}

/// The card files of an offload at `folder`.
fn plug_in(folder: &Path) {
    for file in &MATERIAL_FILES[..2] {
        std::fs::create_dir_all(folder.join(file).parent().unwrap()).unwrap();
        std::fs::write(folder.join(file), b"invented").unwrap();
    }
}

/// Plays what happens to the project while `abzug_read.qml` runs, each step when the scenario
/// has exported its marker below `base`: the report gets `text` (three more runs, two to drives
/// that are out), then the drive of the third run is plugged in, then the report becomes one the
/// window cannot read, then the report with the runs again.
fn play_offloads_when_marked(base: &Path, report: PathBuf, text: String) {
    let [first, second, third, fourth] = ABZUG_MARKS.map(|name| base.join(name));
    let drive = base.join(ABZUG_TARGETS[2].0);
    std::thread::spawn(move || {
        let wait = |marker: &Path| {
            for _ in 0..MARKER_TRIES {
                if marker.exists() {
                    return true;
                }
                std::thread::sleep(MARKER_POLL);
            }
            false
        };
        if wait(&first) {
            std::fs::write(&report, &text).unwrap();
        }
        if wait(&second) {
            plug_in(&drive);
        }
        if wait(&third) {
            std::fs::write(&report, ABZUG_NEWER).unwrap();
        }
        if wait(&fourth) {
            std::fs::write(&report, &text).unwrap();
        }
    });
}

/// What `place_answer.qml` answered is in `orte.toml`: the old name is called the heading's
/// now, the id stayed.
fn check_place_answer(base: &Path) {
    let places = std::fs::read_to_string(base.join(PLACE_PROJECT).join("orte.toml")).unwrap();

    assert!(places.contains(PLACE_NAME), "{places}");
    assert!(!places.contains(PLACE_OLD_NAME), "{places}");
    assert!(places.contains(PLACE_ID), "{places}");
}

/// An empty project with the screenplay of `CRLF_SCRIPT`, for `script_untouched.qml`.
fn write_crlf_project(base: &Path) {
    let dir = base.join(CRLF_PROJECT);
    let session = klappe_services::Session::create(&dir, "CRLF", klappe_services::Language::German);

    assert!(session.is_ok());
    std::fs::write(dir.join("drehbuch.fountain"), CRLF_SCRIPT).unwrap();
}

fn write_schedule_project(base: &Path) {
    let dir = base.join(SCHEDULE_PROJECT);
    let session =
        klappe_services::Session::create(&dir, "Drehplan", klappe_services::Language::German);

    assert!(session.is_ok());
    std::fs::write(dir.join("drehbuch.fountain"), SCHEDULE_SCRIPT).unwrap();
}

/// Whether a folder without write rights keeps a file out: not so for root, as in the CI
/// container, where the scenario of `write_locked_projects` cannot run.
fn folder_lock_works(base: &Path) -> bool {
    let dir = base.join(LOCKED_DIR).join("probe");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(READ_ONLY_DIR)).unwrap();
    let works = std::fs::write(dir.join("probe"), "").is_err();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(WRITABLE_DIR)).unwrap();

    works
}

/// Two projects whose folders cannot be written, for `project_folder_unsaved.qml`: a rename
/// moves the folder, then the title cannot be saved.
fn write_locked_projects(base: &Path) {
    for name in LOCKED_PROJECTS {
        let dir = base.join(LOCKED_DIR).join(name);
        let session =
            klappe_services::Session::create(&dir, "Gesperrt", klappe_services::Language::German);

        assert!(session.is_ok());
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(READ_ONLY_DIR)).unwrap();
    }
}

/// The folders of `write_locked_projects` (renamed by now) can be written again, or they could
/// not be removed.
fn unlock_projects(base: &Path) {
    let Ok(entries) = std::fs::read_dir(base.join(LOCKED_DIR)) else {
        return;
    };
    for entry in entries.flatten() {
        let mode = std::fs::Permissions::from_mode(WRITABLE_DIR);
        let _ = std::fs::set_permissions(entry.path(), mode);
    }
}

/// A project with the screenplay of `HERVOR_SCRIPT`, for `script_hervor.qml`.
fn write_hervor_project(base: &Path) {
    let dir = base.join(HERVOR_PROJECT);
    let session =
        klappe_services::Session::create(&dir, "Hervor", klappe_services::Language::German);

    assert!(session.is_ok());
    std::fs::write(dir.join("drehbuch.fountain"), HERVOR_SCRIPT).unwrap();
}

fn write_sync_project(base: &Path) {
    let dir = base.join(SYNC_PROJECT);
    let session =
        klappe_services::Session::create(&dir, "Abgleich", klappe_services::Language::German);
    let konto =
        klappe_services::Konto::new("https://127.0.0.1:1/remote.php/dav/files/anna/", "anna");

    assert!(session.is_ok());
    assert!(klappe_services::write_konto(&dir, &konto).is_ok());
}

/// The windows of the scenarios served the assistant from the test folder, never from the
/// user's runtime folder, where it would block the user's own window (D-65).
fn check_runtime_socket(base: &Path) {
    assert!(base.join(RUNTIME_DIR).join(MCP_SOCKET).exists());
}

/// `script_hervor.qml` typed in line 2 and saved: that line is another, every other line of the
/// file is as it was.
fn check_hervor_file(base: &Path) {
    let saved =
        std::fs::read_to_string(base.join(HERVOR_PROJECT).join("drehbuch.fountain")).unwrap();
    let (old, new): (Vec<_>, Vec<_>) = (
        HERVOR_SCRIPT.split('\n').collect(),
        saved.split('\n').collect(),
    );

    assert_eq!(old.len(), new.len(), "{saved:?}");
    for (at, (was, now)) in old.iter().zip(&new).enumerate() {
        match at {
            2 => assert_eq!(*now, "Das ist **fexxtt** und *kursiv*."),
            _ => assert_eq!(was, now, "line {at}"),
        }
    }
}

/// What `image_pick.qml` picked lies in the copy's `bilder/`, byte for byte, both files.
fn check_picked_images(base: &Path) {
    let testdata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");

    for name in ["skizze.png", "skizze2.png"] {
        let copied = std::fs::read(base.join(IMAGE_PROJECT).join("bilder").join(name));

        assert_eq!(
            copied.unwrap_or_default(),
            std::fs::read(testdata.join(name)).unwrap(),
            "{name} is not in bilder/"
        );
    }
}

/// Letter portrait is 612 by 792 pt.
const LETTER_PORTRAIT_MEDIA_BOX: &str = "/MediaBox [0 0 612 792]";

/// ODS and XLSX are ZIP files; the frames folder holds one PNG per mark of the example; the
/// PNGs of the 3D view (800 x 450 on screen) and of the camera are 1920 wide.
fn check_list_exports(base: &Path) {
    let png_size = |name: &str| {
        let bytes = std::fs::read(base.join(name)).unwrap();
        assert!(bytes.starts_with(&PNG_SIGNATURE), "{name} is no PNG");
        let number = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());

        (number(PNG_WIDTH_AT), number(PNG_WIDTH_AT + 4))
    };
    assert_eq!(png_size("3D.png"), (1920, 1080));
    assert_eq!(png_size("Kamera.png").0, 1920);

    for name in ["Liste.ods", "Liste.xlsx"] {
        let bytes = std::fs::read(base.join(name)).unwrap();
        assert!(bytes.starts_with(b"PK"), "{name} is no ZIP");
    }

    let upright =
        String::from_utf8_lossy(&std::fs::read(base.join("Hoch.pdf")).unwrap()).into_owned();
    assert!(
        upright.contains(LETTER_PORTRAIT_MEDIA_BOX),
        "no portrait page"
    );

    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe");
    let marks = klappe_services::Session::open(&example).unwrap().marks_s();
    let mut frames: Vec<_> = std::fs::read_dir(base.join("frames"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    frames.sort();

    assert!(!marks.is_empty());
    assert_eq!(frames.len(), marks.len());
    assert!(frames
        .iter()
        .all(|f| f.extension().is_some_and(|e| e == "png")));
}

/// This run's own temporary folder. The scenarios find their files under the temporary folder
/// (`StandardPaths.TempLocation`); a fixed one there was cleared by a run in another worktree
/// at the same time.
fn own_temp() -> PathBuf {
    std::env::temp_dir().join(format!("klappe-qml-{}", std::process::id()))
}

/// Runs the scenario `file` to its `Qt.exit`; the exit code.
fn run_scenario(app: &mut UniquePtr<QGuiApplication>, file: &Path) -> i32 {
    let mut engine = QQmlApplicationEngine::new();
    let url = QUrl::from_local_file(&QString::from(file.to_string_lossy().as_ref()));
    if let Some(mut engine) = engine.as_mut() {
        // Kante, as the app finds it in development (main.rs `qml_dirs`).
        let kante = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
        engine
            .as_mut()
            .add_import_path(&QString::from(kante.to_string_lossy().as_ref()));

        // A scenario that does not load would leave `exec` waiting for ever.
        engine
            .as_mut()
            .on_object_creation_failed(|_, url| {
                eprintln!("could not load {}", url.to_qstring());
                std::process::exit(1);
            })
            .release();
        engine.as_mut().load(&url);
    }

    app.as_mut().map_or(1, |a| a.exec())
}

/// The editor loads a script of 120 pages and takes a key within the budgets of D-36; run by
/// `make perf` in a release build, where the timings mean something.
#[test]
#[ignore = "timing, run by `make perf` in release"]
fn the_editor_of_120_pages_is_quick() {
    std::env::set_var("QT_QPA_PLATFORM", "offscreen");
    std::env::set_var("QML_XHR_ALLOW_FILE_READ", "1");
    let mut app = crate::application::new();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/perf/script_editor.qml");

    assert_eq!(run_scenario(&mut app, &file), 0);
}

/// `run_scenario`; only the `DEVICE_SCENARIOS` find a broken device id, the others the made-up one.
fn run_on_device(app: &mut UniquePtr<QGuiApplication>, base: &Path, file: &Path) -> i32 {
    if !DEVICE_SCENARIOS.iter().any(|name| file.ends_with(name)) {
        return run_scenario(app, file);
    }

    // Sorting moves files: not on the card the other scenarios read.
    copy_dir(&base.join(MATERIAL_CARD), &base.join(DEVICE_CARD));
    let geraet = base.join("config/klappe/geraet");
    std::fs::write(&geraet, "kaputt").unwrap();
    let code = run_scenario(app, file);
    std::fs::write(&geraet, ABZUG_DEVICE).unwrap();

    code
}

#[test]
fn controller_scenarios_hold() {
    std::env::set_var("QT_QPA_PLATFORM", "offscreen");
    std::env::set_var("QML_XHR_ALLOW_FILE_READ", "1");
    let mut app = crate::application::new();
    // The desktop's native file dialogs need a QApplication (src/application.rs).
    assert!(crate::application::is_widgets(), "not a QApplication");
    let mut failed = Vec::new();

    // The scenarios' temporary folder is this run's own, so runs side by side keep apart.
    let own = own_temp();
    std::fs::create_dir_all(&own).unwrap();
    std::env::set_var("TMPDIR", &own);

    // `tests/controller/export_to.qml` writes here; a run that stopped early may have left it.
    let base = own.join("klappe-export-test");
    let _ = std::fs::remove_dir_all(&base);
    copy_example(&base);
    write_crlf_project(&base);
    write_hervor_project(&base);
    write_schedule_project(&base);
    write_material_card(&base);
    let (report, later) = write_abzug_reports(&base);
    play_offloads_when_marked(&base, report, later);
    let locks = folder_lock_works(&base);
    if locks {
        write_locked_projects(&base);
    }

    // `main_creates.qml` makes the whole window: its recent list, previews and settings go to the
    // test folder, never to the user's.
    for (var, dir) in [
        ("XDG_DATA_HOME", "data"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"),
    ] {
        std::env::set_var(var, base.join(dir));
    }
    // The account file lives in the configuration folder: only after it is the test's own.
    // Its password is asked for in a store in memory, never the system's.
    write_sync_project(&base);
    crate::keystore::use_mock();
    // Its socket for the assistant too; the folder is the user's alone, as the real one.
    let runtime = base.join(RUNTIME_DIR);
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(USER_ONLY)).unwrap();
    std::env::set_var("XDG_RUNTIME_DIR", &runtime);

    for file in scenarios() {
        if !locks && file.ends_with(LOCKED_SCENARIO) {
            eprintln!("skipped {LOCKED_SCENARIO}: locks need a non-root user");
            continue;
        }
        if run_on_device(&mut app, &base, &file) != 0 {
            failed.push(file);
        }
    }

    if failed.is_empty() {
        check_list_exports(&base);
        check_picked_images(&base);
        check_place_answer(&base);
        check_hervor_file(&base);
        check_runtime_socket(&base);
    }
    unlock_projects(&base);
    let _ = std::fs::remove_dir_all(&base);
    // Every scenario writes below `base`; other tests of this process (`overview/tests.rs`) may still
    // keep folders here and remove their own, so only an empty folder goes.
    let _ = std::fs::remove_dir(&own);

    assert!(failed.is_empty(), "scenarios failed: {failed:?}");
}
