//! The ASC MHL history `klappe-abzug` writes into each target.

#![allow(clippy::expect_used)]

mod common;

use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The generation files in `<target>/ascmhl`, oldest first.
fn mhl_files(target: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(target.join("ascmhl"))
        .expect("ascmhl folder")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "mhl"))
        .collect();
    found.sort();
    found
}

/// The first `<tag attrs>text</tag>` in `text` as `(attrs, text)`.
fn element<'a>(text: &'a str, tag: &str) -> (&'a str, &'a str) {
    let open = text.find(&format!("<{tag} ")).expect("open tag") + tag.len() + 2;
    let attrs_end = text[open..].find('>').expect("tag end") + open;
    let close = text[attrs_end..]
        .find(&format!("</{tag}>"))
        .expect("close tag")
        + attrs_end;
    (&text[open..attrs_end], &text[attrs_end + 1..close])
}

/// `(path, action, xxh128)` of every `<hash>` in a generation.
fn mhl_entries(path: &Path) -> Vec<(String, String, String)> {
    let text = fs::read_to_string(path).expect("read mhl");
    text.split("<hash>")
        .skip(1)
        .map(|block| {
            let (_, name) = element(block, "path");
            let (attrs, hash) = element(block, "xxh128");
            let action = attrs
                .split("action=\"")
                .nth(1)
                .and_then(|a| a.split('"').next())
                .expect("action");
            (name.to_string(), action.to_string(), hash.to_string())
        })
        .collect()
}

fn chain_numbers(target: &Path) -> Vec<String> {
    let text = fs::read_to_string(target.join("ascmhl/ascmhl_chain.xml")).expect("chain");
    text.split("sequencenr=\"")
        .skip(1)
        .map(|part| part.split('"').next().expect("number").to_string())
        .collect()
}

#[test]
fn an_offload_writes_an_mhl_history_in_each_target() {
    let sb = Sandbox::new("mhl-first");
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());

    for target in [&a, &b] {
        let files = mhl_files(target);
        assert_eq!(files.len(), 1);
        let name = files[0].file_name().expect("name").to_string_lossy();
        let root = target.file_name().expect("root").to_string_lossy();
        assert!(name.starts_with(&format!("0001_{root}_")), "{name}");
        assert!(name.ends_with("Z.mhl"), "{name}");
        assert_eq!(chain_numbers(target), ["1"]);
        let chain = fs::read_to_string(target.join("ascmhl/ascmhl_chain.xml")).expect("chain");
        assert!(chain.contains(&format!("<path>{name}</path>")), "{chain}");
        assert!(chain.contains("<c4>c4"), "{chain}");
        let entries = mhl_entries(&files[0]);
        assert_eq!(entries.len(), CARD_FILES.len());
        assert!(entries.iter().all(|(_, action, _)| action == "original"));
    }
}

#[test]
fn mhl_hashes_equal_the_manifests() {
    let sb = Sandbox::new("mhl-equal");
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());

    for target in [&a, &b] {
        let manifest = &manifests(target)[0];
        let mut from_manifest: Vec<(String, String)> = manifest["files"]
            .as_sequence()
            .expect("files")
            .iter()
            .map(|f| {
                let path = f["path"].as_str().expect("path");
                let hash = f["hash"].as_str().expect("hash");
                (path.to_string(), hash.to_string())
            })
            .collect();
        let mut from_mhl: Vec<(String, String)> = mhl_entries(&mhl_files(target)[0])
            .into_iter()
            .map(|(path, _, hash)| (path, hash))
            .collect();
        from_manifest.sort();
        from_mhl.sort();
        assert_eq!(from_mhl, from_manifest);
    }
}

#[test]
fn a_second_run_adds_a_generation_and_verifies() {
    let sb = Sandbox::new("mhl-second");
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());
    assert!(sb.abzug(&[&a, &b]).status.success());

    for target in [&a, &b] {
        let files = mhl_files(target);
        assert_eq!(files.len(), 2);
        let second_name = files[1].file_name().expect("name").to_string_lossy();
        assert!(second_name.starts_with("0002_"), "{second_name}");
        assert_eq!(chain_numbers(target), ["1", "2"]);
        let first = mhl_entries(&files[0]);
        let second = mhl_entries(&files[1]);
        assert!(second.iter().all(|(_, action, _)| action == "verified"));
        let old: Vec<_> = first.iter().map(|(p, _, h)| (p, h)).collect();
        let new: Vec<_> = second.iter().map(|(p, _, h)| (p, h)).collect();
        assert_eq!(old, new);
    }
}

