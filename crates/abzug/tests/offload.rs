//! Runs the `klappe-abzug` binary on a fake card. Every test works in its own folder
//! under Cargo's `CARGO_TARGET_TMPDIR` (not /tmp), offscreen by nature.

#![allow(clippy::expect_used)]

use serde_norway::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};
use twox_hash::XxHash3_128;

const CARD_FILES: &[(&str, &[u8])] = &[
    ("A001/clip1.mov", b"first clip, some bytes"),
    ("A001/clip2.mov", b"second clip, other bytes"),
    ("notes.txt", b"root file"),
    ("B002/deep/er/clip3.mov", b"third clip"),
];

/// A test's private folder, removed at the end.
struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        // Cargo's folder for test files: under the target folder, never /tmp, on every system.
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("klappe-abzug-tests")
            .join(format!("{name}-{}-{nanos}", std::process::id()));
        let sandbox = Self { root };
        for (rel, data) in CARD_FILES {
            let path = sandbox.card().join(rel);
            fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            fs::write(path, data).expect("write card file");
        }
        sandbox
    }

    fn card(&self) -> PathBuf {
        self.root.join("CARD01")
    }

    fn target(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    /// A Klappe project folder: it holds `projekt.toml`.
    fn project(&self) -> PathBuf {
        let dir = self.root.join("projekt");
        fs::create_dir_all(&dir).expect("mkdir project");
        fs::write(dir.join("projekt.toml"), "format_version = 5\n").expect("projekt.toml");
        dir
    }

    fn abzug(&self, targets: &[&PathBuf]) -> Output {
        self.abzug_with(&[], targets)
    }

    fn abzug_with(&self, extra: &[&str], targets: &[&PathBuf]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_klappe-abzug"));
        cmd.env("XDG_CONFIG_HOME", self.root.join("config"));
        cmd.arg("--quelle").arg(self.card());
        for target in targets {
            cmd.arg("--ziel").arg(target);
        }
        cmd.args(extra);
        cmd.output().expect("run klappe-abzug")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn hex_of(data: &[u8]) -> String {
    format!("{:032x}", XxHash3_128::oneshot(data))
}

/// The manifests below `dir` (any depth), parsed.
fn manifests(dir: &Path) -> Vec<Value> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).expect("read_dir").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("abzug-") && name.ends_with(".yaml") {
                let text = fs::read_to_string(&path).expect("read manifest");
                found.push(serde_norway::from_str(&text).expect("manifest yaml"));
            }
        }
    }
    found
}

#[test]
fn copies_to_two_targets_with_hashes() {
    let sb = Sandbox::new("two-targets");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let out = sb.abzug(&[&a, &b]);
    assert!(out.status.success(), "{}", stdout(&out));

    for target in [&a, &b] {
        for (rel, data) in CARD_FILES {
            let copy = fs::read(target.join("CARD01").join(rel)).expect("copied file");
            assert_eq!(&copy, data, "{rel}");
        }
        let found = manifests(target);
        assert_eq!(found.len(), 1);
        let files = found[0]["files"].as_sequence().expect("files");
        assert_eq!(files.len(), CARD_FILES.len());
        for file in files {
            let path = file["path"].as_str().expect("path");
            let (_, data) = CARD_FILES
                .iter()
                .find(|(rel, _)| path == format!("CARD01/{rel}"))
                .expect("known file");
            assert_eq!(file["hash"].as_str(), Some(hex_of(data).as_str()));
            assert_eq!(file["algorithm"].as_str(), Some("xxh3-128"));
            assert_eq!(file["state"].as_str(), Some("ok"));
        }
    }
    // The card is untouched and no part files remain.
    for (rel, data) in CARD_FILES {
        assert_eq!(&fs::read(sb.card().join(rel)).expect("card file"), data);
    }
    assert!(!a.join("CARD01/A001/clip1.mov.abzug-teil").exists());
}

