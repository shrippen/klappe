//! Sorting into folders (D-68, M4): the template, what moves, what stays.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::HashSet;

use common::files;
use klappe_material::{
    arrange, refresh, ArrangeRules, Arrangement, Catalog, FolderTemplate, PathChange, Placeholder,
    ProxyPlace, Recording, Source, Stay, TemplateError,
};

/// A catalogue of these files as a scan makes it; every recording has the role `main`.
fn catalog(paths: &[&str]) -> Catalog {
    let empty = Catalog::new(Source {
        id: "s".into(),
        name: "Karte A".into(),
    });
    let mut count = 0;
    let mut catalog = refresh(&empty, files(paths), &mut || {
        count += 1;
        format!("r{count}")
    });
    for recording in &mut catalog.recordings {
        recording.role = Some("main".into());
    }
    catalog
}

/// Day DT01 for all, the role as it is.
fn value(recording: &Recording, placeholder: Placeholder) -> Option<String> {
    match placeholder {
        Placeholder::Day => Some("DT01".into()),
        Placeholder::Role => recording.role.clone(),
        Placeholder::Source => Some("Karte A".into()),
        _ => None,
    }
}

fn plan(catalog: &Catalog, template: &str, proxies: ProxyPlace) -> Arrangement {
    arrange(
        catalog,
        &ArrangeRules {
            template: &FolderTemplate::parse(template).unwrap(),
            proxies,
            value: &value,
            in_use: &HashSet::new(),
        },
    )
}

fn ways(plan: &Arrangement) -> Vec<(&str, &str)> {
    plan.moves
        .iter()
        .map(|c| (c.from.as_str(), c.to.as_str()))
        .collect()
}

#[test]
fn a_recording_moves_whole() {
    let found = plan(
        &catalog(&["A/C1.NEV", "A/C1.MP4", "A/C1.xml"]),
        "{tag}/{rolle}/{datei}",
        ProxyPlace::AsTheyLie,
    );

    assert_eq!(
        ways(&found),
        [
            ("A/C1.MP4", "DT01/main/C1.MP4"),
            ("A/C1.NEV", "DT01/main/C1.NEV"),
            ("A/C1.xml", "DT01/main/C1.xml"),
        ]
    );
    assert!(found.stays.is_empty());
}

#[test]
fn proxies_go_to_their_folder_on_request() {
    let found = plan(
        &catalog(&["A/DSC_1.NEV", "A/dsc_1.mp4", "A/W1.OSV", "A/W1.LRF"]),
        "{tag}",
        ProxyPlace::Subfolder,
    );

    // The proxy takes the original's spelling; a preview Resolve cannot read stays beside.
    assert_eq!(
        ways(&found),
        [
            ("A/DSC_1.NEV", "DT01/DSC_1.NEV"),
            ("A/dsc_1.mp4", "DT01/Proxy/DSC_1.mp4"),
            ("A/W1.LRF", "DT01/W1.LRF"),
            ("A/W1.OSV", "DT01/W1.OSV"),
        ]
    );
}

/// The chapters of a GoPro clip are one recording; each keeps the proxy of its own name.
#[test]
fn every_chapter_keeps_its_own_proxy() {
    let paths = [
        "A/GX010042.MP4",
        "A/GX020042.MP4",
        "A/Proxy/GX010042.MP4",
        "A/Proxy/GX020042.MP4",
    ];
    let source = catalog(&paths);
    assert_eq!(source.recordings.len(), 1);

    let found = plan(&source, "{tag}", ProxyPlace::Subfolder);

    assert_eq!(
        ways(&found),
        [
            ("A/GX010042.MP4", "DT01/GX010042.MP4"),
            ("A/Proxy/GX010042.MP4", "DT01/Proxy/GX010042.MP4"),
            ("A/GX020042.MP4", "DT01/GX020042.MP4"),
            ("A/Proxy/GX020042.MP4", "DT01/Proxy/GX020042.MP4"),
        ]
    );
}

#[test]
fn a_proxy_folder_stays_one_without_the_request() {
    let found = plan(
        &catalog(&["A/C1.NEV", "A/Proxy/C1.MP4"]),
        "{tag}",
        ProxyPlace::AsTheyLie,
    );

    assert_eq!(
        ways(&found),
        [
            ("A/C1.NEV", "DT01/C1.NEV"),
            ("A/Proxy/C1.MP4", "DT01/Proxy/C1.MP4"),
        ]
    );
}

/// What lies in its place already does not move, only its proxy.
#[test]
fn a_second_run_only_moves_what_is_not_in_place() {
    let sorted = catalog(&["DT01/main/C1.NEV", "DT01/main/C1.MP4"]);

    let same = plan(&sorted, "{tag}/{rolle}", ProxyPlace::AsTheyLie);
    let proxies = plan(&sorted, "{tag}/{rolle}", ProxyPlace::Subfolder);

    assert_eq!(same, Arrangement::default());
    assert_eq!(
        ways(&proxies),
        [("DT01/main/C1.MP4", "DT01/main/Proxy/C1.MP4")]
    );
}