/// A file that was in an earlier generation with another hash reads `failed`, as in the
/// reference tool.
#[test]
fn a_changed_file_is_failed_in_the_next_generation() {
    let sb = Sandbox::new("mhl-failed");
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());
    for target in [&a, &b] {
        fs::remove_file(target.join("CARD01/notes.txt")).expect("remove");
    }
    fs::write(sb.card().join("notes.txt"), b"changed on the card").expect("write");
    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    let text = stdout(&out);
    for target in [&a, &b] {
        let at = target.join("CARD01/notes.txt").display().to_string();
        assert!(
            text.contains(&format!("differs from an earlier generation: {at}")),
            "{text}"
        );
    }

    let latest = mhl_entries(&mhl_files(&a)[1]);
    let notes = latest
        .iter()
        .find(|e| e.0 == "CARD01/notes.txt")
        .expect("notes");
    assert_eq!(notes.1, "failed");
    assert_eq!(notes.2, hex_of(b"changed on the card"));
    let verified = latest.iter().filter(|e| e.1 == "verified").count();
    assert_eq!(verified, CARD_FILES.len() - 1);
}

#[test]
fn awkward_names_are_escaped_and_read_back() {
    let sb = Sandbox::new("mhl-escape");
    let (a, b) = (sb.target("A"), sb.target("B"));
    fs::write(sb.card().join("Tom & <Jerry> \u{fc}.mov"), b"cartoon").expect("write");
    assert!(sb.abzug(&[&a, &b]).status.success());
    assert!(sb.abzug(&[&a, &b]).status.success());

    let files = mhl_files(&a);
    let text = fs::read_to_string(&files[0]).expect("read");
    assert!(
        text.contains("CARD01/Tom &amp; &lt;Jerry&gt; \u{fc}.mov</path>"),
        "{text}"
    );
    // Read back from the first generation: the second says verified, not original.
    let second = mhl_entries(&files[1]);
    let entry = second
        .iter()
        .find(|e| e.0.contains("Jerry"))
        .expect("entry");
    assert_eq!(entry.1, "verified");
    assert_eq!(entry.2, hex_of(b"cartoon"));
}

#[test]
fn a_conflict_stays_out_of_the_mhl() {
    let sb = Sandbox::new("mhl-conflict");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let other = b.join("CARD01/A001/clip1.mov");
    fs::create_dir_all(other.parent().expect("parent")).expect("mkdir");
    fs::write(&other, b"FIRST CLIP, SOME BYTES").expect("write");
    assert!(!sb.abzug(&[&a, &b]).status.success());

    let in_a = mhl_entries(&mhl_files(&a)[0]);
    let in_b = mhl_entries(&mhl_files(&b)[0]);
    assert_eq!(in_a.len(), CARD_FILES.len());
    assert_eq!(in_b.len(), CARD_FILES.len() - 1);
    assert!(in_b.iter().all(|e| e.0 != "CARD01/A001/clip1.mov"));
}

/// Checks the generations and the chain against the schemas of the ASC MHL repository
/// (`tests/fixtures`); skipped without `xmllint`.
#[test]
fn the_mhl_files_validate_against_the_schemas() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let valid = |schema: &str, file: &Path| {
        Command::new("xmllint")
            .arg("--noout")
            .arg("--schema")
            .arg(fixtures.join(schema))
            .arg(file)
            .output()
    };
    let Ok(probe) = valid("ASCMHL.xsd", &fixtures.join("ref-0001.mhl")) else {
        return;
    };
    assert!(probe.status.success(), "reference file: {probe:?}");

    let sb = Sandbox::new("mhl-schema");
    let (a, b) = (sb.target("A"), sb.target("B"));
    fs::write(sb.card().join("Tom & <Jerry> \u{fc}.mov"), b"cartoon").expect("write");
    assert!(sb.abzug(&[&a, &b]).status.success());
    assert!(sb.abzug(&[&a, &b]).status.success());
    for file in mhl_files(&a) {
        let out = valid("ASCMHL.xsd", &file).expect("xmllint");
        assert!(out.status.success(), "{}: {out:?}", file.display());
    }
    let chain = a.join("ascmhl/ascmhl_chain.xml");
    let out = valid("ASCMHLDirectory.xsd", &chain).expect("xmllint");
    assert!(out.status.success(), "{out:?}");
}

/// On exFAT, NTFS or APFS `Dreh` and `dreh` are one folder: two targets that differ only in
/// case would write into each other.
#[test]
fn targets_that_differ_only_in_case_are_refused() {
    let sb = Sandbox::new("case-targets");
    let a = sb.target("t/Dreh");
    let b = sb.target("t/dreh");
    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!a.exists() && !b.exists());
}

/// Two card files whose paths differ only in case land on one file on such a target.
#[test]
fn card_files_that_differ_only_in_case_are_refused() {
    let sb = Sandbox::new("case-files");
    fs::write(sb.card().join("A001/CLIP1.MOV"), b"upper case twin").expect("write twin");
    // A card folder that ignores case itself (NTFS, APFS) cannot hold both files.
    let names = fs::read_dir(sb.card().join("A001")).expect("list").count();
    if names < 3 {
        return;
    }
    let a = sb.target("A");
    let b = sb.target("B");
    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!a.exists() && !b.exists());
}

