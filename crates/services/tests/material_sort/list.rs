//! The checksum list (ASC MHL) an offload left in the source: it follows the files.

use klappe_services::{list_warning, sorted_text};

use super::*;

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

    let files = fixture.sort_as(&by_role(), &preview).unwrap();

    assert_eq!(
        sorted_text(
            Language::German,
            files,
            &fixture.materials.take_list_report()
        ),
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

    assert_eq!(fixture.sort(&by_role()).unwrap(), 3);
    let list = fixture.materials.take_list_report();

    assert_eq!(list.changed, ["Ton/T001.WAV"]);
    assert!(list_warning(Language::German, &list).ends_with("verändert: Ton/T001.WAV"));
}

/// The old place of one file is taken: what was found about the others is said all the same.
#[test]
fn a_changed_file_is_named_after_half_an_undo() {
    let fixture = Fixture::new("rotten-undo");
    offload_list(&fixture);
    fixture.sort(&by_role()).unwrap();
    let card = fixture.root.join("card");
    fs::write(card.join("Ton/T001.WAV"), "rotten").unwrap();
    fs::create_dir_all(card.join("A001")).unwrap();
    fs::write(card.join(CLIP), "another").unwrap();

    assert!(fixture.undo().is_err());

    assert_eq!(fixture.materials.take_list_report().changed, [SOUND]);
}

/// A rescan ends the run a crash cut off, and says what it found.
#[test]
fn a_changed_file_is_named_after_a_crash() {
    let fixture = Fixture::new("rotten-crash");
    offload_list(&fixture);
    let project = fixture.root.join("project.klappe");
    let device = klappe_store::this_device(&fixture.root.join("config")).unwrap();
    let way = klappe_store::FileMove {
        from: SOUND.into(),
        to: "Ton/T001.WAV".into(),
    };
    klappe_store::move_file(&fixture.root.join("card"), &way).unwrap();
    let log = klappe_store::MoveLog::new(&fixture.source, &device, vec![way]);
    klappe_store::write_move_log(&project, &log).unwrap();
    fs::write(fixture.root.join("card/Ton/T001.WAV"), "rotten").unwrap();

    fixture.materials.rescan(&fixture.source).unwrap();

    let found = fixture.materials.take_list_report();
    assert_eq!(found.changed, ["Ton/T001.WAV"]);
    assert_eq!(fixture.materials.take_list_report(), Default::default());
}

/// A list another program changed is left as it is; the files are sorted all the same.
#[test]
fn a_list_that_cannot_be_continued_is_said() {
    let fixture = Fixture::new("altered");
    offload_list(&fixture);
    let chain = fixture.root.join("card/ascmhl/ascmhl_chain.xml");
    fs::write(&chain, "<hashlist sequencenr=\"x\"></hashlist>").unwrap();

    assert_eq!(fixture.sort(&by_role()).unwrap(), 3);
    let list = fixture.materials.take_list_report();

    assert!(!list.continued && list.fault.is_some());
    assert_eq!(fixture.undo().unwrap(), 3);
}
