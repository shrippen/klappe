//! Card offloads as material (D-70 A3): the first target of a run of this machine's report
//! becomes a source, once. Invented report and files beside a copy of the example project; the
//! machine files lie in the test folder (`geraet` beside `quellen.yaml`), no variable is set.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use klappe_services::{offload_text, waiting_text, Language, Materials, Offload, Session, Waiting};

const DEVICE: &str = "0a1b2c3d";

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/beispiel.klappe")
}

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

/// A project copy, a machine folder with a device id, and the folders offloads went to.
struct Fixture {
    root: PathBuf,
    session: Session,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("klappe-offload-tests")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        copy_dir(&example(), &root.join("project.klappe"));
        fs::create_dir_all(root.join("config/klappe")).unwrap();
        fs::write(root.join("config/klappe/geraet"), format!("{DEVICE}\n")).unwrap();
        let session = Session::open(&root.join("project.klappe")).unwrap();

        Fixture { root, session }
    }

    fn materials(&self) -> Materials {
        let file = self.root.join("config/klappe/quellen.yaml");

        Materials::new(self.session.dir(), &file, self.session.project())
    }

    /// A target folder holding the invented clip `name`.
    fn target(&self, folder: &str, name: &str) -> PathBuf {
        let dir = self.root.join(folder);
        fs::create_dir_all(dir.join("DT1")).unwrap();
        fs::write(dir.join("DT1").join(name), b"invented").unwrap();

        dir
    }

    /// The report of `device` with these runs: `(id, card, first target, file count, state)`.
    fn report(&self, device: &str, runs: &[(&str, &str, &Path, u64, &str)]) {
        let mut text = String::from("schema: 1\nruns:\n");
        for (id, card, target, count, state) in runs {
            text.push_str(&format!(
                "- id: {id}\n  started: 2026-12-06T09:00:00Z\n  finished: 2026-12-06T09:10:00Z\n  \
                 card: {card}\n  targets:\n  - {}\n  - /backup/ignored\n  file_count: {count}\n  \
                 bytes: 8\n  state: {state}\n  files: []\n",
                target.display()
            ));
        }
        let file = self
            .session
            .dir()
            .join(format!("unterwegs/abzug/{device}.yaml"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
}

#[test]
fn the_first_target_becomes_a_source_that_reads_in_once() {
    let f = Fixture::new("first");
    let rushes = f.target("rushes", "C0001.MP4");
    f.report(DEVICE, &[("run1", "A001", &rushes, 1, "ok")]);
    let materials = f.materials();

    let pending = materials.pending_offloads().unwrap();

    let rows = materials.sources().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "rushes");
    assert_eq!(rows[0].path.as_deref(), Some(rushes.as_path()));
    let expected = Offload {
        run: "run1".into(),
        source: rows[0].id.clone(),
        card: "A001".into(),
        file_count: 1,
    };
    assert_eq!(pending.offloads, vec![expected]);
    assert!(pending.waiting.is_empty());
    materials.rescan(&rows[0].id).unwrap();
    assert_eq!(materials.recordings(&rows[0].id).unwrap().len(), 1);
    materials.mark_offloads_read(&["run1".into()]).unwrap();

    // Read in once, also by a window that opens the project again.
    assert!(materials.pending_offloads().unwrap().offloads.is_empty());
    assert!(f
        .materials()
        .pending_offloads()
        .unwrap()
        .offloads
        .is_empty());
    assert_eq!(materials.sources().unwrap().len(), 1);
}

#[test]
fn a_run_not_read_in_comes_again() {
    let f = Fixture::new("unread");
    let rushes = f.target("rushes", "C0001.MP4");
    f.report(DEVICE, &[("run1", "A001", &rushes, 1, "ok")]);
    let materials = f.materials();

    // The ask makes the source; the read never finishes (quit, crash): nothing is marked.
    assert_eq!(materials.pending_offloads().unwrap().offloads.len(), 1);

    // The next opening: the run is there again, on the same source, none made twice.
    let again = f.materials().pending_offloads().unwrap();
    assert_eq!(again.offloads.len(), 1);
    assert_eq!(materials.sources().unwrap().len(), 1);
    assert_eq!(again.offloads[0].source, materials.sources().unwrap()[0].id);
}

#[test]
fn a_folder_that_is_a_source_already_is_not_added_twice() {
    let f = Fixture::new("known");
    let rushes = f.target("rushes", "C0001.MP4");
    let materials = f.materials();
    // The same folder, spelled another way.
    let id = materials
        .add_source("Rushes von Hand", &rushes.join("DT1/.."))
        .unwrap();
    f.report(DEVICE, &[("run1", "A001", &rushes, 1, "ok")]);

    let pending = materials.pending_offloads().unwrap();

    assert_eq!(pending.offloads.len(), 1);
    assert_eq!(pending.offloads[0].source, id);
    assert_eq!(materials.sources().unwrap().len(), 1);
}

#[test]
fn a_failed_run_is_left_and_a_conflict_counts() {
    let f = Fixture::new("states");
    let rushes = f.target("rushes", "C0001.MP4");
    let other = f.target("zweite", "C0002.MP4");
    f.report(
        DEVICE,
        &[
            ("bad", "A001", &other, 5, "failed"),
            ("odd", "A002", &rushes, 2, "conflict"),
            ("fine", "A003", &rushes, 3, "ok"),
        ],
    );
    let materials = f.materials();

    let pending = materials.pending_offloads().unwrap();

    // Two runs onto one folder: one source for both, the failed run is not asked for.
    let runs: Vec<&str> = pending.offloads.iter().map(|o| o.run.as_str()).collect();
    assert_eq!(runs, ["odd", "fine"]);
    assert_eq!(pending.offloads[0].source, pending.offloads[1].source);
    assert_eq!(materials.sources().unwrap().len(), 1);
}

#[test]
fn a_target_that_is_not_there_waits_for_its_drive() {
    let f = Fixture::new("away");
    let rushes = f.root.join("rushes");
    f.report(DEVICE, &[("run1", "A001", &rushes, 1, "ok")]);
    let materials = f.materials();

    let waiting = materials.pending_offloads().unwrap();
    assert!(waiting.offloads.is_empty());
    let expected = Waiting {
        run: "run1".into(),
        card: "A001".into(),
        target: rushes.clone(),
    };
    assert_eq!(waiting.waiting, vec![expected.clone()]);
    assert_eq!(
        waiting_text(Language::German, &expected),
        format!("Abzug A001 wartet auf {}", rushes.display())
    );
    assert!(materials.sources().unwrap().is_empty());

    f.target("rushes", "C0001.MP4");
    let plugged = materials.pending_offloads().unwrap();
    assert_eq!(plugged.offloads.len(), 1);
    assert!(plugged.waiting.is_empty());
}

/// `src` is a folder beside the tests' working directory: a relative path that exists. The
/// report holds absolute folders; a relative one is not read as one of this machine.
#[test]
fn a_relative_target_is_left_alone() {
    let f = Fixture::new("relative");
    f.report(DEVICE, &[("run1", "A001", Path::new("src"), 1, "ok")]);
    let materials = f.materials();

    let pending = materials.pending_offloads().unwrap();

    assert!(pending.offloads.is_empty());
    assert!(pending.waiting.is_empty());
    assert!(materials.sources().unwrap().is_empty());
}

#[test]
fn only_the_report_of_this_machine_counts() {
    let f = Fixture::new("device");
    let rushes = f.target("rushes", "C0001.MP4");
    f.report("ffffffff", &[("run1", "A001", &rushes, 1, "ok")]);
    let materials = f.materials();

    assert!(materials.pending_offloads().unwrap().offloads.is_empty());
    assert!(materials.offload_stamp().is_none());
    assert!(materials.sources().unwrap().is_empty());

    f.report(DEVICE, &[("run1", "A001", &rushes, 1, "ok")]);
    assert!(materials.offload_stamp().is_some());
}

#[test]
fn a_report_of_a_newer_schema_is_refused_not_read() {
    let f = Fixture::new("newer");
    let file = f
        .session
        .dir()
        .join(format!("unterwegs/abzug/{DEVICE}.yaml"));
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "schema: 2\nruns: []\n").unwrap();

    let err = f.materials().pending_offloads().unwrap_err();

    assert!(err.to_string().contains("newer"), "{err}");
}

#[test]
fn the_notice_names_the_card_and_the_files() {
    assert_eq!(
        offload_text(Language::German, "A001", 240),
        "Abzug A001 eingelesen: 240 Datei(en)"
    );
}
