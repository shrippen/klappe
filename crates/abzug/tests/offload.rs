//! Runs the `klappe-abzug` binary on a fake card. Every test works in its own folder
//! under Cargo's `CARGO_TARGET_TMPDIR` (not /tmp), offscreen by nature.

#![allow(clippy::expect_used)]

mod common;

use common::*;
use serde_norway::Value;
use std::fs;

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
        .find(|e| e.path().is_dir() && e.file_name() != "ascmhl")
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

/// Beside as on the card by default; in `Proxy/`, where DaVinci Resolve looks, on request.
#[test]
fn proxies_are_sorted_only_on_request() {
    let sb = Sandbox::new("proxies");
    fs::write(sb.card().join("A001/clip1.nev"), b"camera original").expect("write");
    let (a, b) = (sb.target("A"), sb.target("B"));
    let (c, d) = (sb.target("C"), sb.target("D"));

    let out = sb.abzug(&[&a, &b]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(a.join("CARD01/A001/clip1.mov").is_file());
    assert!(!a.join("CARD01/A001/Proxy").exists());

    let out = sb.abzug_with(&["--proxys", "ordner"], &[&c, &d]);
    assert!(out.status.success(), "{}", stdout(&out));
    for target in [&c, &d] {
        let clips = target.join("CARD01/A001");
        assert_eq!(
            fs::read(clips.join("Proxy/clip1.mov")).expect("proxy"),
            CARD_FILES[0].1
        );
        assert!(clips.join("clip1.nev").is_file());
        assert!(!clips.join("clip1.mov").exists());
        // No original of that name: a clip of its own.
        assert!(clips.join("clip2.mov").is_file());
    }
}

/// The card has the proxy folder already: refused before copying, with the advice that helps.
#[test]
fn a_proxy_that_is_there_already_is_refused() {
    let sb = Sandbox::new("proxies-there");
    fs::write(sb.card().join("A001/clip1.nev"), b"camera original").expect("write");
    fs::create_dir_all(sb.card().join("A001/Proxy")).expect("mkdir");
    fs::write(sb.card().join("A001/Proxy/clip1.mov"), b"another proxy").expect("write");
    let (a, b) = (sb.target("A"), sb.target("B"));

    let out = sb.abzug_with(&["--proxys", "ordner"], &[&a, &b]);

    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("do not sort the proxies"), "{text}");
    assert!(!text.contains("{pfad}"), "{text}");
    assert!(!a.join("CARD01").exists());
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
    // A card folder that ignores case itself (NTFS, APFS) kept one file: the twin overwrote it.
    let first = fs::read(sb.card().join("A001/clip1.mov")).expect("read clip1");
    if first != CARD_FILES[0].1 {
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

/// A link inside a target, named as a folder the template makes, can lead onto the card:
/// `v1/CARD01 -> <card>/A001` with `{karte}/{pfad}` would write `A001/A001/…` on the card.
#[cfg(unix)]
#[test]
fn a_link_inside_a_target_onto_the_card_is_refused() {
    let sb = Sandbox::new("inner-link");
    let a = sb.target("v1");
    let b = sb.target("v2");
    fs::create_dir_all(&a).expect("mkdir");
    std::os::unix::fs::symlink(sb.card().join("A001"), a.join("CARD01")).expect("symlink");
    let out = sb.abzug_with(&["--vorlage", "{karte}/{pfad}"], &[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!sb.card().join("A001/A001").exists());
    assert!(!b.exists());
}

/// A link with the name of the part file: creating the part must not follow it and empty
/// the card file.
#[cfg(unix)]
#[test]
fn a_part_file_link_onto_the_card_is_not_followed() {
    let sb = Sandbox::new("part-link");
    let a = sb.target("v1");
    let b = sb.target("v2");
    fs::create_dir_all(a.join("CARD01/A001")).expect("mkdir");
    let card_file = sb.card().join("A001/clip1.mov");
    std::os::unix::fs::symlink(&card_file, a.join("CARD01/A001/clip1.mov.abzug-teil"))
        .expect("symlink");
    let _ = sb.abzug_with(&["--vorlage", "{karte}/{pfad}"], &[&a, &b]);
    assert_eq!(fs::read(&card_file).expect("card file"), CARD_FILES[0].1);
}

/// The project's `unterwegs` as a link onto the card: no report is written there.
#[cfg(unix)]
#[test]
fn a_project_report_through_a_link_onto_the_card_is_refused() {
    let sb = Sandbox::new("report-link");
    let project = sb.project();
    std::os::unix::fs::symlink(sb.card(), project.join("unterwegs")).expect("symlink");
    let a = sb.target("A");
    let b = sb.target("B");
    let out = sb.abzug_with(&["--projekt", project.to_str().expect("utf8")], &[&a, &b]);
    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(!sb.card().join("abzug").exists());
}

/// A link with the name of the report's temporary file: writing it must not follow the link.
#[cfg(unix)]
#[test]
fn a_report_temp_link_onto_the_card_is_not_followed() {
    let sb = Sandbox::new("report-temp-link");
    let project = sb.project();
    let reports = project.join("unterwegs/abzug");
    fs::create_dir_all(&reports).expect("mkdir");
    let card_file = sb.card().join("notes.txt");
    let config = sb.root.join("config/klappe");
    fs::create_dir_all(&config).expect("mkdir config");
    fs::write(config.join("geraet"), "abcd1234\n").expect("device");
    std::os::unix::fs::symlink(&card_file, reports.join("abcd1234.yaml.abzug-teil"))
        .expect("symlink");
    let a = sb.target("A");
    let b = sb.target("B");
    let _ = sb.abzug_with(&["--projekt", project.to_str().expect("utf8")], &[&a, &b]);
    assert_eq!(fs::read(&card_file).expect("card file"), b"root file");
}

/// Klappe reads the report's targets as folders of this machine: a relative `--ziel` is
/// written in its absolute, resolved form.
#[test]
fn a_relative_target_lands_absolute_in_the_project_report() {
    let sb = Sandbox::new("relative");
    let project = sb.project();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_klappe-abzug"))
        .current_dir(&sb.root)
        .env("XDG_CONFIG_HOME", sb.root.join("config"))
        .args(["--quelle", "CARD01", "--ziel", "rel-a", "--ziel", "./rel-b"])
        .args(["--projekt", "projekt"])
        .output()
        .expect("run klappe-abzug");
    assert!(out.status.success(), "{}", stdout(&out));

    let device = fs::read_to_string(sb.root.join("config/klappe/geraet")).expect("device file");
    let path = project
        .join("unterwegs/abzug")
        .join(format!("{}.yaml", device.trim()));
    let report: Value =
        serde_norway::from_str(&fs::read_to_string(path).expect("report")).expect("report yaml");
    let targets: Vec<&str> = report["runs"][0]["targets"]
        .as_sequence()
        .expect("targets")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let root = fs::canonicalize(&sb.root).expect("root");
    assert_eq!(
        targets,
        [root.join("rel-a"), root.join("rel-b")].map(|p| p.display().to_string())
    );
}

/// Runs `klappe-abzug` on the card of `sb` into the project, with the sandbox's config folder.
fn run_into_project(sb: &Sandbox, project: &std::path::Path) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_klappe-abzug"))
        .current_dir(&sb.root)
        .env("XDG_CONFIG_HOME", sb.root.join("config"))
        .args(["--quelle", "CARD01", "--ziel", "a", "--ziel", "b"])
        .arg("--projekt")
        .arg(project)
        .output()
        .expect("run klappe-abzug")
}

#[test]
fn an_unusable_device_id_is_replaced_said_and_kept() {
    let sb = Sandbox::new("bad-device");
    let project = sb.project();
    let config = sb.root.join("config").join("klappe");
    fs::create_dir_all(&config).expect("mkdir config");
    fs::write(config.join("geraet"), "laptop\n").expect("device");

    let out = run_into_project(&sb, &project);

    let errors = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{} {errors}", stdout(&out));
    let kept = config.join("geraet.unbrauchbar");
    assert_eq!(fs::read(&kept).expect("kept"), b"laptop\n");
    // The progress goes to stderr too.
    let said = format!(
        "klappe-abzug: the device id was unusable; made a new one, the old file is kept as {}\n",
        kept.display()
    );
    assert!(errors.contains(&said), "{errors}");
}

/// A file that cannot be read may still hold a good id: the report is refused, nothing made.
#[test]
fn an_unreadable_device_id_is_left_alone() {
    let sb = Sandbox::new("unread-device");
    let project = sb.project();
    let file = sb.root.join("config/klappe/geraet");
    fs::create_dir_all(&file).expect("a folder cannot be read as a file");

    let out = run_into_project(&sb, &project);

    assert!(!out.status.success());
    assert!(file.is_dir());
    assert!(!sb.root.join("config/klappe/geraet.unbrauchbar").exists());
}

/// The first run on a machine makes an id and says nothing.
#[test]
fn a_missing_device_id_is_made_silently() {
    let sb = Sandbox::new("no-device");
    let project = sb.project();

    let out = run_into_project(&sb, &project);

    assert!(out.status.success(), "{}", stdout(&out));
    let errors = String::from_utf8_lossy(&out.stderr);
    assert!(!errors.contains("device id"), "{errors}");
}