#[test]
fn second_run_skips_everything() {
    let sb = Sandbox::new("resume");
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());
    let out = sb.abzug(&[&a, &b]);
    assert!(out.status.success(), "{}", stdout(&out));
    let text = stdout(&out);
    assert!(text.contains("0 copies written, 8 already there"), "{text}");
    assert_eq!(manifests(&a).len(), 2);
}

#[test]
fn resumes_after_a_lost_file() {
    let sb = Sandbox::new("lost-file");
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());
    fs::remove_file(b.join("CARD01/notes.txt")).expect("remove");
    let out = sb.abzug(&[&a, &b]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(stdout(&out).contains("1 copies written, 7 already there"));
    assert_eq!(
        fs::read(b.join("CARD01/notes.txt")).expect("restored"),
        b"root file"
    );
}

#[test]
fn conflict_is_reported_and_not_overwritten() {
    let sb = Sandbox::new("conflict");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let other = b.join("CARD01/A001/clip1.mov");
    fs::create_dir_all(other.parent().expect("parent")).expect("mkdir");
    // Same size as the card's file, different content.
    fs::write(&other, b"FIRST CLIP, SOME BYTES").expect("write");

    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success());
    let text = stdout(&out);
    assert!(text.contains("1 conflicts"), "{text}");
    assert_eq!(fs::read(&other).expect("read"), b"FIRST CLIP, SOME BYTES");
    // The other files still came through, at both targets.
    assert_eq!(
        fs::read(a.join("CARD01/A001/clip1.mov")).expect("a"),
        CARD_FILES[0].1
    );
    assert_eq!(
        fs::read(b.join("CARD01/notes.txt")).expect("b"),
        b"root file"
    );

    let found = manifests(&b);
    let states: Vec<_> = found[0]["files"]
        .as_sequence()
        .expect("files")
        .iter()
        .filter(|f| f["state"].as_str() == Some("conflict"))
        .collect();
    assert_eq!(states.len(), 1);
}

#[test]
fn different_size_is_a_conflict_too() {
    let sb = Sandbox::new("conflict-size");
    let (a, b) = (sb.target("A"), sb.target("B"));
    fs::create_dir_all(b.join("CARD01")).expect("mkdir");
    fs::write(b.join("CARD01/notes.txt"), b"x").expect("write");
    let out = sb.abzug(&[&a, &b]);
    assert!(!out.status.success());
    assert_eq!(fs::read(b.join("CARD01/notes.txt")).expect("read"), b"x");
}

#[test]
fn project_report_keeps_both_runs() {
    let sb = Sandbox::new("project");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let project = sb.project();
    let project_arg = project.to_string_lossy().into_owned();
    for _ in 0..2 {
        let out = sb.abzug_with(&["--projekt", &project_arg], &[&a, &b]);
        assert!(out.status.success(), "{}", stdout(&out));
    }

    let device = fs::read_to_string(sb.root.join("config/klappe/geraet")).expect("device file");
    let device = device.trim();
    assert_eq!(device.len(), 8);
    assert!(device
        .bytes()
        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)));

    let path = project
        .join("unterwegs/abzug")
        .join(format!("{device}.yaml"));
    let report: Value =
        serde_norway::from_str(&fs::read_to_string(path).expect("report")).expect("report yaml");
    assert_eq!(report["schema"].as_u64(), Some(1));
    let runs = report["runs"].as_sequence().expect("runs");
    assert_eq!(runs.len(), 2);
    assert_ne!(runs[0]["id"], runs[1]["id"]);
    for run in runs {
        assert_eq!(run["card"].as_str(), Some("CARD01"));
        assert_eq!(run["state"].as_str(), Some("ok"));
        assert_eq!(run["file_count"].as_u64(), Some(CARD_FILES.len() as u64));
        assert_eq!(run["targets"].as_sequence().expect("targets").len(), 2);
        assert_eq!(
            run["files"].as_sequence().expect("files").len(),
            CARD_FILES.len()
        );
    }
}