#[test]
fn a_recording_without_the_value_stays() {
    let mut source = catalog(&["A/C1.NEV"]);
    source.recordings[0].role = None;

    let found = plan(&source, "{tag}/{rolle}/{szene}", ProxyPlace::AsTheyLie);

    assert!(found.moves.is_empty());
    assert_eq!(
        found.stays,
        [(
            "r1".to_string(),
            Stay::Lacks(vec![Placeholder::Role, Placeholder::Scene])
        )]
    );
}

/// Two cards count from 1 both: the second C1 would overwrite or join the first.
#[test]
fn a_name_another_recording_has_is_taken() {
    let found = plan(
        &catalog(&["A/C1.NEV", "A/C1.MP4", "B/c1.MP4"]),
        "{tag}",
        ProxyPlace::Subfolder,
    );

    assert_eq!(found.moves.len(), 2);
    assert_eq!(
        found.stays,
        [("r2".to_string(), Stay::Taken("DT01/c1.MP4".into()))]
    );
}

#[test]
fn a_missing_file_or_a_reader_keeps_the_recording() {
    let mut source = catalog(&["A/C1.NEV", "A/C1.MP4", "A/C2.NEV"]);
    source.missing = vec!["A/C1.MP4".into()];
    let in_use = HashSet::from(["r2".to_string()]);

    let found = arrange(
        &source,
        &ArrangeRules {
            template: &FolderTemplate::parse("{tag}").unwrap(),
            proxies: ProxyPlace::AsTheyLie,
            value: &value,
            in_use: &in_use,
        },
    );

    assert!(found.moves.is_empty());
    assert_eq!(
        found.stays,
        [
            ("r1".to_string(), Stay::Missing("A/C1.MP4".into())),
            ("r2".to_string(), Stay::InUse),
        ]
    );
}

#[test]
fn the_old_folder_can_be_kept() {
    let source = catalog(&["A/DCIM/C1.NEV", "C2.NEV"]);

    let found = plan(&source, "{quelle}/{pfad}", ProxyPlace::AsTheyLie);

    assert_eq!(
        ways(&found),
        [
            ("A/DCIM/C1.NEV", "Karte A/A/DCIM/C1.NEV"),
            ("C2.NEV", "Karte A/C2.NEV"),
        ]
    );
}

/// A value is one folder name on every system, never a path, never hidden.
#[test]
fn values_are_made_plain() {
    let mut source = catalog(&["C1.NEV"]);
    for (role, folder) in [("../x", "-x"), ("a/b: c.", "a-b- c"), (".git", "git")] {
        source.recordings[0].role = Some(role.into());

        let found = plan(&source, "{rolle}", ProxyPlace::AsTheyLie);

        assert_eq!(
            ways(&found),
            [("C1.NEV", format!("{folder}/C1.NEV").as_str())]
        );
    }
}

#[test]
fn a_bad_template_says_why() {
    let error = |text: &str| FolderTemplate::parse(text).unwrap_err();

    assert_eq!(error("{nope}"), TemplateError::Unknown("{nope}".into()));
    assert_eq!(error("{tag"), TemplateError::Unclosed);
    assert_eq!(error("{datei}/{tag}"), TemplateError::FileInside);
    assert_eq!(error("{tag}/x_{datei}"), TemplateError::FileInside);
    for folder in ["..", ".x", "C:", "a\\b"] {
        assert_eq!(
            error(&format!("{folder}/{{tag}}")),
            TemplateError::BadFolder(folder.into())
        );
    }
}

/// After a move the catalogue names the new paths, and the next reading changes nothing.
#[test]
fn the_catalogue_follows_the_files() {
    let mut source = catalog(&["A/C1.NEV", "A/C1.MP4", "B/T1.WAV"]);
    let found = plan(&source, "{tag}/{rolle}", ProxyPlace::Subfolder);

    source.relocate(&found.moves);
    let once = source.clone();
    source.relocate(&found.moves);
    let read = refresh(&source, source.files.clone(), &mut || "new".into());

    assert_eq!(source, once);
    assert_eq!(read, source);
    assert_eq!(read.recordings.len(), 2);

    let back: Vec<PathChange> = found
        .moves
        .iter()
        .map(|c| PathChange {
            from: c.to.clone(),
            to: c.from.clone(),
        })
        .collect();
    source.relocate(&back);
    assert_eq!(source, catalog(&["A/C1.NEV", "A/C1.MP4", "B/T1.WAV"]));
}
