//! Files renamed below a folder with an ASC MHL history: the history follows them.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use klappe_mhl::{
    follow_renames, hash_on_disk, write_generation, Author, Entry, MhlError, Process, Renamed,
    Written,
};

const COPY: Author = Author {
    tool: "klappe-abzug",
    process: Process::Transfer,
};
const SORT: Author = Author {
    tool: "klappe",
    process: Process::InPlace,
};
const CLIP: &str = "A001/Tom & C1.NEV";
const SORTED: &str = "DT1/Main/Tom & C1.NEV";

/// A generation with one file and nothing to say.
const ONE: Written = Written {
    listed: 1,
    failed: Vec::new(),
    left_out: Vec::new(),
    unread: Vec::new(),
};

/// A folder with two files an offload wrote into its history.
fn folder(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mhl-renames-{name}"));
    let _ = fs::remove_dir_all(&root);
    for path in [CLIP, "A001/C2.NEV"] {
        put(&root, path, path);
    }
    let entries: Vec<Entry> = [CLIP, "A001/C2.NEV"]
        .into_iter()
        .map(|path| Entry {
            path: path.into(),
            hash: hash_on_disk(&root.join(path)).unwrap(),
            previous: None,
        })
        .collect();
    write_generation(&root, &entries, COPY, at(9)).unwrap();

    root
}

fn at(hour: u32) -> jiff::Timestamp {
    format!("2026-12-17T{hour:02}:00:00Z").parse().unwrap()
}