/// The card's folder typed in other case is the card itself on exFAT: refused.
#[test]
fn a_target_on_the_card_in_other_case_is_refused() {
    let sb = Sandbox::new("case-card");
    let a = sb.target("A");
    let sneaky = sb.root.join("card01").join("kopie");
    let out = sb.abzug(&[&a, &sneaky]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!sneaky.exists());
}

/// Greek capital sigma folds to `σ` letter by letter, as exFAT and NTFS compare.
#[test]
fn targets_with_a_final_sigma_are_compared_letter_by_letter() {
    let sb = Sandbox::new("case-sigma");
    let a = sb.target("t/ΟΔΟΣ");
    let b = sb.target("t/οδοσ");
    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
}

/// A second run after `spoil` damaged target A's history: A reports it and gets no new
/// generation, B and both manifests are done.
fn second_run_after_spoiling_a(
    name: &str,
    spoil: impl Fn(&Path),
) -> (Sandbox, PathBuf, PathBuf, String) {
    let sb = Sandbox::new(name);
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());
    spoil(&a.join("ascmhl"));
    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    let text = stdout(&out);
    (sb, a, b, text)
}

fn assert_a_alone_failed(a: &Path, b: &Path, text: &str, generations_in_a: usize) {
    assert!(text.contains("ASC MHL"), "{text}");
    assert!(
        text.contains(&a.join("ascmhl").display().to_string()),
        "{text}"
    );
    assert!(!text.contains("cannot use the report"), "{text}");
    assert!(
        !text.contains(&b.join("ascmhl").display().to_string()),
        "{text}"
    );
    assert_eq!(manifests(a).len(), 2);
    assert_eq!(manifests(b).len(), 2);
    assert_eq!(mhl_files(b).len(), 2);
    assert_eq!(mhl_files(a).len(), generations_in_a);
}

#[test]
fn a_changed_generation_stops_that_target_only() {
    let (_sb, a, b, text) = second_run_after_spoiling_a("mhl-changed", |dir| {
        let first = fs::read_dir(dir)
            .expect("dir")
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|e| e == "mhl"))
            .expect("generation");
        let mut bytes = fs::read(&first).expect("read");
        bytes.extend_from_slice(b"<!-- edited -->\n");
        fs::write(first, bytes).expect("write");
    });
    assert_a_alone_failed(&a, &b, &text, 1);
    assert!(text.contains("changed"), "{text}");
}

#[test]
fn a_truncated_chain_stops_that_target_only() {
    let (_sb, a, b, text) = second_run_after_spoiling_a("mhl-truncated", |dir| {
        let chain = dir.join("ascmhl_chain.xml");
        let bytes = fs::read(&chain).expect("read");
        fs::write(&chain, &bytes[..bytes.len() / 2]).expect("write");
    });
    assert_a_alone_failed(&a, &b, &text, 1);
}

#[test]
fn a_missing_generation_stops_that_target_only() {
    let (_sb, a, b, text) = second_run_after_spoiling_a("mhl-missing", |dir| {
        for file in fs::read_dir(dir).expect("dir").flatten() {
            if file.path().extension().is_some_and(|e| e == "mhl") {
                fs::remove_file(file.path()).expect("remove");
            }
        }
    });
    assert_a_alone_failed(&a, &b, &text, 0);
}

#[test]
fn an_unreadable_chain_stops_that_target_only() {
    let (_sb, a, b, text) = second_run_after_spoiling_a("mhl-unreadable", |dir| {
        let chain = dir.join("ascmhl_chain.xml");
        fs::remove_file(&chain).expect("remove");
        fs::create_dir(&chain).expect("a folder where the chain should be");
    });
    assert_a_alone_failed(&a, &b, &text, 1);
}

#[test]
fn a_name_with_control_characters_leaves_only_itself_out() {
    let sb = Sandbox::new("mhl-control");
    let (a, b) = (sb.target("A"), sb.target("B"));
    fs::write(sb.card().join("bad\u{1}name.txt"), b"x").expect("write");
    // U+0085 is allowed in XML 1.0.
    fs::write(sb.card().join("next\u{85}line.txt"), b"y").expect("write");
    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    let text = stdout(&out);
    assert!(text.contains("ASC MHL"), "{text}");
    assert!(text.contains("bad\u{1}name.txt"), "{text}");

    for target in [&a, &b] {
        let entries = mhl_entries(&mhl_files(target)[0]);
        assert_eq!(entries.len(), CARD_FILES.len() + 1);
        assert!(entries.iter().any(|e| e.0 == "CARD01/next\u{85}line.txt"));
        assert!(entries.iter().all(|e| !e.0.contains('\u{1}')));
    }
}