#[test]
fn one_target_is_refused() {
    let sb = Sandbox::new("one-target");
    let a = sb.target("A");
    let out = sb.abzug(&[&a]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("at least two targets"), "{err}");
    assert!(!a.exists());

    let out = sb.abzug_with(&["--nur-ein-ziel", "ja"], &[&a]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(a.join("CARD01/notes.txt").exists());
}

#[test]
fn template_sorts_by_date_and_label() {
    let sb = Sandbox::new("template");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let out = sb.abzug_with(
        &["--vorlage", "{datum}/{karte}/{pfad}", "--karte", "Kamera-A"],
        &[&a, &b],
    );
    assert!(out.status.success(), "{}", stdout(&out));

    let day = fs::read_dir(&a)
        .expect("read_dir")
        .flatten()
        .find(|e| e.path().is_dir())
        .expect("a date folder")
        .file_name()
        .to_string_lossy()
        .into_owned();
    let bytes = day.as_bytes();
    assert!(
        day.len() == 10 && bytes[4] == b'-' && bytes[7] == b'-',
        "{day}"
    );
    assert!(a.join(&day).join("Kamera-A/A001/clip1.mov").exists());
    assert!(b.join(&day).join("Kamera-A/notes.txt").exists());
}

#[test]
fn template_escaping_the_target_is_rejected() {
    let sb = Sandbox::new("escape");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let out = sb.abzug_with(&["--vorlage", "../{karte}"], &[&a, &b]);
    assert!(!out.status.success());
    assert!(!a.exists());
}

/// Without a target nothing is copied, so the run must not count as done (else the card
/// could be wiped with no copy anywhere).
#[test]
fn no_target_is_refused() {
    let sb = Sandbox::new("no-target");
    let project = sb.project();
    let project_arg = project.to_str().expect("utf-8 path");
    let out = sb.abzug_with(&["--nur-ein-ziel", "ja", "--projekt", project_arg], &[]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!project.join("unterwegs").exists());
}

/// The same folder twice is one copy, not two.
#[test]
fn the_same_target_twice_is_refused() {
    let sb = Sandbox::new("same-target");
    let a = sb.target("A");
    fs::create_dir_all(&a).expect("mkdir");
    let again = a.join(".");
    let out = sb.abzug(&[&a, &again]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!a.join("CARD01").exists());
}

/// A target inside the card would write onto the card.
#[test]
fn a_target_on_the_card_is_refused() {
    let sb = Sandbox::new("target-on-card");
    let (a, inside) = (sb.target("A"), sb.card().join("copy"));
    let out = sb.abzug(&[&a, &inside]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!inside.exists());
}

/// The manifest lies at the target's root, whatever folders the template makes: with
/// `{datum}` first, files of one card may land under several days.
#[test]
fn the_manifest_lies_at_the_target_root() {
    let sb = Sandbox::new("manifest-root");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let out = sb.abzug_with(&["--vorlage", "{datum}/{karte}/{pfad}"], &[&a, &b]);
    assert!(out.status.success(), "{}", stdout(&out));
    let at_root: Vec<_> = fs::read_dir(&a)
        .expect("read_dir")
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("abzug-"))
        .collect();
    assert_eq!(at_root.len(), 1);
}

/// A template without `{pfad}` can put two card files on one path: refused before copying,
/// else the second would read as a conflict with a file this run wrote itself.
#[test]
fn a_template_that_joins_two_files_is_refused() {
    let sb = Sandbox::new("same-name");
    fs::write(sb.card().join("B002/clip1.mov"), b"another clip1").expect("write");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let out = sb.abzug_with(&["--vorlage", "{karte}/{datei}"], &[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!a.join("CARD01").exists());
}

/// A target that fails at the end (its manifest cannot be written) must not cost the other
/// target its manifest, nor the summary.
#[cfg(unix)]
#[test]
fn a_failed_manifest_keeps_the_other_target() {
    use std::os::unix::fs::PermissionsExt;
    let sb = Sandbox::new("manifest-fails");
    let (a, b) = (sb.target("A"), sb.target("B"));
    assert!(sb.abzug(&[&a, &b]).status.success());
    // A second run skips every file; only the manifest is written, and A refuses it.
    fs::set_permissions(&a, fs::Permissions::from_mode(0o555)).expect("chmod");
    if fs::write(a.join("probe"), b"x").is_ok() {
        // Root writes anyway: nothing to test here.
        return;
    }
    let out = sb.abzug(&[&a, &b]);
    fs::set_permissions(&a, fs::Permissions::from_mode(0o755)).expect("chmod back");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stdout(&out).contains("manifest"), "{}", stdout(&out));
    assert_eq!(manifests(&b).len(), 2);
}