fn put(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn rename(root: &Path, from: &str, to: &str) -> Renamed {
    let target = root.join(to);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::rename(root.join(from), target).unwrap();

    way(from, to)
}

fn way(from: &str, to: &str) -> Renamed {
    Renamed {
        from: from.into(),
        to: to.into(),
    }
}

fn follow(root: &Path, way: &Renamed, hour: u32) -> Result<Option<Written>, MhlError> {
    let ways = std::slice::from_ref(way);

    follow_renames(root, ways, SORT, at(hour), &mut |_, _| {})
}

/// The text of each generation, oldest first.
fn generations(root: &Path) -> Vec<String> {
    let mut files: Vec<PathBuf> = fs::read_dir(root.join("ascmhl"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "mhl"))
        .collect();
    files.sort();

    files
        .iter()
        .map(|p| fs::read_to_string(p).unwrap())
        .collect()
}

#[test]
fn a_renamed_file_is_verified_under_its_new_path() {
    let root = folder("verified");
    let way = rename(&root, CLIP, SORTED);

    assert_eq!(follow(&root, &way, 10).unwrap(), Some(ONE));

    let found = generations(&root);
    assert_eq!(found.len(), 2);
    let text = &found[1];
    assert!(text.contains("<process>in-place</process>"));
    assert!(text.contains(">klappe</tool>"));
    assert!(text.contains(">DT1/Main/Tom &amp; C1.NEV</path>"));
    assert!(text.contains("<xxh128 action=\"verified\""));
    assert!(text.contains("<previousPath>A001/Tom &amp; C1.NEV</previousPath>"));
    assert_eq!(text.matches("<hash>").count(), 1);
}

/// Cut off and made again, and for a file no generation names: nothing to write.
#[test]
fn what_the_history_says_already_is_not_written_again() {
    let root = folder("again");
    let moved = rename(&root, CLIP, SORTED);
    follow(&root, &moved, 10).unwrap();
    put(&root, "later.wav", "not offloaded");
    let later = rename(&root, "later.wav", "DT1/later.wav");

    assert_eq!(follow(&root, &moved, 11).unwrap(), None);
    assert_eq!(follow(&root, &later, 12).unwrap(), None);

    assert_eq!(generations(&root).len(), 2);
}

#[test]
fn a_file_can_go_there_and_back() {
    let root = folder("back");
    follow(&root, &rename(&root, CLIP, SORTED), 10).unwrap();

    let back = follow(&root, &rename(&root, SORTED, CLIP), 11).unwrap();
    let again = follow(&root, &rename(&root, CLIP, SORTED), 12).unwrap();

    assert_eq!((back, again), (Some(ONE), Some(ONE)));
    let found = generations(&root);
    assert_eq!(found.len(), 4);
    assert!(found[1..].iter().all(|t| t.contains("action=\"verified\"")));
}

/// The new name belonged to a file of the list that is gone by now.
#[test]
fn the_name_of_a_deleted_file_can_be_taken() {
    let root = folder("taken");
    fs::remove_file(root.join("A001/C2.NEV")).unwrap();
    let way = rename(&root, CLIP, "A001/C2.NEV");

    assert_eq!(follow(&root, &way, 10).unwrap(), Some(ONE));

    assert!(generations(&root)[1].contains("<previousPath>A001/Tom &amp; C1.NEV</previousPath>"));
}

/// Generations without their chain are no empty history: that would hide the break.
#[test]
fn a_missing_chain_is_said() {
    let root = folder("chainless");
    fs::remove_file(root.join("ascmhl/ascmhl_chain.xml")).unwrap();
    let way = rename(&root, CLIP, SORTED);

    assert!(follow(&root, &way, 10).is_err());
}

/// A chain cut off inside its last entry, with the end of the file intact.
#[test]
fn a_chain_with_half_an_entry_is_refused() {
    let root = folder("half");
    let chain = root.join("ascmhl/ascmhl_chain.xml");
    let end = "</ascmhldirectory>";
    let half = format!("  <hashlist sequencenr=\"2\">\n    <path>x.mhl</path>\n{end}");
    let text = fs::read_to_string(&chain).unwrap().replace(end, &half);
    fs::write(&chain, text).unwrap();
    let way = rename(&root, CLIP, SORTED);

    assert!(follow(&root, &way, 10).is_err());
    assert_eq!(generations(&root).len(), 1);
}

/// The other program continued the history while the files were read.
#[test]
fn a_generation_written_meanwhile_is_kept() {
    let root = folder("meanwhile");
    let way = rename(&root, CLIP, SORTED);
    put(&root, "A002/C9.NEV", "new");
    let copied = [Entry {
        path: "A002/C9.NEV".into(),
        hash: hash_on_disk(&root.join("A002/C9.NEV")).unwrap(),
        previous: None,
    }];

    let ways = std::slice::from_ref(&way);
    follow_renames(&root, ways, SORT, at(11), &mut |_, _| {
        write_generation(&root, &copied, COPY, at(10)).unwrap();
    })
    .unwrap();

    let chain = fs::read_to_string(root.join("ascmhl/ascmhl_chain.xml")).unwrap();
    assert_eq!(chain.matches("<path>").count(), 3);
    assert!(chain.contains("sequencenr=\"3\""));
}

/// A second card with the same names: its file is a new one, not the sorted one changed.
#[test]
fn a_new_file_at_a_freed_path_is_original() {
    let root = folder("freed");
    let away = rename(&root, CLIP, SORTED);
    follow(&root, &away, 10).unwrap();
    put(&root, CLIP, "of the second card");
    let copied = [Entry {
        path: CLIP.into(),
        hash: hash_on_disk(&root.join(CLIP)).unwrap(),
        previous: None,
    }];

    assert_eq!(write_generation(&root, &copied, COPY, at(11)).unwrap(), ONE);
    let second = rename(&root, CLIP, "DT2/C1.NEV");
    assert_eq!(follow(&root, &second, 12).unwrap(), Some(ONE));

    assert!(generations(&root)[2].contains("action=\"original\""));
}

/// Two files change names in one run: each keeps its own hash.
#[test]
fn files_that_swap_names_keep_their_hashes() {
    let root = folder("swap");
    let (one, two) = (CLIP, "A001/C2.NEV");
    rename(&root, one, "away");
    rename(&root, two, one);
    rename(&root, "away", two);
    let swap = [way(one, two), way(two, one)];
    let two_files = Written { listed: 2, ..ONE };

    let swapped = follow_renames(&root, &swap, SORT, at(10), &mut |_, _| {}).unwrap();
    assert_eq!(swapped, Some(two_files));

    let next = rename(&root, one, SORTED);
    assert_eq!(follow(&root, &next, 11).unwrap(), Some(ONE));
}

/// One file cannot be read: the others are in the list, it is named.
#[test]
fn a_file_that_cannot_be_read_is_named() {
    let root = folder("unread");
    let gone = way("A001/C2.NEV", "DT1/C2.NEV");
    fs::remove_file(root.join("A001/C2.NEV")).unwrap();
    let renamed = [rename(&root, CLIP, SORTED), gone];

    let written = follow_renames(&root, &renamed, SORT, at(10), &mut |_, _| {}).unwrap();

    let unread = vec!["DT1/C2.NEV".to_string()];
    assert_eq!(written, Some(Written { unread, ..ONE }));
}

/// The bytes changed since the offload: said, and written as `failed`.
#[test]
fn a_changed_file_is_said() {
    let root = folder("changed");
    put(&root, CLIP, "other bytes");
    let way = rename(&root, CLIP, SORTED);

    let written = follow(&root, &way, 10).unwrap().unwrap();

    assert_eq!(written.failed, [SORTED]);
    assert!(generations(&root)[1].contains("action=\"failed\""));
}

#[test]
fn without_a_history_none_is_made() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("mhl-renames-none");
    let _ = fs::remove_dir_all(&root);
    put(&root, "a.mov", "a");

    assert_eq!(
        follow(&root, &rename(&root, "a.mov", "b.mov"), 10).unwrap(),
        None
    );

    assert!(!root.join("ascmhl").exists());
}

#[test]
fn a_changed_history_is_not_continued() {
    let root = folder("altered");
    let first = fs::read_dir(root.join("ascmhl"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "mhl"))
        .unwrap();
    fs::write(first, "altered").unwrap();
    let way = rename(&root, CLIP, SORTED);

    assert!(matches!(
        follow(&root, &way, 10),
        Err(MhlError::History { .. })
    ));
    assert_eq!(generations(&root).len(), 1);
}

/// The schema of the standard takes the new generation; skipped without `xmllint`.
#[test]
fn the_generation_validates_against_the_schema() {
    let root = folder("schema");
    follow(&root, &rename(&root, CLIP, SORTED), 10).unwrap();
    let schema = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ASCMHL.xsd");
    let file = root.join("second.xml");
    fs::write(&file, &generations(&root)[1]).unwrap();

    let Ok(out) = Command::new("xmllint")
        .args(["--noout", "--nonet", "--schema"])
        .arg(schema)
        .arg(&file)
        .output()
    else {
        eprintln!("xmllint not found, skipped");
        return;
    };

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