/// A project report that cannot be written comes after the copies: the summary with its
/// problems is still printed.
#[cfg(unix)]
#[test]
fn a_failed_project_report_keeps_the_summary() {
    use std::os::unix::fs::PermissionsExt;
    let sb = Sandbox::new("report-fails");
    let project = sb.project();
    fs::set_permissions(&project, fs::Permissions::from_mode(0o555)).expect("chmod");
    if fs::write(project.join("probe"), b"x").is_ok() {
        // Root writes anyway: nothing to test here.
        return;
    }
    let (a, b) = (sb.target("A"), sb.target("B"));
    let project_arg = project.to_str().expect("utf-8 path");
    let out = sb.abzug_with(&["--projekt", project_arg], &[&a, &b]);
    fs::set_permissions(&project, fs::Permissions::from_mode(0o755)).expect("chmod back");
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stdout(&out).contains("4 files"), "{}", stdout(&out));
    assert!(stdout(&out).contains("project report"), "{}", stdout(&out));
}

/// `..` behind a folder that does not exist yet must not lead a target onto the card.
#[test]
fn a_target_through_a_missing_folder_onto_the_card_is_refused() {
    let sb = Sandbox::new("dotdot-target");
    let a = sb.target("A");
    let sneaky = sb.root.join("neu/../CARD01/kopie");
    let out = sb.abzug(&[&a, &sneaky]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!sb.card().join("kopie").exists());
}

/// A folder without `projekt.toml` is no project: a typo must not make a report elsewhere.
#[test]
fn a_folder_without_a_project_is_refused() {
    let sb = Sandbox::new("no-project");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let typo = sb.root.join("projket");
    let typo_arg = typo.to_str().expect("utf-8 path");
    let out = sb.abzug_with(&["--projekt", typo_arg], &[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!typo.exists());
    assert!(!a.exists());
}

/// `..` behind a link goes up from where the link points: a link into the card followed by
/// `..` is a target on the card.
#[cfg(unix)]
#[test]
fn a_target_through_a_link_onto_the_card_is_refused() {
    let sb = Sandbox::new("link-target");
    let home = sb.root.join("home");
    fs::create_dir_all(&home).expect("mkdir");
    std::os::unix::fs::symlink(sb.card().join("A001"), home.join("link")).expect("symlink");
    let a = sb.target("A");
    let sneaky = home.join("link/../kopie");
    let out = sb.abzug(&[&a, &sneaky]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!sb.card().join("kopie").exists());
}

/// A missing folder, `..` and then a link into the card: the folder is made while copying,
/// and the link leads onto the card.
#[cfg(unix)]
#[test]
fn a_target_through_a_missing_folder_and_a_link_is_refused() {
    let sb = Sandbox::new("missing-link-target");
    let home = sb.root.join("home");
    fs::create_dir_all(&home).expect("mkdir");
    std::os::unix::fs::symlink(sb.card().join("A001"), home.join("link")).expect("symlink");
    let a = sb.target("A");
    let sneaky = home.join("neu/../link/../kopie");
    let out = sb.abzug(&[&a, &sneaky]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!sb.card().join("kopie").exists());
}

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
    assert!(sb.abzug(&[&a, &b]).status.success());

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
